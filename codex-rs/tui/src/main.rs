use clap::Parser;
use codex_arg0::arg0_dispatch_or_else;
use codex_tui::Cli;
use codex_tui::run_main;
use codex_utils_cli::CliConfigOverrides;

#[derive(Parser, Debug)]
struct TopCli {
    #[clap(flatten)]
    config_overrides: CliConfigOverrides,

    #[clap(flatten)]
    inner: Cli,
}

fn main() -> anyhow::Result<()> {
    arg0_dispatch_or_else(|codex_linux_sandbox_exe| async move {
        let top_cli = TopCli::parse();
        let mut inner = top_cli.inner;
        inner
            .config_overrides
            .raw_overrides
            .splice(0..0, top_cli.config_overrides.raw_overrides);
        let exit_info = run_main(inner, codex_linux_sandbox_exe).await?;
        let session_id = exit_info.thread_id.map(|id| format!("\"{id}\""));
        let token_usage = exit_info.token_usage;
        eprintln!(
            "{{\"session_id\":{},\"token_usage\":{{\"input_tokens\":{},\"cached_input_tokens\":{},\"output_tokens\":{},\"reasoning_output_tokens\":{},\"total_tokens\":{}}}}}",
            session_id.as_deref().unwrap_or("null"),
            token_usage.input_tokens,
            token_usage.cached_input_tokens,
            token_usage.output_tokens,
            token_usage.reasoning_output_tokens,
            token_usage.total_tokens,
        );
        Ok(())
    })
}
