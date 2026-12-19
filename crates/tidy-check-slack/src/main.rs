//! `tidy-check-slack` — proves the Slack token and names the workspace.
//! Wraps `auth.test`. No side effects. Always prints the probe
//! contract on stdout — `status` says ok/fail and `env_vars` declares
//! what the cookbook reads.

use clap::Parser;
use std::process::ExitCode;
use tidy_slack::SlackClient;

#[derive(Parser)]
#[command(about = "Proves the Slack token and names the workspace and bot.")]
struct Args {}

fn fail(e: &tidy_slack::SlackError) -> ExitCode {
    eprintln!("{} {}: {e}", e.code(), e.group());
    println!(
        "{}",
        serde_json::json!({
            "domain": tidy_slack::DOMAIN,
            "contract": tidy_slack::PROBE_CONTRACT,
            "env_vars": tidy_slack::ENV_VARS,
            "status": "fail",
            "error": { "code": e.code(), "group": e.group(), "message": e.to_string() },
        })
    );
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let _args = Args::parse();
    let client = match SlackClient::from_env() {
        Ok(c) => c,
        Err(e) => return fail(&e),
    };
    match client.check_access() {
        Ok(a) => {
            println!(
                "{}",
                serde_json::json!({
                    "domain": tidy_slack::DOMAIN,
                    "contract": tidy_slack::PROBE_CONTRACT,
                    "env_vars": tidy_slack::ENV_VARS,
                    "status": "ok",
                    "access": a,
                })
            );
            ExitCode::SUCCESS
        }
        Err(e) => fail(&e),
    }
}
