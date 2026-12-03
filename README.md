# tree-sitter-yaml

[![CI][ci]](https://github.com/wotjr1649/tree-sitter-yaml/actions/workflows/ci.yml)

A tree-sitter parser for YAML files.

**Origin.** This repository continues
[tree-sitter-grammars/tree-sitter-yaml](https://github.com/tree-sitter-grammars/tree-sitter-yaml) from commit
`a1c4812` (after v0.7.2), with its full history ([ADR-0001](docs/decisions/ADR-0001-continue-from-upstream.md)).
Defects are fixed here; upstream changes are adopted case by case and recorded in
`docs/upstream-prs.md`. See [NOTICE](NOTICE). Known limitations, including the semantic checks left to the consumer,
are in [docs/limitations.md](docs/limitations.md).

It is not published to package registries; the `tree-sitter-yaml` packages on crates.io, npm and PyPI belong to the
original repository. Depend on it from Git and pin a commit or tag, for example in Rust:

```toml
[dependencies]
tree-sitter = "0.27"
tree-sitter-yaml = { git = "https://github.com/wotjr1649/tree-sitter-yaml", rev = "<commit>" }
```

## What is tested

CI runs for every pull request and push to `main`:

- **C parser** (`src/parser.c`, `src/scanner.c`), on Linux, macOS and Windows: `src/` must regenerate byte for byte
  with the pinned CLI and ABI, and `tree-sitter test` runs the corpus in `test/corpus/` and the highlight tests. On
  Linux: every `in.yaml` of the yaml-test-suite is parsed and the cases without an `error` file must parse without errors
  (cases with one may parse either way; see [docs/limitations.md](docs/limitations.md)), and `tree-sitter fuzz` edits the
  corpus. Changes to the scanner also run a libFuzzer job on it.
- **Rust binding** (`bindings/rust`), on Linux, macOS and Windows: `cargo test` with the `tree-sitter` crate 0.27,
  including the tests in `tests/`.

Only the Rust binding is kept. The C, Go, Node.js, Python and Swift bindings and their CMake, Make, SwiftPM,
node-gyp and Python build files were removed ([ADR-0002](docs/decisions/ADR-0002-rust-only-bindings.md)).

## References

- [YAML version 1.2](https://yaml.org/spec/1.2.2/)

[ci]: https://img.shields.io/github/actions/workflow/status/wotjr1649/tree-sitter-yaml/ci.yml?branch=main&logo=github&label=CI
