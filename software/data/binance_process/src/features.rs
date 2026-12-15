use lob::Tob;

/// Top-of-book snapshot in integer ticks (price & qty).
#[derive(Debug, Clone, Copy, Default)]
pub struct TobState {
    pub bid_px: Option<i64>,
    pub bid_qty: i64,
    pub ask_px: Option<i64>,
    pub ask_qty: i64,
}

impl From<Tob> for TobState {
    fn from(t: Tob) -> Self {
        Self {
            bid_px: t.bid_price,
            bid_qty: t.bid_qty,
            ask_px: t.ask_price,
            ask_qty: t.ask_qty,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FeatureRow {
    pub spread: Option<i64>,
    pub mid: Option<i64>,
    pub delta_mid: Option<i64>,
    /// Order book imbalance in [-1, 1]; None if no volume.
    pub obi: Option<f64>,
    /// Cont et al. OFI in qty-tick units.
    pub ofi: Option<i64>,
}

pub fn compute_features(prev: &TobState, cur: &TobState) -> FeatureRow {
    let spread = match (cur.bid_px, cur.ask_px) {
        (Some(b), Some(a)) => Some(a - b),
        _ => None,
    };
    let mid = match (cur.bid_px, cur.ask_px) {
        (Some(b), Some(a)) => Some((a + b) / 2),
        _ => None,
    };
    let prev_mid = match (prev.bid_px, prev.ask_px) {
        (Some(b), Some(a)) => Some((a + b) / 2),
        _ => None,
    };
    let delta_mid = match (mid, prev_mid) {
        (Some(m), Some(pm)) => Some(m - pm),
        (Some(_), None) => Some(0),
        _ => None,
    };

    let obi = {
        let sum = cur.bid_qty + cur.ask_qty;
        if sum <= 0 {
            None
        } else {
            Some((cur.bid_qty - cur.ask_qty) as f64 / sum as f64)
        }
    };

    let ofi = if prev.bid_px.is_none() && prev.ask_px.is_none() {
        None
    } else {
        Some(ofi_cont(prev, cur))
    };

    FeatureRow {
        spread,
        mid,
        delta_mid,
        obi,
        ofi,
    }
}

/// Cont, Kukanov, Stoikov (2014) order-flow imbalance at best quotes.
fn ofi_cont(prev: &TobState, cur: &TobState) -> i64 {
    let delta_w = match (prev.bid_px, cur.bid_px) {
        (Some(pb), Some(cb)) if cb > pb => cur.bid_qty,
        (Some(pb), Some(cb)) if cb == pb => cur.bid_qty - prev.bid_qty,
        (Some(_), Some(_)) => -prev.bid_qty,
        (None, Some(_)) => cur.bid_qty,
        (Some(_), None) => -prev.bid_qty,
        _ => 0,
    };

    let delta_v = match (prev.ask_px, cur.ask_px) {
        (Some(pa), Some(ca)) if ca > pa => -prev.ask_qty,
        (Some(pa), Some(ca)) if ca == pa => cur.ask_qty - prev.ask_qty,
        (Some(_), Some(_)) => cur.ask_qty,
        (None, Some(_)) => cur.ask_qty,
        (Some(_), None) => -prev.ask_qty,
        _ => 0,
    };

    delta_w - delta_v
}
