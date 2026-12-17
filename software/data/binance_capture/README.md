# binance_capture

Live joint recorder: `depth@100ms` + `aggTrade` → `data/raw/binance/<symbol>/sessions/...`

See `docs/CAPTURE_LOB_TRADES.md`.

## Build

```bash
cd software
cargo build --release -p binance_capture -p binance_validate
```

## Smoke (25 s)

From repo root:

```bash
./software/target/release/binance_capture --root . --duration-secs 25
./software/target/release/binance_validate data/raw/binance/btcusdt/sessions/session_YYYYMMDD_HHMMSS
```

Ctrl+C for long runs (`status=clean` after flush).
