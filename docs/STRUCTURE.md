# Repository layout

Lab target: Digilent **Basys 3** (`xc7a35tcpg236-1`), UART first (no Ethernet PHY on this board).

Authoritative design notes: `plan.md`. Capture prerequisite: `docs/CAPTURE_LOB_TRADES.md`.

---

## software/

### Rust (`software/Cargo.toml` workspace)

| Path | Role |
|---|---|
| `crates/lob/` | L2 book (snapshot + depth) |
| `crates/barter_eval/` | barter-rs policy PnL adapters (scaffold; phase 2b) |
| `data/binance_capture/` | Live Binance depth + aggTrade recorder |
| `data/binance_validate/` | Session integrity checks |
| `data/binance_process/` | Raw session → `data/processed/.../ticks.jsonl` |

Tests live under each crate’s `tests/` (not inline `#[cfg(test)]` in hot modules).  
Later: `matching_engine`, `exchange_simulator`, protocol crate, MD mapper.  
See `docs/BARTER_EVAL.md` and `plan.md` §6.0 — barter does **not** replace the UART lab simulator.

### Python SNN (`software/snn/`, `PYTHONPATH=software/snn`)

| Package | Role |
|---|---|
| `snn_encode/` | `ticks.jsonl` → `spikes.npz` |
| `snn_labels/` | Oracle labels → `labels.npz` |
| `snn_data/` | Windows + temporal split + DataLoaders |
| `snn_model/` | snnTorch `HardwareAlignedTradingSNN` |
| `snn_train/` | Stage A training → `models/checkpoints/` |
| `tests/` | Unit tests for encode / labels / dataset / model |

Deps: root `pyproject.toml` + `uv sync`.

---

## hardware/

RTL stubs and Vivado flow under `hardware/` (`rtl/`, `constraints/`, `testbench/`, `simulation/`, `synthesis/`, `ip/`).  
Spike encoder / SNN core on FPGA should stay bit-aligned with `docs/SNN_SPIKE_ENCODING.md` and `config/snn.yaml`.

---

## config/

| File | Role |
|---|---|
| `snn.yaml` | Topology, LIF, encoding channels, labels, training |
| `protocol.yaml` | 24-byte lab MD/OR framing |
| `board_basys3.yaml` | Board pin / clock notes |
| `risk.yaml` | Risk limits |

---

## models/

| Path | Role |
|---|---|
| `checkpoints/` | PyTorch `.pt` (gitignored) |
| `quantized/` | Fixed-point artifacts |
| `exported/` | `.mem` weight files for synthesis |

---

## data/

| Path | Role |
|---|---|
| `raw/` | Capture sessions (gitignored payloads) |
| `processed/` | `ticks.jsonl`, `spikes.npz`, `labels.npz` (gitignored payloads) |
| `test/` | Golden vectors for RTL |

---

## docs/

| Doc | Topic |
|---|---|
| `CAPTURE_LOB_TRADES.md` | Joint Binance L2 + trades capture |
| `SNN_SPIKE_ENCODING.md` | 16 spike channels V1 |
| `SNN_LABELS_AND_TRAINING.md` | Labels, dataset, Stage A train |
| `BARTER_EVAL.md` | barter-rs policy backtest / paper eval |
| `STRUCTURE.md` | This map |

---

## results / logs / scripts

- `results/` — backtests, PnR, benchmarks (large outputs gitignored)
- `logs/` — runtime capture logs (gitignored)
- `scripts/` — automation helpers
