//! Soft-book replay + checks for a capture session (docs/CAPTURE_LOB_TRADES.md §6).

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Parser;
use lob::{parse_decimal_to_ticks, OrderBook, DEFAULT_SCALE};
use serde::Deserialize;
use serde_json::Value;
use tracing::{error, info, warn};

#[derive(Debug, Parser)]
struct Args {
    /// Path to session directory (contains meta.json + events.jsonl)
    session: PathBuf,

    /// Max allowed fraction of samples with crossed book (0.0–1.0)
    #[arg(long, default_value_t = 0.01)]
    max_cross_frac: f64,
}

#[derive(Debug, Deserialize)]
struct Meta {
    status: String,
    depth_count: u64,
    trade_count: u64,
    gap_count: u64,
    resync_count: u64,
    event_count: u64,
}

#[derive(Debug, Deserialize)]
struct EventLine {
    #[allow(dead_code)]
    seq: u64,
    #[serde(rename = "type")]
    ty: String,
    payload: Value,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let args = Args::parse();
    let meta_path = args.session.join("meta.json");
    let events_path = args.session.join("events.jsonl");

    let meta: Meta = serde_json::from_reader(File::open(&meta_path).context("meta.json")?)?;
    info!(
        status = %meta.status,
        events = meta.event_count,
        depth = meta.depth_count,
        trades = meta.trade_count,
        gaps = meta.gap_count,
        resyncs = meta.resync_count,
        "meta"
    );

    let mut ok = true;
    if meta.status != "clean" && meta.status != "aborted" {
        error!(status = %meta.status, "unexpected status");
        ok = false;
    }
    if meta.depth_count == 0 {
        error!("depth_count == 0");
        ok = false;
    }
    if meta.trade_count == 0 {
        error!("trade_count == 0");
        ok = false;
    }

    let file = File::open(&events_path).context("events.jsonl")?;
    let reader = BufReader::with_capacity(1024 * 1024, file);

    let mut book = OrderBook::new();
    let mut tob_samples: u64 = 0;
    let mut crossed: u64 = 0;
    let mut gaps = 0u64;
    let mut resyncs = 0u64;
    let mut parse_err = 0u64;
    let mut live = false;

    for (lineno, line) in reader.lines().enumerate() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let ev: EventLine = match serde_json::from_str(&line) {
            Ok(e) => e,
            Err(e) => {
                parse_err += 1;
                warn!(lineno = lineno + 1, error = %e, "bad jsonl line");
                continue;
            }
        };

        match ev.ty.as_str() {
            "SNAPSHOT" => {
                apply_snapshot_payload(&mut book, &ev.payload)?;
                live = true;
                sample_tob(&book, &mut tob_samples, &mut crossed);
            }
            "DEPTH" if live => {
                if let Err(e) = apply_depth_payload(&mut book, &ev.payload) {
                    parse_err += 1;
                    warn!(error = %e, "depth apply failed");
                } else {
                    sample_tob(&book, &mut tob_samples, &mut crossed);
                }
            }
            "GAP" => gaps += 1,
            "RESYNC" => {
                resyncs += 1;
                live = false; // wait for next SNAPSHOT
            }
            "TRADE" | "DEPTH" => {}
            other => warn!(%other, "unknown event type"),
        }
    }

    let cross_frac = if tob_samples == 0 {
        0.0
    } else {
        crossed as f64 / tob_samples as f64
    };

    info!(
        tob_samples,
        crossed,
        cross_frac,
        gaps,
        resyncs,
        parse_err,
        final_bid = ?book.tob().bid_price,
        final_ask = ?book.tob().ask_price,
        "replay summary"
    );

    if cross_frac > args.max_cross_frac {
        error!(
            cross_frac,
            max = args.max_cross_frac,
            "too many crossed TOB samples — sync bug?"
        );
        ok = false;
    }
    if parse_err > 0 {
        warn!(parse_err, "had parse errors");
    }

    if ok {
        info!("VALIDATION OK");
        Ok(())
    } else {
        bail!("VALIDATION FAILED");
    }
}

fn sample_tob(book: &OrderBook, samples: &mut u64, crossed: &mut u64) {
    let tob = book.tob();
    if tob.bid_price.is_some() && tob.ask_price.is_some() {
        *samples += 1;
        if tob.is_crossed() {
            *crossed += 1;
        }
    }
}

fn apply_snapshot_payload(book: &mut OrderBook, payload: &Value) -> Result<()> {
    let last_id = payload
        .get("lastUpdateId")
        .and_then(|v| v.as_u64())
        .context("lastUpdateId")?;
    let bids = parse_levels(payload.get("bids").context("bids")?)?;
    let asks = parse_levels(payload.get("asks").context("asks")?)?;
    book.apply_snapshot(last_id, &bids, &asks);
    Ok(())
}

fn apply_depth_payload(book: &mut OrderBook, payload: &Value) -> Result<()> {
    let u = payload
        .get("u")
        .and_then(|v| v.as_u64())
        .context("u")?;
    let bids = parse_levels(payload.get("b").context("b")?)?;
    let asks = parse_levels(payload.get("a").context("a")?)?;
    book.apply_depth_diff(u, &bids, &asks);
    Ok(())
}

fn parse_levels(v: &Value) -> Result<Vec<(i64, i64)>> {
    let arr = v.as_array().context("levels array")?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let pair = item.as_array().context("level pair")?;
        let p = pair[0].as_str().context("price str")?;
        let q = pair[1].as_str().context("qty str")?;
        let pt = parse_decimal_to_ticks(p, DEFAULT_SCALE).context("price ticks")?;
        let qt = parse_decimal_to_ticks(q, DEFAULT_SCALE).context("qty ticks")?;
        out.push((pt, qt));
    }
    Ok(out)
}
