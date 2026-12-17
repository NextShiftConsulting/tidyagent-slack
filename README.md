# tidyagent-slack

Slack cookbook for TidyAgent, by Next Shift Consulting LLC.

A cookbook is a set of recipes for one domain. Here each recipe is a
small command-line program named `tidy-<verb>-<object>` that wraps one
Slack Web API call. Shared logic — HTTP, auth, pagination, errors — lives
in the `tidy-slack` engine crate so the recipes stay thin.

TidyAgent is Next Shift Consulting's governed agent runtime (a separate
repository). These recipes run standalone today: they need only a Slack
bot token. When TidyAgent's ports exist, the same calls bind as
providers of the `communication` capability.

## Install

**Windows** — PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/NextShiftConsulting/tidyagent-slack/releases/download/v0.1.0/tidy-check-slack-installer.ps1 | iex"
```

**macOS / Linux**:

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/NextShiftConsulting/tidyagent-slack/releases/download/v0.1.0/tidy-check-slack-installer.sh | sh
```

That installs `tidy-check-slack`. Swap the recipe name for the
others — `tidy-list-channels`, `tidy-write-message`, and so on;
every recipe has an installer on the
[Releases](https://github.com/NextShiftConsulting/tidyagent-slack/releases)
page.

## Credentials

Every recipe reads `SLACK_BOT_TOKEN` from its environment. Let a
credential service put it there when the recipe starts. If you do not
have one, use a password manager that can start a program with a key
in its environment.

Do not put the key in a file or type it into a command: the shell
saves what you type.

Required token: a Slack **bot token** (`xoxb-…`) with scopes
`channels:read`, `channels:history`, `chat:write`
(plus `groups:read`, `groups:history` for private channels).

## Recipes

| Recipe | Slack method | Side effects |
|---|---|---|
| `tidy-check-slack` | `auth.test` | None. Proves the token; names the workspace and bot. |
| `tidy-list-channels` | `conversations.list` | None. `--all` follows cursors. |
| `tidy-read-channel` | `conversations.history` | None. One message per line. |
| `tidy-read-thread` | `conversations.replies` | None. First line is the parent message. |
| `tidy-write-message` | `chat.postMessage` | **Posts to Slack.** `--thread <ts>` writes a reply. |

## Output conventions

- **Stdout is JSON.** Single results print one JSON object; lists and
  histories print JSON lines (one object per line). `next_cursor`, when
  there is more, goes to **stderr** so piping stdout stays clean.
- **Errors print `<program>/<problem> <group>: <message>` on stderr** —
  e.g. `tidy-slack/rate_limited try_again_later: rate limited by Slack;
  retry after 30s`. The group names the caller's next action:
  `fix_the_input`, `fix_the_settings`, `ask_for_permission`,
  `try_again_later`, `report_a_bug`.

## Examples

```bash
tidy-check-slack
# {"ok":true,"url":"https://example.slack.com/","team":"Example","user":"tidybot", ...}

tidy-list-channels --limit 2
# {"id":"C01","name":"general","is_member":true,"is_archived":false,"num_members":12}
# {"id":"C02","name":"random","is_member":true,"is_archived":false,"num_members":9}

tidy-read-channel C01 --limit 5
# {"kind":"message","ts":"1700000000.000100","user":"U1","text":"hello", ...}

tidy-write-message C01 --text "status: green"
# {"channel":"C01","ts":"1700000001.000200"}

tidy-read-thread C01 1700000001.000200
```

## Adding new recipes

A recipe is one small program that wraps one API call — adding one
is the normal way to make this cookbook do more, not a big rewrite.
[docs/ADDING-A-RECIPE.md](docs/ADDING-A-RECIPE.md) walks through a
whole example end to end; public names are reviewed against
[docs/NAMING-REVIEW.md](docs/NAMING-REVIEW.md). Share what you build
by opening a pull request — or publish your own `tidyagent-<domain>`
repository and `tidy-get` installs it the same way.

You need [Rust](https://rustup.rs) installed to work on this repo.
Clone it, then:

```bash
cargo build                      # build all recipes
cargo install --path crates/tidy-list-channels   # install one
```

To check your work before sending it — `cargo clippy` checks the
code for problems and `cargo test` runs the tests that prove it
still works:

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## License

Apache-2.0. See `LICENSE` and `NOTICE`.
