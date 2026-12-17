//! `tidy-check-access` — proves the Slack token and names the workspace.
//! Wraps `auth.test`. No side effects.

use clap::Parser;
use std::process::ExitCode;
use tidy_slack::SlackClient;

#[derive(Parser)]
#[command(about = "Proves the Slack token and names the workspace and bot.")]
struct Args {}

fn main() -> ExitCode {
    let _args = Args::parse();
    let client = match SlackClient::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };
    match client.check_access() {
        Ok(a) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "domain": tidy_slack::DOMAIN,
                    "contract": tidy_slack::PROBE_CONTRACT,
                    "access": a,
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
