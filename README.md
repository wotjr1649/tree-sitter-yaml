# tree-sitter-yaml

[![CI][ci]](https://github.com/wotjr1649/tree-sitter-yaml/actions/workflows/ci.yml)

A tree-sitter parser for YAML files.

**Origin.** This repository continues
[tree-sitter-grammars/tree-sitter-yaml](https://github.com/tree-sitter-grammars/tree-sitter-yaml) from commit
`a1c4812` (after v0.7.2), with its full history ([ADR-0001](docs/decisions/ADR-0001-continue-from-upstream.md)).
Defects are fixed here; upstream changes are adopted case by case and recorded in
`docs/upstream-prs.md`. See [NOTICE](NOTICE).

It is not published to package registries; the `tree-sitter-yaml` packages on crates.io, npm and PyPI belong to the
original repository. Depend on it from Git and pin a commit or tag, for example in Rust:

```toml
[dependencies]
tree-sitter = "0.27"
tree-sitter-yaml = { git = "https://github.com/wotjr1649/tree-sitter-yaml", rev = "<commit>" }
```

## What is tested

CI runs on Linux, macOS and Windows for every pull request and push to `main`:

- **C parser** (`src/parser.c`, `src/scanner.c`): `src/` must regenerate byte for byte with the pinned CLI and ABI;
  `tree-sitter test` runs the corpus in `test/corpus/` and the highlight tests; every `in.yaml` of the yaml-test-suite is
  parsed (cases without an `error` file must parse without errors, cases with one must not); `tree-sitter fuzz` edits
  the corpus, and a libFuzzer job fuzzes the scanner.
- **Rust binding** (`bindings/rust`): `cargo test` with the `tree-sitter` crate 0.27, including the tests in `tests/`.

The C, Go, Node.js, Python, Swift bindings and the CMake, Make and package
manifests are kept from the original grammar but are not built or tested here.

## References

- [YAML version 1.2](https://yaml.org/spec/1.2.2/)

[ci]: https://img.shields.io/github/actions/workflow/status/wotjr1649/tree-sitter-yaml/ci.yml?branch=main&logo=github&label=CI
