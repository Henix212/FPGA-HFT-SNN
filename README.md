# FPGA-HFT-SNN

Autonomous FPGA **market-making** engine (SNN) — lab target: Digilent **Basys 3** over UART.

**Goal:** HFT market making on a single venue (Binance spot BTCUSDT lab data): capture **spread** PnL via post / cancel / inventory control — not directional mid prediction.

| Doc | Content |
|---|---|
| [plan.md](./plan.md) | Full architecture and phases |
| [docs/STRUCTURE.md](./docs/STRUCTURE.md) | Repository map + MM implement order |
| [docs/CAPTURE_LOB_TRADES.md](./docs/CAPTURE_LOB_TRADES.md) | Binance L2 + trades capture |
| [docs/SNN_SPIKE_ENCODING.md](./docs/SNN_SPIKE_ENCODING.md) | Spike encoding notes |
| [docs/SNN_LABELS_AND_TRAINING.md](./docs/SNN_LABELS_AND_TRAINING.md) | Labels + Stage A training |
| [docs/BARTER_EVAL.md](./docs/BARTER_EVAL.md) | barter-rs policy PnL evaluation |
| [config/snn.yaml](./config/snn.yaml) | MM actions (7) + reward terms |
| [config/protocol.yaml](./config/protocol.yaml) | 24-byte lab wire protocol |

**Stack:** Rust for capture / LOB / (later) lab UART sim · **[barter-rs](https://github.com/barter-rs/barter-rs)** for event-driven policy backtest · Python (`uv`) for SNN research · SystemVerilog on Basys 3.

---

## Setup

```bash
uv sync
source .venv/bin/activate   # Windows: .\.venv\Scripts\Activate.ps1

rustup default stable
cargo build --manifest-path software/Cargo.toml
```

---

## Data path (Rust)

1. Capture a joint depth + aggTrade session (`software/data/binance_capture`).
2. Validate (`binance_validate`), then process to `ticks.jsonl` (`binance_process`).
3. Details and acceptance criteria: `docs/CAPTURE_LOB_TRADES.md`.

Raw and processed payloads are gitignored; only folder placeholders are tracked.

---

## SNN / MM path (Python)

```bash
# Encode ticks → 16-ch spikes (MM map)
uv run python -c "from software.features.mm_encoding import encode_ticks_jsonl; encode_ticks_jsonl('data/processed/binance/session_large_ticks.jsonl')"

# Next (stubs): MM oracle labels → Stage-A train → Q4.12 .mem
# software/training/mm_oracle.py
# software/training/train_stage_a.py
# software/model_export/quantize.py
```

Config: `config/snn.yaml` — model `16→32→16→7` (MM V1).

1. Implement MM oracle (`build_mm_oracle_labels`, `simulate_maker_fill`, `score_mm_action`).
2. Train Stage A + export weights → `models/exported/*.mem`.
3. Fill RTL under `hardware/rtl/` (order in `plan.md` §10).
4. Rust exchange sim in `software/exchange_simulator/` (UART ↔ board) with maker queue / fills.

---

## Layout

```
software/   Rust workspace + Python MM/SNN research
hardware/   SystemVerilog, constraints, synth
config/     board / SNN (MM actions) / risk / protocol
models/     checkpoints · quantized · exported .mem
data/       raw / processed / golden (payloads local)
results/    backtests + hardware reports
docs/       capture + SNN + structure
```

---

## FPGA (Basys 3)

RTL under `hardware/rtl/` follows `plan.md` §10. Weight export target: `models/exported/*.mem`. PC↔board framing: `config/protocol.yaml` (24-byte lab protocol).
