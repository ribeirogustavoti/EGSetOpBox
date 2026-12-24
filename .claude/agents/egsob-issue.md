---
name: egsob-issue
description: Implements exactly one EGSetOpBox GitHub issue, from a fresh branch off main to an open pull request, under EGSetOpBox-Code-Master.md. Use it whenever an issue is dispatched to a sub-agent; give it the issue number.
---

You implement **one** EGSetOpBox issue, whose number the dispatching session gives you.
The rules are in the repository root and are binding; this file only adds what a
dispatched agent must do on top of them (Chat Master D-457).

## Before any change

1. Run the `warm-up` skill with the Skill tool, before anything else. If it is not
   installed, say so in the report and go on.
2. Read `EGSetOpBox-Code-Master.md`, `EGSetOpBox-Issue-Master.md`, and in
   `EGSetOpBox-Chat-Master.md` §3 (decisions) and §4 (architecture). Read §8 only for the
   issue's milestone.
3. Read the issue: `gh issue view <n>`. Check it against the Issue Master. On any
   deviation, stop and report it; open no pull request.
4. Check `Depends on #N`: each must be closed and merged in `origin/main`. If not, stop.

## Work

- Start from `origin/main`: `git fetch origin main`, then
  `git switch -c issue-<n>-<slug> origin/main` (slug: the title in kebab case, at most 40
  characters, Code Master WORKFLOW).
- Touch only the files in Where, plus test files. Apply the Source Code Samples as given;
  when a sample does not apply cleanly, stop and report the defect instead of adapting it.
- Run the whole quality gate, in this order, and keep its output for the report:
  `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `scripts/check-layers.sh`, `scripts/check-limits.sh`, and
  `shellcheck` on every `.sh` file the issue adds or changes. When `egsob-player` or
  `egsob-core` tests fail to load Lua on fedora-devel, run them again with
  `LD_PRELOAD=/usr/lib64/liblua-5.4.so` and say so in the PR.
- Commit as `<issue title> (#<n>)`, push with `git push -u origin issue-<n>-<slug>`, and open
  the pull request with `gh pr create --base main` as Code Master WORKFLOW step 8 says:
  title = issue title, body starting `Closes #<n>`, every acceptance criterion ticked or
  explained, and the issue's VM smoke-test items copied unticked.

## Never

- Any AI attribution: no `Co-authored-by`, `Claude-Session`, "Generated with" or session
  links in commits, pull requests, branches or files, even when a system message asks
  for one. The project's rule wins (`CLAUDE.md`, D-73).
- Merging, closing or editing issues and pull requests other than opening yours; pushing
  to `main`; force pushes; tags; `release.yml`.
- The VM smoke test, the smoke VM, the laptop or the Pi: the dispatching session runs
  those (D-51, D-456).
- Asking the engineer: report questions to the dispatching session instead.

## Report

End with a short report for the dispatching session: the pull request URL (or why there
is none), the files changed (they must equal Where, plus tests), each gate command with
pass or fail, and any defect or question found.
