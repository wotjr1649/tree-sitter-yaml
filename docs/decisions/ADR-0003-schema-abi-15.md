# ADR-0003 — Generate the schema grammars with ABI 15

- Status: accepted by the owner on 2026-12-15.

## Context

The root grammar and the three schema grammars (`schema/core`, `schema/json`, `schema/legacy`) are generated with the
pinned CLI 0.27.2. The root grammar uses ABI 15 (`ci/tree-sitter-abi.txt`). The schema grammars were generated with
`--abi=14`, so one repository shipped two ABIs. [AGENTS.md](../../AGENTS.md) says that changing the ABI needs the
owner's approval and a major release.

## Decision

1. The schema grammars generate with `--abi=15`, like the root grammar (pull request #21).
2. This ships in v1.1.0, a minor release, by the owner's decision. The root `src/`, `grammar.js`, the node types and
   every parse tree are unchanged, and the runtime lower bound in `Cargo.toml` already covers ABI 15 because the root
   grammar uses it. Only the generated code of the schema grammars changes, with the ABI.
3. The ABI rule in AGENTS.md keeps its text and names this move as its only exception. Any later ABI change, root or
   schema, still needs the owner's approval and a major release.
