![Rust Lab by LoIV44: small Rust projects, ready to run](assets/rust-lab-banner.svg)

# Rust Lab

A daily shelf of small Rust projects. Some are useful, some are playable, and some just make something nice to look at. Each project has its own quick start and an example you can try.

## Start here

| Project | Kind | Try it |
| :--- | :--- | :--- |
| [Signal Garden](https://github.com/LoIV44/signal-garden) | Terminal puzzle | Rotate tiles until sunlight reaches the flower. Start with `cargo run --release -- --tutorial`. |
| [Seed Loom](https://github.com/LoIV44/seed-loom) | Generative art | Turn an integer into a woven SVG. Run `cargo run --release -- --seed 44 --palette ember > cloth.svg`, then open `cloth.svg`. |

## Daily archive

| Date (UTC+8) | Project | What it does |
| :--- | :--- | :--- |
| 2026-12-16 | [Signal Garden](https://github.com/LoIV44/signal-garden) | A solvable daily light-routing puzzle that works offline. |
| 2026-12-16 | [Seed Loom](https://github.com/LoIV44/seed-loom) | Repeatable textile patterns with woven crossings and fringe. |
| 2026-12-17 | [FoldFence](https://github.com/LoIV44/foldfence) | Compare split manifests and ordered label columns offline. |
| 2026-12-18 | [Sandfall](https://github.com/LoIV44/sandfall) | Drop grains onto a grid and export the stabilized sandpile as an SVG. |
| 2026-12-19 | [Shadow Stamp](https://github.com/LoIV44/shadow-stamp) | Deduce a hidden 5 × 5 image from row totals, column totals, and two stamp clues. |
| 2026-12-20 | [Glyph Lantern](https://github.com/LoIV44/glyph-lantern) | Spot invisible characters in UTF-8 text without modifying it. |
| 2026-12-24 | [Loop Tide](https://github.com/LoIV44/loop-tide) | Arrange custom percussion patterns and export a standard MIDI clip. |
| 2026-12-26 | [Byte Label](https://github.com/LoIV44/byte-label) | Check exact file lengths against decimal or binary upload limits. |
| 2026-12-27 | [Day Quilt](https://github.com/LoIV44/day-quilt) | Find free blocks in a busy day without double-counting overlaps. |
| 2026-12-28 | [Contour Steps](https://github.com/LoIV44/contour-steps) | Turn a seed into a fictional topographic postcard with nine contour levels. |
| 2026-12-29 | [Tile Drift](https://github.com/LoIV44/tile-drift) | Solve a repeatable, reversible 15-tile sliding puzzle offline. |
| 2026-12-30 | [Wayline](https://github.com/LoIV44/wayline) | Find a minimum-cost route across weighted ASCII terrain. |
| 2027-01-01 | [Quire Map](https://github.com/LoIV44/quire-map) | Plan folded booklet page order, signatures, and final blank slots. |
| 2027-01-02 | [Cue Ledger](https://github.com/LoIV44/cue-ledger) | Convert ordered segment durations into exact cumulative chapter timestamps. |

Every project lives in its own repository under LoIV44. Rust Lab is the index.

## Run locally

Open a project folder and follow its README. Most projects use only the Rust standard library. For the offline projects, run the tests with:

```sh
cargo test --locked --offline
```

Projects are added to the archive after they build and their tests pass.
