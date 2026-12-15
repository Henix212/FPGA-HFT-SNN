# FPGA-HFT-SNN

Autonomous FPGA trading engine (SNN) — lab target: **Basys 3** + UART.

Spec: [plan.md](./plan.md) · layout: [docs/STRUCTURE.md](./docs/STRUCTURE.md) · capture: [docs/CAPTURE_LOB_TRADES.md](./docs/CAPTURE_LOB_TRADES.md)

Agent skills (perf + robustesse): `.cursor/skills/`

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

1. Implement RTL under `hardware/rtl/` (order in `plan.md` §10).
2. Add Basys3 pins in `hardware/constraints/`.
3. Train / export weights → `models/exported/*.mem`.
4. Rust exchange sim in `software/exchange_simulator/` (UART ↔ board).

## Layout

```
software/   PC research (Python), training, Rust sim / matching / link
hardware/   SystemVerilog, constraints, synth
config/     board / SNN / risk / protocol
models/     checkpoints + .mem
data/       raw / processed / golden vectors
results/    backtests + PnR reports
scripts/    automation
```
