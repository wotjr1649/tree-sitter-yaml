# Known limitations

The reference is YAML 1.2.2 (https://yaml.org/spec/1.2.2/). Measured on `main` at `11d00fa` with tree-sitter CLI 0.27.2
(Windows x64, gcc 16) unless stated otherwise.

## Semantic checks left to the consumer

tree-sitter builds a syntax tree; these rules depend on state across documents and are not checked. Inputs that break
them parse without errors.

| Rule | Specification | Example | yaml-test-suite |
| --- | --- | --- | --- |
| A `%TAG` directive applies only to the document that follows it; a later document must declare the handle again. | 6.8.2 | `%TAG !p! tag:x,2011:` / `--- !p!A` / `--- !p!B` (second use undeclared) | QLJ7 |
| At most one `%YAML` directive per document. | 6.8.1 | `%YAML 1.2` twice before `---` | SF5V |

A consumer that needs these checks can walk the `document` nodes: collect the `tag_directive` handles of each document
and compare the `tag` handles in it, and count `yaml_directive` children.

## Size limits of the scanner state

The external scanner saves its state in tree-sitter's 1,024-byte serialization buffer: a 12-byte header (row, column,
implicit-key position) and 4 bytes per open indentation level. The specification sets none of these limits.

| Limit | Boundary (measured) | Beyond it |
| --- | --- | --- |
| Open block indentation levels (block sequences, block mappings and block scalars nested in each other) | 253 levels parse without errors; 254 give `ERROR` nodes. Measured with compact sequences `- - … x` and with mappings nested two spaces per level. | The deepest levels are dropped from the saved state and the tree gets `ERROR` nodes; the tree still covers the whole input and nothing crashes (`tests/deep_nesting.rs` checks 254 and 600). Flow collections do not use this stack (5,000 nested `[` parse without errors). |
| Indentation of a block node | 32,767 spaces parse without errors; 32,768 give `ERROR` nodes (`a:` followed by a more-indented `b: 1`). | Indentation levels are stored as 16-bit values. |
| Rows | 2^31 − 1 rows (32-bit rows). Not measured: it needs an input of more than 2 GiB of line breaks. | The scanner counts CR and LF as separate rows, so a file with CR LF line ends reaches the limit at about half as many lines. Rows past the limit overflow. |
| Columns | 32-bit columns; a comment after column 32,770 is measured to parse (`test/corpus/long-lines.txt`). | Beyond 2^31 − 1 columns the column overflows. |
