# Exchange simulator (Rust) — deferred

UART/UDP ↔ Basys3; maker queue + fills.

## TODO modules
- `src/main.rs` — session loop
- `src/uart.rs` — serial framing 24 B
- `src/matching.rs` — maker fill vs replayed trades
- `src/protocol.rs` — MD/OR encode/decode (mirror `software/communication/`)

Implement after Stage-A + Python backtest work.
