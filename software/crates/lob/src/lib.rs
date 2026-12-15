//! Register-friendly L2 book: integer price/qty ticks, BTreeMap by price.

use std::collections::BTreeMap;

pub type PriceTick = i64;
pub type QtyTick = i64;

/// Default: 1e8 scale (Binance 8 decimal places for many spot pairs).
pub const DEFAULT_SCALE: u32 = 100_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tob {
    pub bid_price: Option<PriceTick>,
    pub bid_qty: QtyTick,
    pub ask_price: Option<PriceTick>,
    pub ask_qty: QtyTick,
}

impl Tob {
    pub fn spread_ticks(&self) -> Option<PriceTick> {
        match (self.bid_price, self.ask_price) {
            (Some(b), Some(a)) => Some(a - b),
            _ => None,
        }
    }

    pub fn is_crossed(&self) -> bool {
        matches!((self.bid_price, self.ask_price), (Some(b), Some(a)) if b > a)
    }
}

#[derive(Debug, Clone, Default)]
pub struct OrderBook {
    /// Bids: highest price first via reverse iteration.
    bids: BTreeMap<PriceTick, QtyTick>,
    /// Asks: lowest price first.
    asks: BTreeMap<PriceTick, QtyTick>,
    pub last_update_id: u64,
}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.bids.clear();
        self.asks.clear();
        self.last_update_id = 0;
    }

    pub fn apply_snapshot(
        &mut self,
        last_update_id: u64,
        bids: &[(PriceTick, QtyTick)],
        asks: &[(PriceTick, QtyTick)],
    ) {
        self.clear();
        self.last_update_id = last_update_id;
        for &(p, q) in bids {
            Self::set_level(&mut self.bids, p, q);
        }
        for &(p, q) in asks {
            Self::set_level(&mut self.asks, p, q);
        }
    }

    pub fn apply_depth_diff(
        &mut self,
        final_update_id: u64,
        bids: &[(PriceTick, QtyTick)],
        asks: &[(PriceTick, QtyTick)],
    ) {
        for &(p, q) in bids {
            Self::set_level(&mut self.bids, p, q);
        }
        for &(p, q) in asks {
            Self::set_level(&mut self.asks, p, q);
        }
        self.last_update_id = final_update_id;
    }

    fn set_level(side: &mut BTreeMap<PriceTick, QtyTick>, price: PriceTick, qty: QtyTick) {
        if qty <= 0 {
            side.remove(&price);
        } else {
            side.insert(price, qty);
        }
    }

    pub fn tob(&self) -> Tob {
        let (bid_price, bid_qty) = self
            .bids
            .iter()
            .next_back()
            .map(|(&p, &q)| (Some(p), q))
            .unwrap_or((None, 0));
        let (ask_price, ask_qty) = self
            .asks
            .iter()
            .next()
            .map(|(&p, &q)| (Some(p), q))
            .unwrap_or((None, 0));
        Tob {
            bid_price,
            bid_qty,
            ask_price,
            ask_qty,
        }
    }

    pub fn bid_levels(&self) -> usize {
        self.bids.len()
    }

    pub fn ask_levels(&self) -> usize {
        self.asks.len()
    }
}

/// Parse Binance decimal string into integer ticks at `scale` (e.g. 1e8).
pub fn parse_decimal_to_ticks(s: &str, scale: u32) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let neg = s.as_bytes()[0] == b'-';
    let s = if neg { &s[1..] } else { s };

    let (int_part, frac_part) = match s.split_once('.') {
        Some((a, b)) => (a, b),
        None => (s, ""),
    };

    let mut ticks: i64 = int_part.parse().ok()?;
    ticks = ticks.checked_mul(scale as i64)?;

    let scale_digits = {
        let mut n = 0u32;
        let mut x = scale;
        while x >= 10 {
            x /= 10;
            n += 1;
        }
        n
    };

    let mut frac: i64 = 0;
    let mut place = scale as i64 / 10;
    for (i, c) in frac_part.chars().enumerate() {
        if i as u32 >= scale_digits {
            break;
        }
        let d = c.to_digit(10)? as i64;
        frac = frac.checked_add(d.checked_mul(place)?)?;
        place /= 10;
    }
    ticks = ticks.checked_add(frac)?;
    Some(if neg { -ticks } else { ticks })
}
