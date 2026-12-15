# Changelog

## 1.1.0

A minor release by the owner's decision: the schema grammars move to ABI 15 and the non-Rust bindings are removed. The root
`src/`, the grammar and every parse tree are unchanged.

- The schema grammars (`schema/core`, `schema/json`, `schema/legacy`) are generated with ABI 15, like the root grammar,
  instead of ABI 14 (#21). The AGENTS.md ABI rule names this move as its only exception
  ([ADR-0003](docs/decisions/ADR-0003-schema-abi-15.md), #22).
- Removed the C, Go, Node.js, Python and Swift bindings and the build files that only served them (`go.mod`,
  `CMakeLists.txt`, `Makefile`, `Package.swift`, `binding.gyp`, `setup.py`, `pyproject.toml` and similar); the repository
  is in maintenance mode and keeps `bindings/rust`. No change to `src/`, the grammar or the trees.
  See [ADR-0002](docs/decisions/ADR-0002-rust-only-bindings.md) (#20).

## 1.0.0

The first release of this repository. It continues tree-sitter-grammars/tree-sitter-yaml from commit `a1c4812`
(after its v0.7.2 release) with the full history; see [ADR-0001](docs/decisions/ADR-0001-continue-from-upstream.md).
The reference is YAML 1.2.2 (https://yaml.org/spec/1.2.2/); section numbers below refer to it.

Compared with `a1c4812`, node kinds, fields and `src/node-types.json` are unchanged, and so are the queries. All 308
valid yaml-test-suite cases parse without errors before and after; invalid cases that give errors rise from 87 to 92 of 94
(LF line ends; 85 to 92 with CR LF line ends). The two still accepted, QLJ7 and SF5V, need semantic checks
([docs/limitations.md](docs/limitations.md)). The parser is generated with tree-sitter CLI 0.27.2 for ABI 15.

### Tree changes and migration notes

- Explicit keys whose `:` is on scanner row 32,768 or later (`? a`, many blank lines, `: v`) parsed without errors
  into a block mapping nested inside the key, with two `block_mapping_pair` nodes. They now give one pair with key
  `a` and value `v` (8.2.2). The scanner counts CR and LF separately, so with CR LF line ends this starts at line
  16,385. Code that walked the old nested shape must expect the single pair. (#9)
- Input that the specification makes invalid and that parsed without errors now has `ERROR` nodes. Code that relied on
  these inputs being accepted must handle the errors:
  - NUL bytes, which used to end the tree silently (5.1). (#10)
  - Comments containing C0 or C1 controls (other than tab and NEL), DEL, U+FFFE, U+FFFF or a byte order mark (5.1,
    5.2, 6.6). (#12)
  - Double-quoted continuation lines at the indentation of the enclosing block mapping, for example `root: "a\`
    followed by `b"` at column 0 (6.3, 7.3.1). From upstream PR 51 by William Woodruff, which reverts
    upstream PR 36. (#13)
  - Block scalars whose leading empty lines have more spaces than the first content line (8.1.1.1), and tabs before
    the content indentation of a block scalar (6.1, 8.1.1.2); with CR LF line ends this was also accepted. (#16)
- Error trees now cover the whole input (9.2). When the scanner found no token in the middle of the input, the tree used
  to end there (an `ERROR` root that dropped the rest of the input, upstream issues 12, 14 and 16). The recovered
  nodes inside `ERROR` differ accordingly. `grammar.js` gains a hidden token `_nonchar` (U+FFFF) so that the
  generator emits a lexer that checks for end of input; it adds no node kind. (#10)

### Fixes

- Nesting deeper than 253 block levels no longer overflows the 1,024-byte scanner state and crashes; such input gets
  `ERROR` nodes instead (the specification sets no limit; see [docs/limitations.md](docs/limitations.md)). From
  upstream PR 47 by Avazbek Olimov. (#8)
- Documents past 32,767 rows: block mappings, aliases and explicit keys there parse without errors (8.2.2). From
  upstream PR 35 by Oliwia Rogala, with the row of the implicit key saved as a saturated distance so that 253 levels
  still fit. (#9)
- A comment after column 32,767 is recognised (6.6). (#11)

### Build, packaging and CI

- The tree-sitter CLI is pinned to 0.27.2 and `src/` is regenerated with it; all parse trees were unchanged.
  `src/tree_sitter/array.h` is the 0.27.2 template (the same bytes as upstream PR 45 by Eric Meadows-Jönsson). (#5)
- Owner scaffolding: AGENTS.md, NOTICE, ADR-0001, this changelog, `ci/tree-sitter-abi.txt` (15, also the CMake
  default), repository URLs and the Go module path `github.com/wotjr1649/tree-sitter-yaml`, and CI that verifies the
  generated sources with the pinned CLI, runs the corpus and Rust binding tests, parses the yaml-test-suite and fuzzes
  the corpus. The tag-triggered registry publish workflow is removed. (#6)
- The Rust binding is tested against the `tree-sitter` crate 0.27 (dev-dependency `0.27`, locked at 0.27.2;
  previously 0.25.4), and the crate ships `NOTICE`. (#7)
- `Package.swift` always lists `src/scanner.c`. From upstream PR 37 by Florian Pircher (the same change as upstream PR
  46 by Ilias Karim). Not built here. (#14)

### Documentation

- `docs/upstream-prs.md` records the decision on every open upstream pull request. (#15)
- `docs/limitations.md` lists the semantic checks left to the consumer (6.8.1, 6.8.2) and the measured size limits of
  the scanner state. (#17)
- The README states what is tested: the C parser and the Rust binding; the other bindings are not built. (#18)
