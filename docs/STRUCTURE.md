# Repository map (from plan.md §11)

Target board: Digilent Basys 3 (`xc7a35tcpg236-1`) — UART bring-up (no Ethernet PHY).

**Strategy V1:** single-venue **market making HFT** — PnL from **spread** (maker quotes).  
SNN actions: `HOLD`, `QUOTE_BID`, `QUOTE_ASK`, `QUOTE_BOTH`, `CANCEL_BID`, `CANCEL_ASK`, `CANCEL_ALL`  
(later: `SKEW_LONG` / `SKEW_SHORT`). See `config/snn.yaml` + `config/protocol.yaml`.

## Status

| Area | Status |
| :--- | :--- |
| `software/features/mm_encoding.py` | **done** (16-ch spikes) |
| Other `software/**` | **stubs** — `raise NotImplementedError("TODO: …")` |
| `hardware/rtl/**` | **stubs** — empty modules + ports |
| Rust exchange/matcher | deferred (README only) |

## Implement order (software first)

1. `training/mm_oracle.py` — `simulate_maker_fill`, `score_mm_action`, `build_mm_oracle_labels`, `compute_mm_class_weights`
2. `data/io.py` — `build_spikes_and_labels` (encode + oracle → npz)
3. `lob/tracker.py` — state used by oracle / backtest
4. `snn/model.py` + `snn/wta.py` — `MMSnn`, `wta_select_action`
5. `training/dataset.py` + `train_stage_a.py`
6. `model_export/quantize.py` — Q4.12 `.mem`
7. `risk/mm_risk.py` + `communication/*` + `backtesting/*`
8. RTL mirror: `spike_encoder.sv` → `snn_core.sv` → `risk_controller.sv` → `order_manager.sv`

## hardware/rtl/

- `pkg_trading.sv` — action enum stub
- `top.sv`, `uart_rx.sv`, `uart_tx.sv`
- `market_data_rx.sv`, `packet_parser.sv`, `lob_tracker.sv`
- `feature_extractor.sv`, `spike_encoder.sv`
- `snn_core.sv`, `lif_neuron.sv`, `synapse_array.sv`
- `inventory_tracker.sv`, `risk_controller.sv`
- `order_manager.sv`, `order_tx.sv`, `kill_switch.sv`

## software/

- `features/mm_encoding.py` — encode ticks → spikes **(done)**
- `training/` — oracle + Stage-A train
- `snn/` — LIF model + WTA
- `model_export/` — quantize → `.mem`
- `backtesting/` — maker metrics / replay
- `communication/` — 24 B protocol + action map
- `risk/` — inventory / rate gate
- `lob/`, `market_replay/`, `data/`, `visualization/`
- `exchange_simulator/`, `matching_engine/` — Rust later

## config/

- `board_basys3.yaml`, `snn.yaml`, `risk.yaml`, `protocol.yaml`

## Capture data

See `docs/CAPTURE_LOB_TRADES.md`.
