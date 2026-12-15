# FPGA-HFT-SNN

Autonomous FPGA trading engine driven by a **spiking neural network** (SNN). Lab target: Digilent **Basys 3** over UART.

| Doc | Content |
|---|---|
| [plan.md](./plan.md) | Full architecture and phases |
| [docs/STRUCTURE.md](./docs/STRUCTURE.md) | Repository map |
| [docs/CAPTURE_LOB_TRADES.md](./docs/CAPTURE_LOB_TRADES.md) | Binance L2 + trades capture |
| [docs/SNN_SPIKE_ENCODING.md](./docs/SNN_SPIKE_ENCODING.md) | 16-channel spike encoding |
| [docs/SNN_LABELS_AND_TRAINING.md](./docs/SNN_LABELS_AND_TRAINING.md) | Labels + Stage A training |
| [docs/BARTER_EVAL.md](./docs/BARTER_EVAL.md) | barter-rs policy PnL evaluation |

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

## SNN path (Python)

```bash
# Encode ticks → spikes
PYTHONPATH=software/snn uv run python -m snn_encode.encode \
  --ticks data/processed/binance/btcusdt/<session>/ticks.jsonl \
  --config config/snn.yaml \
  --out data/processed/binance/btcusdt/<session>/spikes.npz

# Oracle labels
PYTHONPATH=software/snn uv run python -m snn_labels.labels \
  --ticks data/processed/binance/btcusdt/<session>/ticks.jsonl \
  --config config/snn.yaml \
  --out data/processed/binance/btcusdt/<session>/labels.npz

# Train Stage A (checkpoints → models/checkpoints/)
PYTHONPATH=software/snn uv run python -m snn_train.train_stage_a \
  --spikes data/processed/binance/btcusdt/<session>/spikes.npz \
  --labels data/processed/binance/btcusdt/<session>/labels.npz \
  --config config/snn.yaml

PYTHONPATH=software/snn uv run pytest software/snn/tests -q
```

Config: `config/snn.yaml`. Model: 16→32→16→5 LIF, CE on output membrane.

---

## Layout

```
software/   Rust workspace + Python SNN packages
hardware/   SystemVerilog, constraints, synth
config/     board / SNN / risk / protocol
models/     checkpoints · quantized · exported .mem
data/       raw / processed / golden (payloads local)
results/    backtests + hardware reports
docs/       capture + SNN + structure
```

---

## FPGA (Basys 3)

RTL under `hardware/rtl/` follows `plan.md` §10. Weight export target: `models/exported/*.mem`. PC↔board framing: `config/protocol.yaml` (24-byte lab protocol).
