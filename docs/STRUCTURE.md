# Repository layout

Lab target: Digilent **Basys 3** (`xc7a35tcpg236-1`), UART first (no Ethernet PHY on this board).

**Strategy V1:** single-venue **market making HFT** — PnL from **spread** (maker quotes).  
SNN actions: `HOLD`, `QUOTE_BID`, `QUOTE_ASK`, `QUOTE_BOTH`, `CANCEL_BID`, `CANCEL_ASK`, `CANCEL_ALL`  
(later: `SKEW_LONG` / `SKEW_SHORT`). See `config/snn.yaml` + `config/protocol.yaml`.

Authoritative design notes: `plan.md`. Capture prerequisite: `docs/CAPTURE_LOB_TRADES.md`.

## Status

| Area | Status |
| :--- | :--- |
| `software/features/mm_encoding.py` | **done** (16-ch MM spikes) |
| Other MM Python stubs | `raise NotImplementedError("TODO: …")` |
| `hardware/rtl/**` | stubs — empty modules + ports |
| Rust capture / LOB / process | present (`software/Cargo.toml` workspace) |
| Rust exchange/matcher | deferred |

## Implement order (MM software first)

1. `training/mm_oracle.py` — `simulate_maker_fill`, `score_mm_action`, `build_mm_oracle_labels`
2. `data/io.py` — `build_spikes_and_labels`
3. `lob/tracker.py` — state for oracle / backtest
4. `snn/model.py` + `snn/wta.py` — `MMSnn`, `wta_select_action`
5. `training/dataset.py` + `train_stage_a.py`
6. `model_export/quantize.py` — Q4.12 `.mem`
7. `risk/` + `communication/` + `backtesting/`
8. RTL: `spike_encoder.sv` → `snn_core.sv` → `risk_controller.sv` → `order_manager.sv`

---

## software/

### Rust (`software/Cargo.toml` workspace)

| Path | Role |
|---|---|
| `crates/lob/` | L2 book (snapshot + depth) |
| `crates/barter_eval/` | barter-rs policy PnL adapters (scaffold) |
| `data/binance_capture/` | Live Binance depth + aggTrade recorder |
| `data/binance_validate/` | Session integrity checks |
| `data/binance_process/` | Raw session → `ticks.jsonl` |

Later: `matching_engine`, `exchange_simulator`. See `docs/BARTER_EVAL.md`.

### Python MM / SNN

| Path | Role |
|---|---|
| `features/mm_encoding.py` | ticks → 16-ch spikes (**done**) |
| `training/` | MM oracle + Stage-A train stubs |
| `snn/` | LIF model + WTA stubs (+ legacy `snn_*` packages from prior path) |
| `model_export/` | Q4.12 → `.mem` |
| `backtesting/`, `risk/`, `communication/` | MM eval / gates / 24 B protocol |
| `lob/`, `market_replay/`, `data/`, `visualization/` | helpers |

Deps: root `pyproject.toml` + `uv sync`.

---

## hardware/rtl/

- `pkg_trading.sv`, `top.sv`, `uart_rx.sv`, `uart_tx.sv`
- `market_data_rx.sv`, `packet_parser.sv`, `lob_tracker.sv`
- `feature_extractor.sv`, `spike_encoder.sv`
- `snn_core.sv`, `lif_neuron.sv`, `synapse_array.sv`
- `inventory_tracker.sv`, `risk_controller.sv`
- `order_manager.sv`, `order_tx.sv`, `kill_switch.sv`

Also: `constraints/`, `testbench/`, `simulation/`, `synthesis/`, `ip/`.

---

## config/

| File | Role |
|---|---|
| `snn.yaml` | MM 7 actions, LIF, encoding, training reward |
| `protocol.yaml` | 24-byte lab MD/OR framing |
| `board_basys3.yaml` | Board pin / clock notes |
| `risk.yaml` | Inventory / open-order / rate limits |

---

## models / data / docs

- `models/checkpoints/`, `quantized/`, `exported/` (`.mem`)
- `data/raw/`, `processed/`, `test/` (payloads gitignored)
- Docs: `CAPTURE_LOB_TRADES.md`, `SNN_SPIKE_ENCODING.md`, `SNN_LABELS_AND_TRAINING.md`, `BARTER_EVAL.md`, this file

## results / logs / scripts

- `results/` — backtests, PnR (large outputs gitignored)
- `logs/` — runtime capture logs (gitignored)
- `scripts/` — automation helpers
