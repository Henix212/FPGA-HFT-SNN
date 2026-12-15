use lob::OrderBook;

#[test]
fn snapshot_sets_tob_and_spread() {
    let mut book = OrderBook::new();
    book.apply_snapshot(10, &[(100, 5), (99, 3)], &[(101, 4), (102, 2)]);
    let tob = book.tob();
    assert_eq!(tob.bid_price, Some(100));
    assert_eq!(tob.ask_price, Some(101));
    assert_eq!(tob.spread_ticks(), Some(1));
    assert!(!tob.is_crossed());
}

#[test]
fn zero_qty_deletes_level() {
    let mut book = OrderBook::new();
    book.apply_snapshot(10, &[(100, 5), (99, 3)], &[(101, 4)]);
    book.apply_depth_diff(11, &[(100, 0)], &[]);
    assert_eq!(book.tob().bid_price, Some(99));
    assert_eq!(book.bid_levels(), 1);
}

#[test]
fn empty_book_tob() {
    let book = OrderBook::new();
    let tob = book.tob();
    assert!(tob.bid_price.is_none());
    assert!(tob.ask_price.is_none());
    assert!(tob.spread_ticks().is_none());
}

#[test]
fn one_sided_not_crossed() {
    let mut book = OrderBook::new();
    book.apply_snapshot(1, &[(100, 1)], &[]);
    assert!(!book.tob().is_crossed());
}
