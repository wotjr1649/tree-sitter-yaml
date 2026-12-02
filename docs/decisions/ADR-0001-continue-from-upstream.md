# ADR-0001 — Continue from tree-sitter-grammars/tree-sitter-yaml

- Status: accepted by the owner on 2026-12-02.
- Origin: `tree-sitter-grammars/tree-sitter-yaml` `master` at `a1c4812a73ec5e089de8e441fdea3a921e8d5079`
  (two scanner fixes after the v0.7.2 release).

## Decision

1. The owner maintains this repository as the YAML grammar for their projects. It continues from the origin commit above
   with the full history (`main` starts at that commit) and keeps the MIT notices (`LICENSE`, `NOTICE`). Preserve
   commit history so consumers can keep pinning reachable commits.
2. Defects are fixed here, each starting from a failing case. Nothing here waits for the original repository.
3. Later upstream changes are adopted case by case. Each adopted upstream pull request (open or merged) becomes its own
   pull request here that keeps the original commits and authorship, regenerates with this repository's pinned CLI,
   keeps or adds corpus tests and links the original. Where an upstream change and a fix here address the same defect,
   the better one is kept and both are credited. Every open upstream pull request that was reviewed is recorded with its
   decision and reason in `docs/upstream-prs.md`. Upstream refs are fetched without tags into
   local refs (`refs/upstream-pr/<n>`); nothing is posted to the upstream repository from this work.
4. The baseline uses tree-sitter CLI 0.27.2 (`devDependencies.tree-sitter-cli`), ABI 15 (`ci/tree-sitter-abi.txt`)
   and the native JavaScript runtime. Moving either follows AGENTS.md.
5. Versions follow the SemVer rules in AGENTS.md. The manifests keep the origin's 0.7.2 until the owner approves the first
   release; that release and every tag or GitHub Release are separate owner approvals. Registry publishing is disabled
   (the origin's tag-triggered publish workflow is removed).
