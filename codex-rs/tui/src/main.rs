use clap::Parser;
use codex_arg0::arg0_dispatch_or_else;
use codex_tui::Cli;
use codex_tui::run_main;
use codex_utils_cli::CliConfigOverrides;
use serde_json::json;

#[derive(Parser, Debug)]
struct TopCli {
    #[clap(flatten)]
    config_overrides: CliConfigOverrides,

    /// Resume a previous interactive session by id or thread name.
    #[arg(long = "resume", value_name = "SESSION_ID")]
    resume_session_id: Option<String>,

    #[clap(flatten)]
    inner: Cli,
}

fn main() -> anyhow::Result<()> {
    arg0_dispatch_or_else(|codex_linux_sandbox_exe| async move {
        let top_cli = TopCli::parse();
        let mut inner = top_cli.inner;
        if let Some(resume_session_id) = top_cli.resume_session_id {
            inner.resume_session_id = Some(resume_session_id);
        }
        inner
            .config_overrides
            .raw_overrides
            .splice(0..0, top_cli.config_overrides.raw_overrides);
        let exit_info = run_main(inner, codex_linux_sandbox_exe).await?;
        let session_id = exit_info.thread_id.map(|id| id.to_string());
        let token_usage = exit_info.token_usage;
        let token_usage_limits = exit_info.token_usage_limits;
        let summary = json!({
            "session_id": session_id,
            "token_usage": {
                "input_tokens": token_usage.input_tokens,
                "cached_input_tokens": token_usage.cached_input_tokens,
                "output_tokens": token_usage.output_tokens,
                "reasoning_output_tokens": token_usage.reasoning_output_tokens,
                "total_tokens": token_usage.total_tokens,
            },
            "token_usage_limits": token_usage_limits,
        });
        let summary = serde_json::to_string(&summary)?;
        eprintln!("{summary}");
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn parse_resume_flag() {
        let cli = TopCli::parse_from(["codex-tui", "--resume", "session-123"]);
        assert_eq!(cli.resume_session_id.as_deref(), Some("session-123"));
    }

    #[test]
    fn parse_resume_flag_with_prompt() {
        let cli = TopCli::parse_from(["codex-tui", "--resume", "session-123", "continue"]);
        assert_eq!(cli.resume_session_id.as_deref(), Some("session-123"));
        assert_eq!(cli.inner.prompt.as_deref(), Some("continue"));
    }
}
