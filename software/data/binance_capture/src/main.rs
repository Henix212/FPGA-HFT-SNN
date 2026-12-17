//! Joint Binance spot capture: depth@100ms + aggTrade → session folder.
//! Sequence: docs/CAPTURE_LOB_TRADES.md §3.

use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use binance_capture::book_sync::{
    apply_depth_update, is_first_sync_event, levels_to_ticks_pair, DepthApply, SyncState,
};
use binance_capture::session::{SessionWriter, SnapshotRest};
use binance_capture::types::{CombinedStreamMsg, WsData};
use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use lob::OrderBook;
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};

const FLUSH_EVERY: Duration = Duration::from_secs(2);
const WS_CHANNEL_CAP: usize = 8192;

#[derive(Debug, Parser)]
#[command(name = "binance_capture", about = "Capture Binance L2 + aggTrades jointly")]
struct Args {
    #[arg(long, default_value = ".")]
    root: PathBuf,

    #[arg(long, default_value = "BTCUSDT")]
    symbol: String,

    /// Stop after N seconds (0 = until Ctrl+C)
    #[arg(long, default_value_t = 0)]
    duration_secs: u64,

    #[arg(long, default_value_t = 50_000)]
    buffer_cap: usize,
}

enum Inbound {
    Text(Vec<u8>),
    WsClosed,
    WsError(String),
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let args = Args::parse();
    let symbol = args.symbol.to_uppercase();
    let symbol_lower = symbol.to_lowercase();

    let rest_url = format!(
        "https://data-api.binance.vision/api/v3/depth?symbol={symbol}&limit=1000"
    );
    let ws_url = format!(
        "wss://data-stream.binance.vision:443/stream?streams={symbol_lower}@depth@100ms/{symbol_lower}@aggTrade"
    );

    let mut writer = SessionWriter::create(&args.root, &symbol, &rest_url)
        .context("create session")?;
    info!(path = %writer.dir().display(), "session started");

    let (shutdown_tx, mut shutdown_rx) = mpsc::channel::<()>(1);
    {
        let tx = shutdown_tx.clone();
        tokio::spawn(async move {
            let _ = tokio::signal::ctrl_c().await;
            let _ = tx.send(()).await;
        });
    }
    if args.duration_secs > 0 {
        let tx = shutdown_tx.clone();
        let d = args.duration_secs;
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(d)).await;
            info!(secs = d, "duration elapsed — stopping");
            let _ = tx.send(()).await;
        });
    }

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()?;

    let outcome = run_capture(
        &http,
        &ws_url,
        &rest_url,
        &mut writer,
        args.buffer_cap,
        &mut shutdown_rx,
    )
    .await;

    let clean = outcome.is_ok();
    if let Err(ref e) = outcome {
        error!(error = %e, "capture ended with error");
    }
    writer.finalize(if clean { "clean" } else { "aborted" })?;
    info!(
        status = if clean { "clean" } else { "aborted" },
        events = writer.meta.event_count,
        depth = writer.meta.depth_count,
        trades = writer.meta.trade_count,
        resyncs = writer.meta.resync_count,
        gaps = writer.meta.gap_count,
        "session finalized"
    );
    outcome
}

async fn run_capture(
    http: &reqwest::Client,
    ws_url: &str,
    rest_url: &str,
    writer: &mut SessionWriter,
    buffer_cap: usize,
    shutdown_rx: &mut mpsc::Receiver<()>,
) -> Result<()> {
    info!(%ws_url, "connecting websocket");
    let (ws, _) = connect_async(ws_url)
        .await
        .context("websocket connect")?;
    let (mut sink, mut stream) = ws.split();

    let (tx, mut rx) = mpsc::channel::<Inbound>(WS_CHANNEL_CAP);
    tokio::spawn(async move {
        while let Some(msg) = stream.next().await {
            match msg {
                Ok(Message::Text(t)) => {
                    if tx.send(Inbound::Text(t.as_bytes().to_vec())).await.is_err() {
                        break;
                    }
                }
                Ok(Message::Ping(p)) => {
                    let _ = sink.send(Message::Pong(p)).await;
                }
                Ok(Message::Close(_)) => {
                    let _ = tx.send(Inbound::WsClosed).await;
                    break;
                }
                Ok(_) => {}
                Err(e) => {
                    let _ = tx.send(Inbound::WsError(e.to_string())).await;
                    break;
                }
            }
        }
    });

    let mut book = OrderBook::new();
    let mut sync = SyncState::Buffering {
        buffer: Vec::with_capacity(4096),
    };
    let mut snapshot_idx: u32 = 0;
    let mut last_flush = Instant::now();

    // Warm buffer then take snapshot → AwaitingFirst.
    drain_for(&mut rx, shutdown_rx, writer, &mut sync, buffer_cap, Duration::from_millis(500)).await?;
    snapshot_idx += 1;
    begin_snapshot(http, rest_url, writer, &mut book, &mut sync, snapshot_idx).await?;

    let sync_deadline = Instant::now() + Duration::from_secs(30);

    loop {
        tokio::select! {
            _ = shutdown_rx.recv() => {
                writer.flush()?;
                return Ok(());
            }
            inbound = rx.recv() => {
                match inbound {
                    None | Some(Inbound::WsClosed) => {
                        writer.flush()?;
                        return Ok(());
                    }
                    Some(Inbound::WsError(e)) => {
                        writer.flush()?;
                        anyhow::bail!("websocket: {e}");
                    }
                    Some(Inbound::Text(bytes)) => {
                        process_message(
                            http,
                            rest_url,
                            writer,
                            &mut book,
                            &mut sync,
                            &mut snapshot_idx,
                            buffer_cap,
                            &bytes,
                        ).await?;

                        if matches!(sync, SyncState::AwaitingFirst { .. }) && Instant::now() > sync_deadline {
                            anyhow::bail!("timed out waiting for first overlapping depth after snapshot");
                        }

                        if last_flush.elapsed() >= FLUSH_EVERY {
                            writer.flush()?;
                            last_flush = Instant::now();
                            let tob = book.tob();
                            info!(
                                events = writer.meta.event_count,
                                depth = writer.meta.depth_count,
                                trades = writer.meta.trade_count,
                                resyncs = writer.meta.resync_count,
                                gaps = writer.meta.gap_count,
                                bid = ?tob.bid_price,
                                ask = ?tob.ask_price,
                                crossed = tob.is_crossed(),
                                "heartbeat"
                            );
                        }
                    }
                }
            }
        }
    }
}

async fn drain_for(
    rx: &mut mpsc::Receiver<Inbound>,
    shutdown_rx: &mut mpsc::Receiver<()>,
    writer: &mut SessionWriter,
    sync: &mut SyncState,
    buffer_cap: usize,
    dur: Duration,
) -> Result<()> {
    let deadline = Instant::now() + dur;
    while Instant::now() < deadline {
        tokio::select! {
            biased;
            _ = shutdown_rx.recv() => return Ok(()),
            inbound = rx.recv() => {
                match inbound {
                    Some(Inbound::Text(bytes)) => {
                        ingest_while_buffering(writer, sync, buffer_cap, &bytes)?;
                    }
                    Some(Inbound::WsClosed) | None => return Ok(()),
                    Some(Inbound::WsError(e)) => anyhow::bail!("websocket: {e}"),
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(20)) => {}
        }
    }
    Ok(())
}

async fn begin_snapshot(
    http: &reqwest::Client,
    rest_url: &str,
    writer: &mut SessionWriter,
    book: &mut OrderBook,
    sync: &mut SyncState,
    snapshot_idx: u32,
) -> Result<()> {
    let snap = fetch_snapshot(http, rest_url).await?;
    writer.write_snapshot(snapshot_idx, &snap)?;
    let (bids, asks) = levels_to_ticks_pair(&snap.bids, &snap.asks)?;
    book.apply_snapshot(snap.last_update_id, &bids, &asks);
    let payload = serde_json::to_value(&snap)?;
    writer.write_event("SNAPSHOT", now_ns(), None, payload, false, false)?;

    let last_id = snap.last_update_id;
    let buffered = match sync {
        SyncState::Buffering { buffer } => std::mem::take(buffer),
        _ => Vec::new(),
    };

    // Drop stale; try to lock first event from buffer.
    let mut pending = Vec::new();
    let mut became_live = false;
    let mut local_u = last_id;
    for d in buffered {
        if d.final_update_id < last_id {
            continue;
        }
        if !became_live {
            if is_first_sync_event(&d, last_id) {
                match apply_depth_update(book, last_id, &d) {
                    DepthApply::Ok { new_local_u } => {
                        local_u = new_local_u;
                        let payload = serde_json::to_value(&d)?;
                        writer.write_event(
                            "DEPTH",
                            now_ns(),
                            Some(d.event_time),
                            payload,
                            true,
                            false,
                        )?;
                        became_live = true;
                    }
                    _ => pending.push(d),
                }
            } else if d.first_update_id > last_id + 1 {
                // Gap vs snapshot — need a fresher snapshot later.
                pending.push(d);
            } else {
                pending.push(d);
            }
        } else {
            match apply_depth_update(book, local_u, &d) {
                DepthApply::Ok { new_local_u } => {
                    local_u = new_local_u;
                    let payload = serde_json::to_value(&d)?;
                    writer.write_event(
                        "DEPTH",
                        now_ns(),
                        Some(d.event_time),
                        payload,
                        true,
                        false,
                    )?;
                }
                DepthApply::Stale => {}
                DepthApply::Gap { .. } => {
                    pending.push(d);
                    became_live = false;
                    break;
                }
            }
        }
    }

    if became_live {
        *sync = SyncState::Live { local_u };
        let tob = book.tob();
        info!(last_update_id = local_u, bid = ?tob.bid_price, ask = ?tob.ask_price, "book synced from buffer");
    } else {
        *sync = SyncState::AwaitingFirst {
            last_update_id: last_id,
            snapshot_idx,
        };
        // Keep any non-stale for debugging; live stream will sync.
        let _ = pending;
        info!(last_update_id = last_id, "snapshot applied — awaiting first depth overlap");
    }
    Ok(())
}

fn ingest_while_buffering(
    writer: &mut SessionWriter,
    sync: &mut SyncState,
    buffer_cap: usize,
    raw: &[u8],
) -> Result<()> {
    let recv_ts_ns = now_ns();
    let wrapped: CombinedStreamMsg = match serde_json::from_slice(raw) {
        Ok(w) => w,
        Err(_) => {
            writer.meta.bad_messages += 1;
            return Ok(());
        }
    };
    match wrapped.data {
        WsData::Depth(d) => {
            if let SyncState::Buffering { buffer } = sync {
                if buffer.len() >= buffer_cap {
                    anyhow::bail!("depth buffer cap {buffer_cap} exceeded");
                }
                buffer.push(d);
            }
        }
        WsData::AggTrade(t) => {
            let payload = serde_json::to_value(&t)?;
            writer.write_event(
                "TRADE",
                recv_ts_ns,
                Some(t.trade_time),
                payload,
                false,
                true,
            )?;
        }
        WsData::Unknown => writer.meta.bad_messages += 1,
    }
    Ok(())
}

async fn process_message(
    http: &reqwest::Client,
    rest_url: &str,
    writer: &mut SessionWriter,
    book: &mut OrderBook,
    sync: &mut SyncState,
    snapshot_idx: &mut u32,
    buffer_cap: usize,
    raw: &[u8],
) -> Result<()> {
    let recv_ts_ns = now_ns();
    let wrapped: CombinedStreamMsg = match serde_json::from_slice(raw) {
        Ok(w) => w,
        Err(_) => {
            writer.meta.bad_messages += 1;
            return Ok(());
        }
    };

    match wrapped.data {
        WsData::Depth(d) => {
            match sync {
                SyncState::Buffering { buffer } => {
                    if buffer.len() >= buffer_cap {
                        anyhow::bail!("depth buffer cap {buffer_cap} exceeded");
                    }
                    buffer.push(d);
                }
                SyncState::AwaitingFirst {
                    last_update_id,
                    snapshot_idx: snap_i,
                } => {
                    let last_id = *last_update_id;
                    let snap_i = *snap_i;
                    if d.final_update_id < last_id {
                        return Ok(());
                    }
                    if is_first_sync_event(&d, last_id) {
                        match apply_depth_update(book, last_id, &d) {
                            DepthApply::Ok { new_local_u } => {
                                let payload = serde_json::to_value(&d)?;
                                writer.write_event(
                                    "DEPTH",
                                    recv_ts_ns,
                                    Some(d.event_time),
                                    payload,
                                    true,
                                    false,
                                )?;
                                *sync = SyncState::Live {
                                    local_u: new_local_u,
                                };
                                let tob = book.tob();
                                info!(
                                    last_update_id = new_local_u,
                                    bid = ?tob.bid_price,
                                    ask = ?tob.ask_price,
                                    "book synced"
                                );
                            }
                            other => {
                                warn!(?other, "unexpected apply on first sync event");
                            }
                        }
                    } else if d.first_update_id > last_id + 1 {
                        warn!(
                            last_id,
                            U = d.first_update_id,
                            "gap vs snapshot — new REST snapshot"
                        );
                        writer.write_event(
                            "GAP",
                            recv_ts_ns,
                            Some(d.event_time),
                            serde_json::json!({
                                "expected_next": last_id + 1,
                                "got_U": d.first_update_id,
                            }),
                            false,
                            false,
                        )?;
                        writer.meta.gap_count += 1;
                        *snapshot_idx = snap_i + 1;
                        writer.write_event(
                            "RESYNC",
                            now_ns(),
                            None,
                            serde_json::json!({ "snapshot_idx": *snapshot_idx }),
                            false,
                            false,
                        )?;
                        writer.meta.resync_count += 1;
                        *sync = SyncState::Buffering {
                            buffer: vec![d],
                        };
                        begin_snapshot(http, rest_url, writer, book, sync, *snapshot_idx).await?;
                    }
                    // else: event still behind bridge window — keep waiting
                }
                SyncState::Live { local_u } => match apply_depth_update(book, *local_u, &d) {
                    DepthApply::Ok { new_local_u } => {
                        *local_u = new_local_u;
                        let payload = serde_json::to_value(&d)?;
                        writer.write_event(
                            "DEPTH",
                            recv_ts_ns,
                            Some(d.event_time),
                            payload,
                            true,
                            false,
                        )?;
                    }
                    DepthApply::Stale => {}
                    DepthApply::Gap {
                        expected_next,
                        got_u,
                    } => {
                        warn!(expected_next, got_U = got_u, "GAP — resync");
                        writer.write_event(
                            "GAP",
                            recv_ts_ns,
                            Some(d.event_time),
                            serde_json::json!({
                                "expected_next": expected_next,
                                "got_U": got_u,
                                "got_u": d.final_update_id,
                            }),
                            false,
                            false,
                        )?;
                        writer.meta.gap_count += 1;
                        *snapshot_idx += 1;
                        writer.write_event(
                            "RESYNC",
                            now_ns(),
                            None,
                            serde_json::json!({ "snapshot_idx": *snapshot_idx }),
                            false,
                            false,
                        )?;
                        writer.meta.resync_count += 1;
                        *sync = SyncState::Buffering {
                            buffer: vec![d],
                        };
                        begin_snapshot(http, rest_url, writer, book, sync, *snapshot_idx).await?;
                    }
                },
            }
        }
        WsData::AggTrade(t) => {
            let payload = serde_json::to_value(&t)?;
            writer.write_event(
                "TRADE",
                recv_ts_ns,
                Some(t.trade_time),
                payload,
                false,
                true,
            )?;
        }
        WsData::Unknown => {
            writer.meta.bad_messages += 1;
        }
    }
    Ok(())
}

async fn fetch_snapshot(http: &reqwest::Client, url: &str) -> Result<SnapshotRest> {
    let snap: SnapshotRest = http
        .get(url)
        .send()
        .await
        .context("REST depth")?
        .error_for_status()
        .context("REST depth status")?
        .json()
        .await
        .context("REST depth json")?;
    Ok(snap)
}

fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}
