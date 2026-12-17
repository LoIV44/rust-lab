use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs::File, io::{BufRead, BufReader, Read},
    path::Path, process::ExitCode,
};

const MAX_FILE: usize = 8 * 1024 * 1024;
const MAX_LINE: usize = 4096;
type Manifest = BTreeMap<String, (String, String)>;
type AppResult<T> = Result<T, String>;

fn visit_lines(reader: impl BufRead, mut visit: impl FnMut(usize, &str) -> AppResult<()>) -> AppResult<()> {
    let mut reader = reader;
    let mut buf = Vec::new();
    let mut total = 0;
    let mut line = 0;
    loop {
        buf.clear();
        let n = reader.by_ref().take((MAX_LINE + 1) as u64)
            .read_until(b'\n', &mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        line += 1;
        total += n;
        if n > MAX_LINE { return Err(format!("line {line}: exceeds {MAX_LINE} bytes")); }
        if total > MAX_FILE { return Err(format!("file exceeds {MAX_FILE} bytes")); }
        if buf.last() == Some(&b'\n') {
            buf.pop();
            if buf.last() == Some(&b'\r') { buf.pop(); }
        }
        let text = std::str::from_utf8(&buf).map_err(|_| format!("line {line}: invalid UTF-8"))?;
        visit(line, text)?;
    }
    if line == 0 { return Err("empty file".into()); }
    Ok(())
}

fn field_ok(s: &str) -> bool {
    !s.is_empty() && s.chars().any(|c| !c.is_whitespace())
        && !s.chars().any(char::is_control)
}

fn manifest(reader: impl BufRead) -> AppResult<Manifest> {
    let mut records = BTreeMap::new();
    visit_lines(reader, |line, text| {
        let mut parts = text.split('\t');
        let fields = (parts.next(), parts.next(), parts.next(), parts.next());
        if let (Some(id), Some(group), Some(fold), None) = fields {
            if field_ok(id) && field_ok(group) && field_ok(fold) {
                if records.insert(id.to_owned(), (group.to_owned(), fold.to_owned())).is_some() {
                    return Err(format!("line {line}: duplicate ID"));
                }
                return Ok(());
            }
        }
        Err(format!("line {line}: expected three nonempty TSV fields without controls"))
    })?;
    Ok(records)
}

fn labels(reader: impl BufRead) -> AppResult<Vec<String>> {
    let (mut ordered, mut seen) = (Vec::new(), BTreeSet::new());
    visit_lines(reader, |line, text| {
        if !field_ok(text) { return Err(format!("line {line}: invalid label")); }
        if !seen.insert(text.to_owned()) { return Err(format!("line {line}: duplicate label")); }
        ordered.push(text.to_owned());
        Ok(())
    })?;
    Ok(ordered)
}

fn split_groups(m: &Manifest) -> usize {
    let (mut seen, mut split) = (BTreeMap::new(), BTreeSet::new());
    for (group, fold) in m.values() {
        let first = seen.entry(group).or_insert(fold);
        if *first != fold { split.insert(group); }
    }
    split.len()
}

fn open_file(path: &Path) -> AppResult<BufReader<File>> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() { return Err("expected a regular file".into()); }
    if meta.len() > MAX_FILE as u64 { return Err(format!("file exceeds {MAX_FILE} bytes")); }
    Ok(BufReader::new(File::open(path).map_err(|e| e.to_string())?))
}

fn compare(paths: &[std::ffi::OsString]) -> AppResult<bool> {
    let a = open_file(Path::new(&paths[0])).and_then(manifest).map_err(|e| format!("left manifest: {e}"))?;
    let b = open_file(Path::new(&paths[1])).and_then(manifest).map_err(|e| format!("right manifest: {e}"))?;
    let left_only = a.keys().filter(|id| !b.contains_key(*id)).count();
    let right_only = b.keys().filter(|id| !a.contains_key(*id)).count();
    let changed = a.iter().filter(|(id, value)| b.get(*id).is_some_and(|r| r != *value)).count();
    let (left_split, right_split) = (split_groups(&a), split_groups(&b));
    let (label_check, same_labels) = if paths.len() == 4 {
        let l = open_file(Path::new(&paths[2])).and_then(labels).map_err(|e| format!("left labels: {e}"))?;
        let r = open_file(Path::new(&paths[3])).and_then(labels).map_err(|e| format!("right labels: {e}"))?;
        if l == r { ("match", true) } else { ("mismatch", false) }
    } else { ("not_checked", true) };
    let pass = left_only + right_only + changed + left_split + right_split == 0 && same_labels;
    println!("{} left_rows={} right_rows={} left_only={left_only} right_only={right_only} assignment_changes={changed} left_split_groups={left_split} right_split_groups={right_split} labels={label_check}",
        if pass { "match" } else { "violation" }, a.len(), b.len());
    Ok(pass)
}

fn main() -> ExitCode {
    const USAGE: &str = "Usage: foldfence LEFT.tsv RIGHT.tsv [LEFT.labels RIGHT.labels]";
    let paths: Vec<_> = env::args_os().skip(1).collect();
    if paths.len() == 1 && (paths[0] == "--help" || paths[0] == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if paths.len() != 2 && paths.len() != 4 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    match compare(&paths) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => { eprintln!("error: {e}"); ExitCode::from(2) }
    }
}

#[cfg(test)]
mod unit {
    use super::*;
    #[test]
    fn bounds_even_when_content_keeps_streaming() {
        let huge = std::io::repeat(b'x').take((MAX_LINE + 200) as u64);
        assert!(visit_lines(BufReader::new(huge), |_, _| Ok(())).unwrap_err().contains("line 1"));
        let blocks = "x".repeat(MAX_LINE - 1) + "\n";
        let many = blocks.repeat(MAX_FILE / MAX_LINE + 1);
        assert!(visit_lines(many.as_bytes(), |_, _| Ok(())).unwrap_err().starts_with("file exceeds"));
    }
    #[test]
    fn cr_is_only_accepted_in_crlf() {
        assert!(manifest("x\tg\t1\r\n".as_bytes()).is_ok());
        assert!(manifest("x\tg\t1\r".as_bytes()).is_err());
    }
    #[test]
    fn whitespace_and_case_are_not_normalized() {
        let m = manifest("a\tg\t1\nA\tg\t1\na \tg\t1\n".as_bytes()).unwrap();
        assert_eq!(m.len(), 3);
        assert!(manifest(" \tg\t1\n".as_bytes()).is_err());
    }
}
