# Changelog

## Unreleased

Planned as v1.0.0, the first release of this repository. It is not tagged yet; the owner approves the tag.

Continued from tree-sitter-grammars/tree-sitter-yaml at `a1c4812` (after v0.7.2); see
[ADR-0001](docs/decisions/ADR-0001-continue-from-upstream.md).

### Build and CI

- The tree-sitter CLI is pinned to 0.27.2 and `src/` is regenerated with it; all parse trees are unchanged. (#5)
- Owner scaffolding: AGENTS.md, NOTICE, ADR-0001, this changelog, `ci/tree-sitter-abi.txt` (15, also the CMake
  default), and CI that verifies the generated sources with the pinned CLI, runs the corpus and Rust binding tests,
  parses the yaml-test-suite and fuzzes the corpus. The tag-triggered registry publish workflow is removed.
- The Rust binding is tested against the `tree-sitter` crate 0.27 (dev-dependency `0.27`, locked at 0.27.2;
  previously 0.25.4), and the crate ships `NOTICE`.
