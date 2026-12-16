//! `tidy-list-channels` — shows the workspace channels the bot can see.
//! Wraps `conversations.list`. Cursor-paginated; `--all` follows cursors.

use clap::Parser;
use std::process::ExitCode;
use tidy_slack::SlackClient;

#[derive(Parser)]
#[command(about = "Shows the workspace channels the bot can see.")]
struct Args {
    /// Follow cursors until the list ends.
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
        match client.list_channels(args.limit, &cursor) {
            Ok(page) => {
                for c in &page.items {
                    println!(
                        "{}\t{}\tmembers={}\tarchived={}",
                        c.id, c.name, c.num_members, c.is_archived
                    );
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
