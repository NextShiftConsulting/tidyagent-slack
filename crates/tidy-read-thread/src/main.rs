//! `tidy-read-thread` — brings one thread's replies into a run.
//! Wraps `conversations.replies`. First item is the parent message.

use clap::Parser;
use std::process::ExitCode;
use tidy_slack::SlackClient;

#[derive(Parser)]
#[command(about = "Reads one thread's replies as JSON lines.")]
struct Args {
    /// Channel ID (from tidy-list-channels).
    channel: String,
    /// Parent message timestamp (the thread anchor).
    thread_ts: String,
    /// Follow cursors until the thread ends.
    #[arg(long)]
    all: bool,
    /// Page size.
    #[arg(long, default_value_t = 100)]
    limit: u32,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let client = match SlackClient::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };

    let mut cursor = String::new();
    loop {
        match client.read_thread(&args.channel, &args.thread_ts, args.limit, &cursor) {
            Ok(page) => {
                for m in &page.items {
                    println!("{}", serde_json::to_string(m).unwrap());
                }
                if !args.all || page.next_cursor.is_empty() {
                    if !page.next_cursor.is_empty() {
                        eprintln!("next_cursor: {}", page.next_cursor);
                    }
                    return ExitCode::SUCCESS;
                }
                cursor = page.next_cursor;
            }
            Err(e) => {
                eprintln!("{} {}: {e}", e.code(), e.group());
                return ExitCode::FAILURE;
            }
        }
    }
}
