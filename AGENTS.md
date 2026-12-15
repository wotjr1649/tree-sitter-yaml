# AGENTS.md — tree-sitter-yaml

This owner-maintained YAML grammar continues from tree-sitter-grammars/tree-sitter-yaml. See
[ADR-0001](docs/decisions/ADR-0001-continue-from-upstream.md) for the baseline and how upstream changes are adopted.
Consumers are Rust programs that depend on it from Git through `bindings/rust` and pin commits or tags. The repository is in
maintenance mode and carries only the Rust binding ([ADR-0002](docs/decisions/ADR-0002-rust-only-bindings.md)); do not
add other language bindings or their build files.

## Rules

- Sources are `grammar.js` and the hand-written `src/scanner.c` (with `src/schema.*.c`). `src/parser.c`,
  `src/grammar.json`, `src/node-types.json` and `src/tree_sitter/*.h` are generated. Regenerate with the pinned CLI
  using the CI generate command (`tree-sitter generate --abi <ABI> --js-runtime native`), commit the generated files with
  the source change and run `tree-sitter test`. Never edit generated files by hand or by post-processing. A generated
  `parser.c` must not contain the generator's optimize-off pragmas (CI checks it).
- The CLI pin is `devDependencies.tree-sitter-cli` in `package.json`; CI reads it. It tracks the latest stable
  tree-sitter release (`gh release view -R tree-sitter/tree-sitter`). Move it in its own PR: regenerate, compare full
  CSTs on the fixed inputs and record generated-code differences. Identical trees are a patch release; otherwise follow
  the SemVer rules below.
- The ABI is in `ci/tree-sitter-abi.txt`; the CI generate command reads it. The three schema grammars (`schema/core`,
  `schema/json`, `schema/legacy`) generate with the same ABI in their `package.json` scripts.
  The binding runtime lower bounds are in `Cargo.toml`. Changing the ABI or a runtime lower bound needs the
  owner's approval and a major release. The one exception is the schema grammars' move from ABI 14 to 15 in v1.1.0,
  which left the root `src/` and every tree unchanged ([ADR-0003](docs/decisions/ADR-0003-schema-abi-15.md)).
- Releases are `vMAJOR.MINOR.PATCH` tags; the latest is the highest `v*` tag (`git ls-remote --tags --sort=-v:refname
  origin 'v*'`; no GitHub Release is required here). Record every release in `CHANGELOG.md`: the release PR folds the
  changes since the previous release, with their PR numbers, into the entry (fix PRs leave `CHANGELOG.md` alone so that
  parallel PRs do not conflict).
  - MAJOR: a node kind, field or supertype subtype is removed or renamed, or the CST of valid input that the previous
    release parsed without an error changes. Add migration notes. Valid input: the YAML 1.2 specification accepts it
    (the yaml-test-suite cases without an `error` file are the reference set).
  - MINOR: additions, error-to-ok fixes, accepted invalid input becoming an error, changes to the tree of input that
    is an error before and after (`ERROR` and `MISSING` included), crash fixes, and tree-identical performance work.
  - PATCH: build, tooling and documentation changes, and a CLI-pin move with identical trees.
- The release PR sets the release version in every manifest and its own lockfile entry, including `tree-sitter.json`
  `metadata.version`, and regenerates `src/` because `src/parser.c` embeds that version. Fix PRs change none of them.
- Keep the grammar name `yaml` and the C symbol `tree_sitter_yaml`.
- Start each fix with a failing case (a corpus test in `test/corpus/` where the input fits) and cite its evidence so the
  change can be checked against the case that motivated it. Keep existing corpus tests passing unless the fix
  intentionally changes their expectations and records why.
- Upstream changes (tree-sitter-grammars/tree-sitter-yaml) are adopted one upstream pull request per pull request here,
  keeping the original commits and authorship, regenerated with the pinned CLI, and recorded in
  `docs/upstream-prs.md`. Never open pull requests, issues or comments upstream from this work.
- Preserve commit history so pinned commits remain reachable. Fetch upstream refs with `--no-tags` into local
  refs (for example `refs/upstream-pr/<n>`).
- Keep every copyright line in `LICENSE` and the original grammar's attribution in `NOTICE`.
- Agents may prepare branches, commits and pull requests. The owner separately approves every merge, tag, release,
  publication, repository-setting change and deletion. Do not publish to registries.
