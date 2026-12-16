//! `tidy-read-channel` — brings one channel's message history into a run.
//! Wraps `conversations.history`. Cursor-paginated; `--all` follows cursors.

use clap::Parser;
use std::process::ExitCode;
use tidy_slack::SlackClient;

#[derive(Parser)]
#[command(about = "Reads one channel's message history as JSON lines.")]
struct Args {
    /// Channel ID (from tidy-list-channels).
    channel: String,
    /// Follow cursors until the history ends.
    #[arg(long)]
    all: bool,
    /// Page size.
    #[arg(long, default_value_t = 100)]
    limit: u32,
    /// Resume from a cursor printed by an earlier run.
    #[arg(long, default_value = "")]
    cursor: String,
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

    let mut cursor = args.cursor;
    loop {
        match client.read_channel(&args.channel, args.limit, &cursor) {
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
