use std::{fs, path::PathBuf, process::{Command,Output}, sync::atomic::{AtomicUsize,Ordering}};

struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir=std::env::temp_dir().join(format!("foldfence-cli-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn write(&self, name: &str, content: &[u8]) { fs::write(self.0.join(name),content).unwrap(); }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_foldfence")).current_dir(&self.0).args(args).output().unwrap()
    }
}
impl Drop for Case { fn drop(&mut self) { let _=fs::remove_dir_all(&self.0); } }
const GOOD: &[u8]=b"x\talpha\tf0\ny\talpha\tf0\nz\tbeta\tf1\n";

#[test]
fn reordered_unicode_and_mixed_line_endings_pass() {
    let c=Case::new();
    c.write("a","é\t樹\t一\r\nz\tbeta\tf1\r\n".as_bytes());
    c.write("b","z\tbeta\tf1\né\t樹\t一".as_bytes());
    let o=c.run(&["a","b"]);
    assert_eq!(o.status.code(),Some(0));
    assert_eq!(String::from_utf8(o.stdout).unwrap(),"match left_rows=2 right_rows=2 left_only=0 right_only=0 assignment_changes=0 left_split_groups=0 right_split_groups=0 labels=not_checked\n");
}

#[test]
fn reports_missing_changed_and_group_crossing() {
    let c=Case::new();
    c.write("a",GOOD); c.write("b",b"x\talpha\tf1\ny\talpha\tf0\nu\tbeta\tf1");
    let o=c.run(&["a","b"]);
    assert_eq!(o.status.code(),Some(1));
    let s=String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("left_only=1 right_only=1 assignment_changes=1 left_split_groups=0 right_split_groups=1"));
    c.write("a",b"x\ta\tf0\ny\ta\tf1"); c.write("b",b"x\ta\tf0\ny\ta\tf1");
    let same_bad=c.run(&["a","b"]);
    assert_eq!(same_bad.status.code(),Some(1));
    assert!(String::from_utf8(same_bad.stdout).unwrap().contains("left_split_groups=1 right_split_groups=1"));
}

#[test]
fn duplicate_bad_records_and_io_are_errors_not_disagreements() {
    let c=Case::new();
    c.write("a",GOOD);
    for data in [b"x\ta\t0\nx\ta\t0".as_slice(),b"x\ta\t",b"x\ta\t0\t5",b"x\ta\t\xff",b""] {
        c.write("b",data);
        let out=c.run(&["a","b"]);
        assert_eq!(out.status.code(),Some(2));
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8(out.stderr).unwrap().starts_with("error: right manifest"));
    }
    assert_eq!(c.run(&["a","missing"]).status.code(),Some(2));
}

#[test]
fn label_order_required_when_supplied() {
    let c=Case::new();
    c.write("a",GOOD); c.write("b",GOOD);
    c.write("al",b"red\ngreen"); c.write("bl",b"green\nred");
    let args=["a","b","al","bl"];
    assert_eq!(c.run(&args).status.code(),Some(1));
    c.write("bl",b"red\r\ngreen\r\n");
    assert_eq!(c.run(&args).status.code(),Some(0));
    c.write("bl",b"red\nred");
    assert_eq!(c.run(&args).status.code(),Some(2));
}
