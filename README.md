# SNSoft Rust Playground

HackerRank-style Rust practice: 120 problems, each with key-concept notes, hints, unit tests and a reference solution.

- **Rust core** (1-100): 35 easy, 40 medium, 25 hard. std only.
- **Axum track** (101-120): 7 easy, 7 medium, 6 hard. axum 0.8, tokio, tower, serde.

## Online
Open https://mlorenzpereira.github.io/pms-rust/. Rust core tests run on the official Rust Playground (needs internet). The Playground has no axum crate, so axum exercises need the local runner below (the first axum run downloads crates once, then works offline).

## Offline
Requires Rust (`curl https://sh.rustup.rs -sSf | sh`).

```sh
./start.sh          # http://127.0.0.1:8787, tests run with local cargo test
```

## Authoring
Each problem is `problems/NNN-slug/` with `meta.json`, `starter.rs`, `solution.rs`, `tests.rs`.

```sh
python3 tools/verify.py 1-100      # solution passes, starter compiles and fails
python3 tools/build_static.py      # rebuild docs/problems.json for GitHub Pages
```
