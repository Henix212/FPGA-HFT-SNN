use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::replay::replay_events;

#[derive(Debug, Clone)]
pub struct ProcessConfig {
    pub session_dir: PathBuf,
    pub output_dir: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct ProcessSummary {
    pub source_session: String,
    pub output_dir: String,
    pub ticks_written: u64,
    pub snapshots: u64,
    pub depths: u64,
    pub trades: u64,
    pub gaps: u64,
    pub resyncs: u64,
    pub parse_errors: u64,
    pub crossed_samples: u64,
    pub processed_at_utc: String,
    pub scale: u32,
}

#[derive(Debug, Deserialize)]
struct RawMeta {
    #[serde(default)]
    exchange: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    event_count: u64,
    #[serde(default)]
    depth_count: u64,
    #[serde(default)]
    trade_count: u64,
}

pub fn process_session(cfg: &ProcessConfig) -> Result<ProcessSummary> {
    let meta_path = cfg.session_dir.join("meta.json");
    let events_path = cfg.session_dir.join("events.jsonl");

    let raw_meta: RawMeta =
        serde_json::from_reader(File::open(&meta_path).context("open meta.json")?)?;

    fs::create_dir_all(&cfg.output_dir)
        .with_context(|| format!("mkdir {}", cfg.output_dir.display()))?;

    let ticks_path = cfg.output_dir.join("ticks.jsonl");
    let out_file = File::create(&ticks_path)?;
    let mut writer = BufWriter::with_capacity(256 * 1024, out_file);

    let file = File::open(&events_path).context("open events.jsonl")?;
    let reader = BufReader::with_capacity(1024 * 1024, file);

    let stats = replay_events(reader.lines(), |tick| {
        serde_json::to_writer(&mut writer, &tick)?;
        writer.write_all(b"\n")?;
        Ok(())
    })?;

    writer.flush()?;

    let summary = ProcessSummary {
        source_session: cfg.session_dir.display().to_string(),
        output_dir: cfg.output_dir.display().to_string(),
        ticks_written: stats.ticks_written,
        snapshots: stats.snapshots,
        depths: stats.depths,
        trades: stats.trades,
        gaps: stats.gaps,
        resyncs: stats.resyncs,
        parse_errors: stats.parse_errors,
        crossed_samples: stats.crossed_samples,
        processed_at_utc: Utc::now().to_rfc3339(),
        scale: lob::DEFAULT_SCALE,
    };

    let out_meta = json!({
        "exchange": raw_meta.exchange,
        "symbol": raw_meta.symbol,
        "source_status": raw_meta.status,
        "source_event_count": raw_meta.event_count,
        "source_depth_count": raw_meta.depth_count,
        "source_trade_count": raw_meta.trade_count,
        "source_session": summary.source_session,
        "ticks_file": "ticks.jsonl",
        "ticks_written": summary.ticks_written,
        "snapshots": summary.snapshots,
        "depths": summary.depths,
        "trades": summary.trades,
        "gaps": summary.gaps,
        "resyncs": summary.resyncs,
        "parse_errors": summary.parse_errors,
        "crossed_samples": summary.crossed_samples,
        "price_qty_scale": summary.scale,
        "processed_at_utc": summary.processed_at_utc,
        "schema": {
            "bid_px_ask_px_mid_spread_delta_mid": "i64 ticks (value * 1e8)",
            "bid_qty_ask_qty_ofi_trade_qty": "i64 ticks (value * 1e8)",
            "obi": "f64 in [-1,1]",
            "event": "SNAPSHOT|DEPTH|TRADE"
        }
    });

    let meta_out = File::create(cfg.output_dir.join("meta.json"))?;
    serde_json::to_writer_pretty(meta_out, &out_meta)?;

    Ok(summary)
}

/// Default processed path mirroring raw layout.
pub fn default_output_dir(repo_root: &Path, session_dir: &Path) -> Result<PathBuf> {
    let name = session_dir
        .file_name()
        .and_then(|s| s.to_str())
        .context("session dir name")?;
    // .../data/raw/binance/btcusdt/sessions/session_X → symbol = btcusdt
    let symbol = session_dir
        .parent() // sessions
        .and_then(|p| p.parent()) // btcusdt
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");
    Ok(repo_root
        .join("data/processed/binance")
        .join(symbol)
        .join(name))
}
