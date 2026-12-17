use lob::{parse_decimal_to_ticks, DEFAULT_SCALE};

#[test]
fn parses_spot_price_with_fraction() {
    assert_eq!(
        parse_decimal_to_ticks("97000.12", DEFAULT_SCALE),
        Some(9_700_012_000_000)
    );
}

#[test]
fn parses_min_tick() {
    assert_eq!(
        parse_decimal_to_ticks("0.00000001", DEFAULT_SCALE),
        Some(1)
    );
}

#[test]
fn parses_integer_price() {
    assert_eq!(
        parse_decimal_to_ticks("1", DEFAULT_SCALE),
        Some(100_000_000)
    );
}

#[test]
fn rejects_empty() {
    assert_eq!(parse_decimal_to_ticks("", DEFAULT_SCALE), None);
    assert_eq!(parse_decimal_to_ticks("   ", DEFAULT_SCALE), None);
}
