use anyhow::{Context, Result};
use lob::{parse_decimal_to_ticks, OrderBook, DEFAULT_SCALE};

use crate::types::DepthUpdate;

pub enum SyncState {
    /// Collecting depth before / between snapshots.
    Buffering { buffer: Vec<DepthUpdate> },
    /// Snapshot applied; waiting for first overlapping depth event.
    AwaitingFirst {
        last_update_id: u64,
        snapshot_idx: u32,
    },
    /// Contiguous live updates.
    Live { local_u: u64 },
}

#[derive(Debug)]
pub enum DepthApply {
    Ok { new_local_u: u64 },
    Stale,
    Gap { expected_next: u64, got_u: u64 },
}

pub fn apply_depth_update(book: &mut OrderBook, local_u: u64, d: &DepthUpdate) -> DepthApply {
    if d.final_update_id <= local_u {
        return DepthApply::Stale;
    }
    if d.first_update_id > local_u + 1 {
        return DepthApply::Gap {
            expected_next: local_u + 1,
            got_u: d.first_update_id,
        };
    }

    match levels_to_ticks_pair(&d.bids, &d.asks) {
        Ok((bids, asks)) => {
            book.apply_depth_diff(d.final_update_id, &bids, &asks);
            DepthApply::Ok {
                new_local_u: d.final_update_id,
            }
        }
        Err(_) => DepthApply::Stale,
    }
}

/// First event after snapshot: `U <= lastUpdateId+1 && u >= lastUpdateId+1`.
pub fn is_first_sync_event(d: &DepthUpdate, last_update_id: u64) -> bool {
    d.first_update_id <= last_update_id + 1 && d.final_update_id >= last_update_id + 1
}

pub fn levels_to_ticks_pair(
    bids: &[[String; 2]],
    asks: &[[String; 2]],
) -> Result<(Vec<(i64, i64)>, Vec<(i64, i64)>)> {
    Ok((levels_to_ticks(bids)?, levels_to_ticks(asks)?))
}

fn levels_to_ticks(levels: &[[String; 2]]) -> Result<Vec<(i64, i64)>> {
    let mut out = Vec::with_capacity(levels.len());
    for pair in levels {
        let p = parse_decimal_to_ticks(&pair[0], DEFAULT_SCALE)
            .with_context(|| format!("price {}", pair[0]))?;
        let q = parse_decimal_to_ticks(&pair[1], DEFAULT_SCALE)
            .with_context(|| format!("qty {}", pair[1]))?;
        out.push((p, q));
    }
    Ok(out)
}
