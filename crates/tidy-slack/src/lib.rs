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

/// Domain tag — disambiguates same-named recipes across cookbooks.
/// Emitted by `tidy-check-slack` so the caller knows which
/// implementation answered.
pub const DOMAIN: &str = "slack";

/// Every environment variable this cookbook reads — the runtime form of
/// the greppable credential surface (see docs/ADDING-A-RECIPE.md).
pub const ENV_VARS: &[&str] = &["SLACK_BOT_TOKEN", "TIDY_SLACK_API"];

/// The shared probe contract. Every cookbook's `tidy-check-<domain>`
/// emits this exact string, which makes the rule "same name ⇒ same
/// contract" machine-checkable across cookbooks.
pub const PROBE_CONTRACT: &str = "prove-credential-name-identity";

/// Test seam: `TIDY_SLACK_API` overrides the base URL at client
/// construction. Lets tests exercise real HTTP with zero credentials
/// and zero external network.
fn api_base() -> String {
    std::env::var("TIDY_SLACK_API").unwrap_or_else(|_| API.to_string())
}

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
    base: String,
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
            base: api_base(),
        }
    }

    /// Constructor with an explicit API base — for tests and for a
    /// future self-hosted gateway.
    pub fn with_base(token: impl Into<String>, base: impl Into<String>) -> Self {
        let mut c = Self::new(token);
        c.base = base.into();
        c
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
            .post(format!("{}/{method}", self.base))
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    /// Minimal stub Slack API: one thread, serves each queued response
    /// to whichever request arrives. Asserts the bearer token rides.
    struct Stub {
        base: String,
        seen: mpsc::Receiver<String>,
    }

    /// One canned response: (path-suffix, status, extra headers, body).
    type Route = (
        &'static str,
        u16,
        Vec<(&'static str, &'static str)>,
        &'static str,
    );

    impl Stub {
        /// `routes` — served in request order.
        fn start(routes: Vec<Route>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://{}", listener.local_addr().unwrap());
            let (tx, seen) = mpsc::channel();
            std::thread::spawn(move || {
                for (suffix, status, headers, body) in routes {
                    let (stream, _) = listener.accept().unwrap();
                    let mut reader = BufReader::new(stream);
                    // Read request line + headers + fixed body.
                    let mut request = String::new();
                    let mut content_length = 0usize;
                    loop {
                        let mut line = String::new();
                        reader.read_line(&mut line).unwrap();
                        let l = line.trim().to_string();
                        if l.is_empty() {
                            break;
                        }
                        if let Some(v) = l.to_ascii_lowercase().strip_prefix("content-length: ") {
                            content_length = v.trim().parse().unwrap_or(0);
                        }
                        request.push_str(&l);
                        request.push(' ');
                    }
                    let mut buf = vec![0u8; content_length];
                    reader.read_exact(&mut buf).unwrap();
                    request.push_str(&String::from_utf8_lossy(&buf));
                    assert!(
                        request.contains(suffix),
                        "stub expected path *{suffix}, got request: {request}"
                    );
                    tx.send(request).unwrap();
                    let mut stream = reader.into_inner();
                    let status_text = match status {
                        200 => "OK",
                        429 => "Too Many Requests",
                        _ => "Error",
                    };
                    let mut resp = format!(
                        "HTTP/1.1 {status} {status_text}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n",
                        body.len()
                    );
                    for (k, v) in headers {
                        resp.push_str(&format!("{k}: {v}\r\n"));
                    }
                    resp.push_str("\r\n");
                    resp.push_str(body);
                    stream.write_all(resp.as_bytes()).unwrap();
                }
            });
            Self { base, seen }
        }
    }

    #[test]
    fn check_access_parses_auth_test() {
        let stub = Stub::start(vec![(
            "auth.test",
            200,
            vec![],
            r#"{"ok":true,"url":"https://floodcaster.slack.com/","team":"Floodcaster","user":"tidybot","user_id":"U1","team_id":"T1","bot_id":"B1"}"#,
        )]);
        let client = SlackClient::with_base("xoxb-test", &stub.base);
        let a = client.check_access().unwrap();
        assert_eq!(a.team, "Floodcaster");
        assert_eq!(a.bot_id, "B1");
        // Bearer token must ride the request.
        let req = stub.seen.recv().unwrap();
        assert!(req.contains("authorization: Bearer xoxb-test"), "{req}");
    }

    #[test]
    fn ok_false_inside_200_is_api_error() {
        let stub = Stub::start(vec![(
            "conversations.history",
            200,
            vec![],
            r#"{"ok":false,"error":"channel_not_found"}"#,
        )]);
        let client = SlackClient::with_base("xoxb-test", &stub.base);
        let err = client.read_channel("C999", 10, "").unwrap_err();
        assert_eq!(err.code(), "tidy-slack/api");
        assert_eq!(err.group(), "fix_the_input");
        assert!(err.to_string().contains("channel_not_found"));
    }

    #[test]
    fn rate_limit_reads_retry_after() {
        let stub = Stub::start(vec![(
            "conversations.list",
            429,
            vec![("retry-after", "17")],
            "{}",
        )]);
        let client = SlackClient::with_base("xoxb-test", &stub.base);
        match client.list_channels(10, "") {
            Err(SlackError::RateLimited { retry_after_secs }) => {
                assert_eq!(retry_after_secs, 17)
            }
            other => panic!("expected RateLimited, got {other:?}"),
        }
    }

    #[test]
    fn channels_page_carries_cursor() {
        let stub = Stub::start(vec![(
            "conversations.list",
            200,
            vec![],
            r#"{"ok":true,"channels":[{"id":"C1","name":"general","is_member":true,"num_members":5}],"response_metadata":{"next_cursor":"dGVhbQ=="}}"#,
        )]);
        let client = SlackClient::with_base("xoxb-test", &stub.base);
        let page = client.list_channels(10, "").unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].name, "general");
        assert_eq!(page.next_cursor, "dGVhbQ==");
        // Request body carried limit + cursor + types.
        let req = stub.seen.recv().unwrap();
        assert!(req.contains("\"limit\":10"), "{req}");
    }

    #[test]
    fn write_message_returns_ts_and_threads() {
        let stub = Stub::start(vec![(
            "chat.postMessage",
            200,
            vec![],
            r#"{"ok":true,"channel":"C1","ts":"1700000000.000100","message":{"text":"hi"}}"#,
        )]);
        let client = SlackClient::with_base("xoxb-test", &stub.base);
        let ts = client
            .write_message("C1", "hi", Some("1700000000.000001"))
            .unwrap();
        assert_eq!(ts, "1700000000.000100");
        let req = stub.seen.recv().unwrap();
        assert!(req.contains("thread_ts"), "{req}");
    }

    #[test]
    fn missing_token_is_namespaced() {
        // From a token-less environment the error carries code + group.
        let e = SlackError::TokenMissing;
        assert_eq!(e.code(), "tidy-slack/token_missing");
        assert_eq!(e.group(), "ask_for_permission");
    }
}
