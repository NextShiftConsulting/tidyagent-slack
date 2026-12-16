//! `tidy-write-message` — exports a message to a channel.
//! Wraps `chat.postMessage`. With `--thread` it writes a reply inside
//! that thread. Prints the message `ts` — the anchor for later reads.
//! This is the only recipe with a visible side effect.

use clap::Parser;
use std::io::Read;
use std::process::ExitCode;
use tidy_slack::SlackClient;

#[derive(Parser)]
#[command(about = "Writes a message to a channel. Prints the message ts.")]
struct Args {
    /// Channel ID (from tidy-list-channels).
    channel: String,
    /// Message text. Reads stdin when omitted.
    #[arg(long)]
    text: Option<String>,
    /// Write a reply inside this thread (parent message ts).
    #[arg(long)]
    thread: Option<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let text = match args.text {
        Some(t) => t,
        None => {
            let mut buf = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
                eprintln!("tidy-write-message/input fix_the_input: stdin: {e}");
                return ExitCode::FAILURE;
            }
            buf
        }
    };
    if text.trim().is_empty() {
        eprintln!("tidy-write-message/empty_text fix_the_input: message text is empty");
        return ExitCode::FAILURE;
    }

    let client = match SlackClient::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };

    match client.write_message(&args.channel, &text, args.thread.as_deref()) {
        Ok(ts) => {
            println!(
                "{}",
                serde_json::to_string(&serde_json::json!({
                    "channel": args.channel, "ts": ts
                }))
                .unwrap()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
