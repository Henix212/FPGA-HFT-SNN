# FPGA-HFT-SNN

Autonomous FPGA **market-making** engine (SNN) — lab target: **Basys 3** + UART.

**Goal:** HFT market making on a single venue (Binance spot BTCUSDT lab data): capture **spread** PnL via post / cancel / inventory control — not directional mid prediction.

Spec: [plan.md](./plan.md) · layout: [docs/STRUCTURE.md](./docs/STRUCTURE.md) · actions: [config/snn.yaml](./config/snn.yaml) · wire: [config/protocol.yaml](./config/protocol.yaml)

**PC stack:** Python (`uv`) for research / SNN training · **Rust** for exchange simulator, matching engine, and UART/UDP link to the board.

## Setup (PC)

```bash
uv sync
source .venv/bin/activate   # Windows: .\.venv\Scripts\Activate.ps1
```

Rust toolchain (Phase 1 sim / link):

```bash
rustup default stable
# crates live under software/exchange_simulator/ and software/matching_engine/
cargo build --manifest-path software/exchange_simulator/Cargo.toml
```

## Monday (Basys3 + Vivado)

1. Implement RTL under `hardware/rtl/` (order in `plan.md` §10) — MM actions QUOTE_*/CANCEL_*/HOLD.
2. Add Basys3 pins in `hardware/constraints/`.
3. Rebuild **MM oracle labels** + train / export weights → `models/exported/*.mem`.
4. Rust exchange sim in `software/exchange_simulator/` (UART ↔ board) with maker queue / fills.
5. # TODO: build_mm_oracle_labels(...)  # see config/snn.yaml training.reward
6. # TODO: simulate_maker_fill(...)

## Layout

```
software/   PC research (Python), MM training, Rust sim / matching / link
hardware/   SystemVerilog, constraints, synth
config/     board / SNN (MM actions) / risk / protocol
models/     checkpoints + .mem
data/       raw / processed / golden vectors
results/    backtests + PnR reports
scripts/    automation
```
