//! CLI: raw Binance session → data/processed/... ticks.jsonl

use std::path::PathBuf;

use anyhow::Result;
use binance_process::io::{default_output_dir, process_session, ProcessConfig};
use clap::Parser;
use tracing::info;

#[derive(Debug, Parser)]
#[command(
    name = "binance_process",
    about = "Convert raw capture session to processed LOB ticks + features"
)]
struct Args {
    /// Raw session directory (…/sessions/session_YYYYMMDD_HHMMSS)
    session: PathBuf,

    /// Repo root (for default output under data/processed/…)
    #[arg(long, default_value = ".")]
    root: PathBuf,

    /// Override output directory
    #[arg(long)]
    out: Option<PathBuf>,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let args = Args::parse();
    let out = match args.out {
        Some(p) => p,
        None => default_output_dir(&args.root, &args.session)?,
    };

    let summary = process_session(&ProcessConfig {
        session_dir: args.session,
        output_dir: out,
    })?;

    info!(
        out = %summary.output_dir,
        ticks = summary.ticks_written,
        depths = summary.depths,
        trades = summary.trades,
        crossed = summary.crossed_samples,
        "processed"
    );
    println!("{}", summary.output_dir);
    Ok(())
}
