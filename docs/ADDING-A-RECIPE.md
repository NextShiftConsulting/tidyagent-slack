# Adding a recipe

A recipe is one small binary that wraps one Slack Web API call. Keep it
thin: all HTTP, auth, pagination and error handling live in the
`tidy-slack` engine crate.

## Steps

1. **Check the name.** Recipe names are `tidy-<verb>-<object>` using
   glossary verbs (`check`, `list`, `read`, `write`…). If no glossary
   verb covers the action, stop — a new word needs Rudy's decision
   before it ships (see NAMING-REVIEW.md).
2. **Add the engine call** in `tidy-slack` — one method on
   `SlackClient` returning typed data (`Channel`, `Message`, `Page<T>`,
   or a new `#[derive(Serialize, Deserialize)]` struct).
3. **Create the crate.** Copy the smallest existing recipe
   (`tidy-check-access` is 30 lines): `crates/tidy-<name>/Cargo.toml`
   depends on `tidy-slack`, `serde_json`, `clap`; `src/main.rs` parses
   args, calls the client, prints JSON.
4. **Follow the output contract.** JSON to stdout; pagination cursors
   and progress to stderr; errors as
   `<program>/<problem> <group>: <message>` via
   `SlackError::code()`/`group()`.
5. **Update NAMING-REVIEW.md** with the new names, collision checks and
   any open words.

## The environment rule

Every `std::env::var` read lives in the engine's `from_env` — nowhere
else. That makes the cookbook's credential surface enumerable by a
static `rg 'env::var'` scan. A recipe that reads the environment
directly breaks the invariant: add the variable to `from_env` and pass
the value through.

## What not to do

- No credentials in code, config or logs. `SlackClient::from_env()`
  reads `SLACK_BOT_TOKEN`; nothing else may touch a store or file.
- No invented verbs. `send`, `watch`, `poll`, `handle`, `process` are
  not glossary words.
- No partial output formats. Stdout is always valid JSON.
- No side effects without a name that says so — posting, deleting and
  archiving must be visible in the recipe name and docs.
