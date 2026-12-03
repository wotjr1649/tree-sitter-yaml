# ADR-0002 — Keep only the Rust binding

- Status: accepted by the owner on 2026-12-03.
- Supersedes: the README statement (written under [ADR-0001](ADR-0001-continue-from-upstream.md)) that the C, Go,
  Node.js, Python and Swift binding templates and their build manifests stay, untested, from the original grammar.

## Decision

1. The repository is in maintenance mode: v1.0.0 is released and development is finished.
2. Consumers are Rust programs that depend on release tags through `bindings/rust`. No Go, Node.js, Python, Swift or C
   consumer exists.
3. Everything that only served the other bindings is removed: `bindings/{c,go,node,python,swift}`, `go.mod`, `go.sum`,
   `CMakeLists.txt`, `Makefile`, `Package.swift`, `Package.resolved`, `binding.gyp`, `setup.py` and `pyproject.toml`.
   `package.json` stays to pin `tree-sitter-cli` and run lint; `tree-sitter.json` enables only the Rust binding.
4. `grammar.js`, `src/`, `queries/`, `bindings/rust`, the fuzz workflows and lint are unchanged. The grammar name `yaml`
   and the C symbol `tree_sitter_yaml` stay.
5. Dependabot checks every ecosystem monthly.
6. ADR-0001 stays as history.
