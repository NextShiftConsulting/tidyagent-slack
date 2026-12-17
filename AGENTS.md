# AGENTS.md — instructions for agents working in this repo

## What this is

The Slack cookbook for TidyAgent — `tidy-*` recipe binaries over the
Slack Web API, sharing the `tidy-slack` engine crate.

## Git commits

**Never add AI attribution of any kind** to commit messages, code
comments, docs or PR bodies. Author:
`RudyMartin <RudyMartin@users.noreply.github.com>`. Conventional
Commits with scopes.

Changes reach `main` through a pull request, never a direct push.

## Rules for this repo

- **Rust only.** No Python files, including tooling.
- **No credentials** in the repo, in config files or in logs. Recipes
  read only the injected environment.
- **Names.** Every new public name passes the naming review in
  `docs/NAMING-REVIEW.md`, which follows the rules in
  `tidyagent/docs/COOKBOOK-ACCEPTANCE.md`.

## Layout

- `crates/tidy-slack`: the engine — HTTP, auth, pagination, errors
- `crates/tidy-<verb>-<object>`: the recipes — thin, one call each
- `docs/`: how a recipe gets added and named

## Before you send work

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```
