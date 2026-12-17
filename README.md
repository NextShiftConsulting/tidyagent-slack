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

## Surfaces

Two paths into Slack, same API and same credential plane:

- **This cookbook** — `tidy-*` binaries. Use it for scripts, lanes,
  headless agents, and anywhere an MCP host isn't wired.
- **Slack MCP servers** — conversational tools. Inside Next Shift
  Consulting the read and write paths are split across servers
  (read-only channel/history tools; a separate
  `conversations_add_message` write tool). Use them inside
  MCP-capable agents.

Headless → cookbook; interactive → MCP.

## Build and run

```bash
cargo build                      # debug binaries
cargo build --release            # release binaries
```

Binaries land in `target/<profile>/` (or `$CARGO_TARGET_DIR/<profile>/`
when that variable is set). Each recipe is also installable:

```bash
cargo install --path crates/tidy-list-channels
```

## Credentials

Every recipe reads `SLACK_BOT_TOKEN` from its environment. Set it any
way you like:

```bash
export SLACK_BOT_TOKEN=xoxb-…        # direct
tidy-list-channels
```

Inside Next Shift Consulting the token arrives through the
`r-swarm-auth` credential gateway instead — same variable, injected at
launch:

```bash
r-swarm-auth run --env SLACK_BOT_TOKEN=<logical-name> -- tidy-list-channels
```

Required token: a Slack **bot token** (`xoxb-…`) with scopes
`channels:read`, `channels:history`, `chat:write`
(plus `groups:read`, `groups:history` for private channels).

## Recipes

| Recipe | Slack method | Side effects |
|---|---|---|
| `tidy-check-access` | `auth.test` | None. Proves the token; names the workspace and bot. |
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
tidy-check-access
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

## Adding a recipe

See [docs/ADDING-A-RECIPE.md](docs/ADDING-A-RECIPE.md). Public names are
reviewed against [docs/NAMING-REVIEW.md](docs/NAMING-REVIEW.md).

## Development

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## License

Apache-2.0. See `LICENSE` and `NOTICE`.
