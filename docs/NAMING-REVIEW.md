# Naming review — tidyagent-slack

Review against `NextShiftConsulting/tidyagent`:
`docs/COOKBOOK-ACCEPTANCE.md` rules, `docs/design/GLOSSARY-draft.md` words.

## Names reviewed

| Item | Name | Rule | Result |
|---|---|---|---|
| Cookbook | `tidyagent-slack` | `tidyagent-<domain>` | Pass |
| Engine crate | `tidy-slack` | `tidy-<thing>` | Pass |
| Recipe | `tidy-check-access` | `tidy-<verb>-<object>`; verb `check` is glossary §1 | Pass, object open (below) |
| Recipe | `tidy-list-channels` | verb `list`, object is a noun | Pass |
| Recipe | `tidy-read-channel` | verb `read` is glossary §3 | Pass |
| Recipe | `tidy-read-thread` | verb `read` | Pass |
| Recipe | `tidy-write-message` | verb `write` (export); object `message` is the glossary user word for `communication` | Pass |
| Error codes | `tidy-slack/token_missing`, `tidy-slack/rate_limited`, `tidy-slack/api`, `tidy-slack/http`, `tidy-write-message/input`, `tidy-write-message/empty_text` | `<program>/<problem>` | Pass |
| Types | `SlackClient`, `SlackError`, `AuthTest`, `Channel`, `Message`, `Page` | — | Pass |
| Methods | `check_access`, `list_channels`, `read_channel`, `read_thread`, `write_message` | mirror recipe names | Pass |
| Env var | `SLACK_BOT_TOKEN` | not a glossary surface; standard Slack term | Noted |

## Collisions found

Searched crates.io (`/api/v1/crates/<name>`) and GitHub repository search
on 2026-12-17:

- crates.io: all six crate names return 404 — free.
- GitHub: no `tidyagent-slack` repository. Two near names, both different
  names and ecosystems: `jonthegeek/tidyslack` (R) and
  `0b10011/tidy_slack` (archived). No collision with `tidy-slack`.

## Not in glossary — sent to Rudy

| Word | Where used | Proposal |
|---|---|---|
| `access` | `tidy-check-access`, `check_access` | Accept as the object noun for "the token and scopes this workspace granted". Alternatives considered: `token` (names the secret, not the state), `provider` (too broad). |
| `channel`, `thread` | recipe objects, Slack domain nouns | Slack-native terms; no glossary word covers them. Recommend accepting as domain vocabulary. |

## Decided: cookbook shape

Rudy, 2026-12-17: `tidyagent-slack` is **Rust binaries**. Each recipe is a
crate under `crates/`, built to `tidy-<verb>-<object>` executables.

This differs from the minifig-vision cookbook layout
(`cookbooks/<name>/cookbook.toml` + `recipes/<task>/recipe.toml`, run by
`mf cookbook run`, NEX-327). That layout serves declarative recipes
consumed by a launcher; this cookbook supplies a provider to the
`communication` capability, and its recipes need compiled HTTP, auth and
error handling. The two shapes coexist; no merge is proposed.

## Choices made to avoid new words

- Posting a message uses `write` (export results), not `send` — `send` is
  not in the glossary and would need a decision.
- Thread replies reuse `tidy-write-message --thread`, not a new verb —
  replying is the same action, anchored differently.
- No `watch`/`poll`/`stream` recipes: those verbs are absent from the
  glossary and would each need a decision.
