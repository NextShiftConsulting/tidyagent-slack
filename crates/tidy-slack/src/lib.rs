//! `tidy-slack` — engine crate for the `tidyagent-slack` cookbook.
//!
//! Minimal Slack Web API provider for the `communication` capability
//! (user word: messages). The credential plane is not part of this crate:
//! callers receive `SLACK_BOT_TOKEN` from the `r-swarm-auth` gateway and
//! pass it to [`SlackClient::new`]; [`SlackClient::from_env`] is a thin
//! convenience for recipe binaries.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const API: &str = "https://slack.com/api";

/// Error codes use the `<program>/<problem>` namespace. The user-facing
/// next action follows the error groups in the TidyAgents glossary §6.
#[derive(Debug, thiserror::Error)]
pub enum SlackError {
    /// `tidy-slack/token_missing` — Ask for permission.
    #[error("SLACK_BOT_TOKEN is not set; resolve it through the credential gateway")]
    TokenMissing,

    /// `tidy-slack/rate_limited` — Try again later.
    #[error("rate limited by Slack; retry after {retry_after_secs}s")]
    RateLimited { retry_after_secs: u64 },

    /// `tidy-slack/api` — group depends on the Slack `error` string.
    #[error("slack api error: {code}")]
    Api { code: String },

    /// `tidy-slack/http` — Try again later (transport failure).
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
}

impl SlackError {
    /// Namespaced error code for records and logs.
    pub fn code(&self) -> &'static str {
        match self {
            Self::TokenMissing => "tidy-slack/token_missing",
            Self::RateLimited { .. } => "tidy-slack/rate_limited",
            Self::Api { .. } => "tidy-slack/api",
            Self::Http(_) => "tidy-slack/http",
        }
    }

    /// Glossary §6 error group: the user's next action.
    pub fn group(&self) -> &'static str {
        match self {
            Self::TokenMissing => "ask_for_permission",
            Self::RateLimited { .. } | Self::Http(_) => "try_again_later",
            Self::Api { code } => match code.as_str() {
                "channel_not_found" | "invalid_auth" | "missing_scope" | "not_in_channel" => {
                    "fix_the_input"
                }
                "ratelimited" => "try_again_later",
                _ => "report_a_bug",
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct SlackClient {
    http: reqwest::blocking::Client,
    token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthTest {
    pub ok: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub team: String,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub team_id: String,
    #[serde(default)]
    pub bot_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub is_member: bool,
    #[serde(default)]
    pub is_archived: bool,
    #[serde(default)]
    pub num_members: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Message {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub ts: String,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub thread_ts: Option<String>,
    #[serde(default)]
    pub reply_count: u32,
}

/// One page of results. `next_cursor` is empty when the list ends —
/// Slack paginates with cursors, never offsets.
#[derive(Debug)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next_cursor: String,
}

impl SlackClient {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            http: reqwest::blocking::Client::builder()
                .user_agent("tidyagent-slack/0.1")
                .build()
                .expect("reqwest client"),
            token: token.into(),
        }
    }

    /// Reads `SLACK_BOT_TOKEN` from the environment — populated by
    /// `r-swarm-auth run --env SLACK_BOT_TOKEN=<logical>` at launch.
    /// This crate never touches a credential store itself.
    pub fn from_env() -> Result<Self, SlackError> {
        let token = std::env::var("SLACK_BOT_TOKEN").map_err(|_| SlackError::TokenMissing)?;
        Ok(Self::new(token))
    }

    /// Slack quirk: the API answers HTTP 200 with `{ok:false,error:...}`.
    /// Check `ok` before trusting the body.
    fn call(&self, method: &str, body: &Value) -> Result<Value, SlackError> {
        let resp = self
            .http
            .post(format!("{API}/{method}"))
            .bearer_auth(&self.token)
            .json(body)
            .send()?;

        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let retry_after_secs = resp
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(30);
            return Err(SlackError::RateLimited { retry_after_secs });
        }

        let value: Value = resp.error_for_status()?.json()?;
        if value.get("ok").and_then(Value::as_bool) != Some(true) {
            let code = value
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            return Err(SlackError::Api { code });
        }
        Ok(value)
    }

    fn cursor_of(value: &Value) -> String {
        value
            .pointer("/response_metadata/next_cursor")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    }

    /// `auth.test` — proves the token and names the workspace and bot.
    pub fn check_access(&self) -> Result<AuthTest, SlackError> {
        let v = self.call("auth.test", &json!({}))?;
        Ok(serde_json::from_value(v).unwrap_or_else(|_| {
            serde_json::from_value(json!({"ok": true})).expect("auth.test fallback")
        }))
    }

    /// `conversations.list` — one page of channels.
    pub fn list_channels(&self, limit: u32, cursor: &str) -> Result<Page<Channel>, SlackError> {
        let v = self.call(
            "conversations.list",
            &json!({"limit": limit, "cursor": cursor, "types": "public_channel,private_channel"}),
        )?;
        Ok(Page {
            items: serde_json::from_value(v["channels"].clone()).unwrap_or_default(),
            next_cursor: Self::cursor_of(&v),
        })
    }

    /// `conversations.history` — one page of channel messages.
    pub fn read_channel(
        &self,
        channel: &str,
        limit: u32,
        cursor: &str,
    ) -> Result<Page<Message>, SlackError> {
        let v = self.call(
            "conversations.history",
            &json!({"channel": channel, "limit": limit, "cursor": cursor}),
        )?;
        Ok(Page {
            items: serde_json::from_value(v["messages"].clone()).unwrap_or_default(),
            next_cursor: Self::cursor_of(&v),
        })
    }

    /// `conversations.replies` — all replies on one parent message.
    pub fn read_thread(
        &self,
        channel: &str,
        thread_ts: &str,
        limit: u32,
        cursor: &str,
    ) -> Result<Page<Message>, SlackError> {
        let v = self.call(
            "conversations.replies",
            &json!({"channel": channel, "ts": thread_ts, "limit": limit, "cursor": cursor}),
        )?;
        Ok(Page {
            items: serde_json::from_value(v["messages"].clone()).unwrap_or_default(),
            next_cursor: Self::cursor_of(&v),
        })
    }

    /// `chat.postMessage` — posts a message; returns the message `ts`
    /// which doubles as the thread anchor for `read_thread` or a reply.
    /// `thread_ts` set = a reply inside that thread.
    pub fn write_message(
        &self,
        channel: &str,
        text: &str,
        thread_ts: Option<&str>,
    ) -> Result<String, SlackError> {
        let mut body = json!({"channel": channel, "text": text});
        if let Some(ts) = thread_ts {
            body["thread_ts"] = json!(ts);
        }
        let v = self.call("chat.postMessage", &body)?;
        Ok(v["ts"].as_str().unwrap_or_default().to_string())
    }
}
