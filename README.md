# PMS Rust

HackerRank-style Rust practice: 100 problems (35 easy, 40 medium, 25 hard), each with key-concept notes, hints, unit tests and a reference solution.

## Online
Open the GitHub Pages site. Tests run on the official Rust Playground (needs internet).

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
