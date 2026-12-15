use anyhow::{Context, Result};
use lob::{parse_decimal_to_ticks, OrderBook, DEFAULT_SCALE};
use serde::Serialize;
use serde_json::Value;

use crate::features::{compute_features, TobState};

#[derive(Debug, Clone, Serialize)]
pub struct ProcessedTick {
    pub seq: u64,
    pub recv_ts_ns: Option<u64>,
    pub exch_ts_ms: Option<u64>,
    pub event: String,
    pub bid_px: Option<i64>,
    pub bid_qty: i64,
    pub ask_px: Option<i64>,
    pub ask_qty: i64,
    pub spread: Option<i64>,
    pub mid: Option<i64>,
    pub delta_mid: Option<i64>,
    pub obi: Option<f64>,
    pub ofi: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_px: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_qty: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_buyer_maker: Option<bool>,
    pub crossed: bool,
}

#[derive(Debug, serde::Deserialize)]
struct EventLine {
    seq: u64,
    #[serde(default)]
    recv_ts_ns: Option<u64>,
    #[serde(default)]
    exch_ts_ms: Option<u64>,
    #[serde(rename = "type")]
    ty: String,
    payload: Value,
}

pub struct ReplayStats {
    pub ticks_written: u64,
    pub snapshots: u64,
    pub depths: u64,
    pub trades: u64,
    pub gaps: u64,
    pub resyncs: u64,
    pub parse_errors: u64,
    pub crossed_samples: u64,
}

/// Replay raw events.jsonl lines → processed ticks (callback).
pub fn replay_events<F>(lines: impl Iterator<Item = std::io::Result<String>>, mut on_tick: F) -> Result<ReplayStats>
where
    F: FnMut(ProcessedTick) -> Result<()>,
{
    let mut book = OrderBook::new();
    let mut prev = TobState::default();
    let mut live = false;
    let mut stats = ReplayStats {
        ticks_written: 0,
        snapshots: 0,
        depths: 0,
        trades: 0,
        gaps: 0,
        resyncs: 0,
        parse_errors: 0,
        crossed_samples: 0,
    };

    for line in lines {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let ev: EventLine = match serde_json::from_str(&line) {
            Ok(e) => e,
            Err(_) => {
                stats.parse_errors += 1;
                continue;
            }
        };

        match ev.ty.as_str() {
            "SNAPSHOT" => {
                apply_snapshot(&mut book, &ev.payload)?;
                live = true;
                stats.snapshots += 1;
                emit_book_tick(
                    &mut on_tick,
                    &mut stats,
                    &mut prev,
                    &book,
                    ev.seq,
                    ev.recv_ts_ns,
                    ev.exch_ts_ms,
                    "SNAPSHOT",
                    None,
                    None,
                    None,
                )?;
            }
            "DEPTH" if live => {
                apply_depth(&mut book, &ev.payload)?;
                stats.depths += 1;
                emit_book_tick(
                    &mut on_tick,
                    &mut stats,
                    &mut prev,
                    &book,
                    ev.seq,
                    ev.recv_ts_ns,
                    ev.exch_ts_ms,
                    "DEPTH",
                    None,
                    None,
                    None,
                )?;
            }
            "TRADE" if live => {
                stats.trades += 1;
                let (tpx, tqty, maker) = parse_trade(&ev.payload)?;
                emit_book_tick(
                    &mut on_tick,
                    &mut stats,
                    &mut prev,
                    &book,
                    ev.seq,
                    ev.recv_ts_ns,
                    ev.exch_ts_ms,
                    "TRADE",
                    tpx,
                    tqty,
                    maker,
                )?;
            }
            "GAP" => stats.gaps += 1,
            "RESYNC" => {
                stats.resyncs += 1;
                live = false;
                prev = TobState::default();
            }
            _ => {}
        }
    }

    Ok(stats)
}

fn emit_book_tick<F>(
    on_tick: &mut F,
    stats: &mut ReplayStats,
    prev: &mut TobState,
    book: &OrderBook,
    seq: u64,
    recv_ts_ns: Option<u64>,
    exch_ts_ms: Option<u64>,
    event: &str,
    trade_px: Option<i64>,
    trade_qty: Option<i64>,
    trade_buyer_maker: Option<bool>,
) -> Result<()>
where
    F: FnMut(ProcessedTick) -> Result<()>,
{
    let cur = TobState::from(book.tob());
    let feats = compute_features(prev, &cur);
    let crossed = cur.bid_px.zip(cur.ask_px).is_some_and(|(b, a)| b > a);
    if crossed {
        stats.crossed_samples += 1;
    }

    let tick = ProcessedTick {
        seq,
        recv_ts_ns,
        exch_ts_ms,
        event: event.to_string(),
        bid_px: cur.bid_px,
        bid_qty: cur.bid_qty,
        ask_px: cur.ask_px,
        ask_qty: cur.ask_qty,
        spread: feats.spread,
        mid: feats.mid,
        delta_mid: feats.delta_mid,
        obi: feats.obi,
        ofi: feats.ofi,
        trade_px,
        trade_qty,
        trade_buyer_maker,
        crossed,
    };
    on_tick(tick)?;
    stats.ticks_written += 1;
    *prev = cur;
    Ok(())
}

fn apply_snapshot(book: &mut OrderBook, payload: &Value) -> Result<()> {
    let last_id = payload
        .get("lastUpdateId")
        .and_then(|v| v.as_u64())
        .context("lastUpdateId")?;
    let bids = parse_levels(payload.get("bids").context("bids")?)?;
    let asks = parse_levels(payload.get("asks").context("asks")?)?;
    book.apply_snapshot(last_id, &bids, &asks);
    Ok(())
}

fn apply_depth(book: &mut OrderBook, payload: &Value) -> Result<()> {
    let u = payload.get("u").and_then(|v| v.as_u64()).context("u")?;
    let bids = parse_levels(payload.get("b").context("b")?)?;
    let asks = parse_levels(payload.get("a").context("a")?)?;
    book.apply_depth_diff(u, &bids, &asks);
    Ok(())
}

fn parse_trade(payload: &Value) -> Result<(Option<i64>, Option<i64>, Option<bool>)> {
    let px = payload
        .get("p")
        .and_then(|v| v.as_str())
        .and_then(|s| parse_decimal_to_ticks(s, DEFAULT_SCALE));
    let qty = payload
        .get("q")
        .and_then(|v| v.as_str())
        .and_then(|s| parse_decimal_to_ticks(s, DEFAULT_SCALE));
    let maker = payload.get("m").and_then(|v| v.as_bool());
    Ok((px, qty, maker))
}

fn parse_levels(v: &Value) -> Result<Vec<(i64, i64)>> {
    let arr = v.as_array().context("levels array")?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let pair = item.as_array().context("level pair")?;
        let p = pair.first().and_then(|x| x.as_str()).context("price")?;
        let q = pair.get(1).and_then(|x| x.as_str()).context("qty")?;
        let pt = parse_decimal_to_ticks(p, DEFAULT_SCALE).context("price ticks")?;
        let qt = parse_decimal_to_ticks(q, DEFAULT_SCALE).context("qty ticks")?;
        out.push((pt, qt));
    }
    Ok(out)
}
