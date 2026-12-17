use binance_process::{compute_features, TobState};

#[test]
fn obi_balanced_is_zero() {
    let prev = TobState::default();
    let cur = TobState {
        bid_px: Some(100),
        bid_qty: 5,
        ask_px: Some(101),
        ask_qty: 5,
    };
    let f = compute_features(&prev, &cur);
    assert_eq!(f.spread, Some(1));
    assert_eq!(f.mid, Some(100)); // (100+101)/2 integer
    assert!((f.obi.unwrap() - 0.0).abs() < 1e-12);
    assert!(f.ofi.is_none()); // no previous tob
}

#[test]
fn ofi_bid_qty_increase_same_price() {
    let prev = TobState {
        bid_px: Some(100),
        bid_qty: 5,
        ask_px: Some(101),
        ask_qty: 5,
    };
    let cur = TobState {
        bid_px: Some(100),
        bid_qty: 8,
        ask_px: Some(101),
        ask_qty: 5,
    };
    let f = compute_features(&prev, &cur);
    // delta_w = 8-5 = 3, delta_v = 0 → ofi = 3
    assert_eq!(f.ofi, Some(3));
}

#[test]
fn ofi_ask_improve_removes_prev_ask_qty() {
    let prev = TobState {
        bid_px: Some(100),
        bid_qty: 5,
        ask_px: Some(102),
        ask_qty: 4,
    };
    let cur = TobState {
        bid_px: Some(100),
        bid_qty: 5,
        ask_px: Some(101),
        ask_qty: 2,
    };
    let f = compute_features(&prev, &cur);
    // ask improved (lower): delta_v = cur.ask_qty = 2, delta_w = 0 → ofi = -2
    assert_eq!(f.ofi, Some(-2));
}
