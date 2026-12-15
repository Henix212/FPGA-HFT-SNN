use binance_capture::book_sync::{apply_depth_update, is_first_sync_event, DepthApply};
use binance_capture::types::DepthUpdate;
use lob::OrderBook;

fn depth(u0: u64, u1: u64) -> DepthUpdate {
    DepthUpdate {
        event_time: 0,
        symbol: "BTCUSDT".into(),
        first_update_id: u0,
        final_update_id: u1,
        bids: vec![["100.0".into(), "1.0".into()]],
        asks: vec![["101.0".into(), "1.0".into()]],
    }
}

#[test]
fn first_sync_event_window() {
    assert!(is_first_sync_event(&depth(100, 105), 100));
    assert!(is_first_sync_event(&depth(101, 105), 100));
    assert!(!is_first_sync_event(&depth(102, 105), 100));
    assert!(!is_first_sync_event(&depth(90, 99), 100));
}

#[test]
fn gap_detected_when_u_jumps() {
    let mut book = OrderBook::new();
    book.apply_snapshot(10, &[], &[]);
    match apply_depth_update(&mut book, 10, &depth(20, 25)) {
        DepthApply::Gap {
            expected_next,
            got_u,
        } => {
            assert_eq!(expected_next, 11);
            assert_eq!(got_u, 20);
        }
        other => panic!("expected gap, got {other:?}"),
    }
}

#[test]
fn contiguous_update_applies() {
    let mut book = OrderBook::new();
    book.apply_snapshot(10, &[(100, 1)], &[(200, 1)]);
    match apply_depth_update(&mut book, 10, &depth(11, 15)) {
        DepthApply::Ok { new_local_u } => assert_eq!(new_local_u, 15),
        other => panic!("expected ok, got {other:?}"),
    }
}
