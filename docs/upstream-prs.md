# Upstream pull requests

Open pull requests of [tree-sitter-grammars/tree-sitter-yaml](https://github.com/tree-sitter-grammars/tree-sitter-yaml)
reviewed for adoption (ADR-0001). Reviewed on 2026-12-02 at the listed head commits. Each one is judged against
YAML 1.2.2 (https://yaml.org/spec/1.2.2/) and checked with `tree-sitter test`, full-CST comparison and the
yaml-test-suite. Adopted pull requests keep their commits and authorship.

| Upstream PR | Author | Head | Change | Decision | Reason | Here |
| --- | --- | --- | --- | --- | --- | --- |
| [#35](https://github.com/tree-sitter-grammars/tree-sitter-yaml/pull/35) | Oliwia Rogala | `8025f83` | Scanner rows `int16_t` → `int32_t` | Adopted, adapted | Real defect (documents past 32,767 rows misparse). As written it grows the serialized header to 14 bytes and drops the 253rd indentation level; an added commit serializes the implicit-key row as a saturated distance (same as go-treesitter's 0003 patch). | #9 |
| [#37](https://github.com/tree-sitter-grammars/tree-sitter-yaml/pull/37) | Florian Pircher | `2b1c30d` | `Package.swift` lists `src/scanner.c` unconditionally | Adopted (`5de8b33` only) | Real packaging defect for SwiftPM/Xcode; no grammar effect. Not built here (no Swift toolchain, CI does not build Swift). | #14 |
| [#45](https://github.com/tree-sitter-grammars/tree-sitter-yaml/pull/45) | Eric Meadows-Jönsson | `f1790f0` | Sync `src/tree_sitter/array.h` to the current CLI template | Superseded | Regenerating with CLI 0.27.2 (the pin when this was decided) produced the same `array.h` byte for byte; the 0.27.3 template differs, see the pin move to 0.27.3. | #5 |
| [#46](https://github.com/tree-sitter-grammars/tree-sitter-yaml/pull/46) | Ilias Karim | `36c673c` | Same `Package.swift` change as #37 | Not adopted separately | Duplicate of #37 (differs by one blank line); credited in #14. | #14 |
| [#47](https://github.com/tree-sitter-grammars/tree-sitter-yaml/pull/47) | Avazbek Olimov | `ebf98e2` | Serialization loop requires room for a whole indentation entry | Adopted | Real defect: 254+ nested levels write past the 1024-byte buffer (crash). Identical to go-treesitter's 0002 patch. | #8 |
| [#50](https://github.com/tree-sitter-grammars/tree-sitter-yaml/pull/50) | Harsh Kapse | `c9af1b3` | Single-quoted continuation lines accepted at any indentation | Not adopted | Contradicts the specification: a quoted scalar in a block mapping value is at indentation n+1, so continuation lines need at least n+1 spaces (6.3, 7.3.2). With it, `a: 'x\nb'` parses without error; the manifest in its description is invalid YAML for the same reason. Upstream #51 reverts the equivalent double-quoted change for this reason. yaml-test-suite results are unchanged, so nothing valid gains. | — |
| [#51](https://github.com/tree-sitter-grammars/tree-sitter-yaml/pull/51) | William Woodruff | `0fb1cfa` | Revert #36 (double-quoted continuation at the enclosing indentation) | Adopted, with spec tests | #36 accepted invalid YAML (6.3, 7.3.1). With the revert, yaml-test-suite QB6E and DK95-01 (invalid) become errors; all 308 valid cases stay error-free. | #13 |
