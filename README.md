# tidyagent-slack

Slack cookbook for TidyAgent, by Next Shift Consulting LLC.

> **Status: early.** The recipes call the Slack Web API directly and work
> standalone today. Binding them as providers under the `communication`
> capability waits on port traits in `tidyagent` — none of the eight exist yet.

A cookbook is a set of recipes for one domain. Each recipe is a small
binary named `tidy-<verb>-<object>`; shared calls live in the engine crate
`tidy-slack`.

## Recipes

| Recipe | Slack method | Side effects |
|---|---|---|
| `tidy-check-access` | `auth.test` | None. Proves the token; names the workspace and bot. |
| `tidy-list-channels` | `conversations.list` | None. `--all` follows cursors. |
| `tidy-read-channel` | `conversations.history` | None. JSON lines, one message per line. |
| `tidy-read-thread` | `conversations.replies` | None. First line is the parent message. |
| `tidy-write-message` | `chat.postMessage` | **Posts to Slack.** Prints the message `ts`. `--thread <ts>` writes a reply. |

## Credentials

The credential plane is `r-swarm-auth` (KI-9). Recipes never read a
credential store; they read `SLACK_BOT_TOKEN` from the environment that
the gateway injects:

```bash
r-swarm-auth run --env SLACK_BOT_TOKEN=<logical-name> -- tidy-check-access
```

The token is a Slack bot token (`xoxb-…`) with scopes:
`channels:read`, `channels:history`, `chat:write`
(add `groups:read`, `groups:history` for private channels).

## Capability map

| Recipe | Capability (port) | Workflow verb |
|---|---|---|
| check-access, list-channels | communication | (run tooling) |
| read-channel, read-thread | communication | `read` |
| write-message | communication | `write` |

Policy and evidence records attach when the recipes run inside the core;
standalone they only exercise the provider.

## Development

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Every public name passes the naming review — see
[docs/NAMING-REVIEW.md](docs/NAMING-REVIEW.md).

## License

Apache-2.0. See `LICENSE` and `NOTICE`.
