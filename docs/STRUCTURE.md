# Repository map (from plan.md §11)

Target board: Digilent Basys 3 (`xc7a35tcpg236-1`) — UART bring-up (no Ethernet PHY).

## Expected modules (empty — you implement)

### hardware/rtl/
- `pkg_trading.sv`
- `top.sv`
- `uart_rx.sv` / `uart_tx.sv`
- `market_data_rx.sv`
- `packet_parser.sv`
- `lob_tracker.sv`
- `feature_extractor.sv`
- `spike_encoder.sv`
- `snn_core.sv`
- `lif_neuron.sv`
- `synapse_array.sv`
- `inventory_tracker.sv`
- `risk_controller.sv`
- `order_manager.sv`
- `order_tx.sv`
- `kill_switch.sv`

### hardware/
- `testbench/` — SV + Verilator benches
- `constraints/` — Basys3 `.xdc`
- `simulation/` — Makefiles / Tcl
- `synthesis/` — Vivado non-project Tcl
- `ip/` — Clocking Wizard, FIFOs, …

### software/
- `data/` — downloaders / parsers
- `market_replay/`
- `exchange_simulator/` — Rust (UART/UDP ↔ board)
- `matching_engine/` — Rust
- `lob/`
- `features/`
- `snn/`
- `training/`
- `backtesting/`
- `model_export/` — Q4.12 → `.mem`
- `communication/` — 24 B protocol helpers
- `visualization/`

### config/
- `board_basys3.yaml`
- `snn.yaml`
- `risk.yaml`
- `protocol.yaml`

### Capture data (prérequis)
See `docs/CAPTURE_LOB_TRADES.md` — session jointe Binance depth + trades **avant** LOB replay / SNN.

### Cursor skills (dev)
Under `.cursor/skills/`:
- `fpga-hft-workflow` — ordre de build, capture-first
- `rust-hft-perf` — hot path rapide
- `rust-hft-robust` — invariants + tests
- `lab-protocol-24b` — paquets 24 B
- `git-no-coauthor` — commits sans Co-authored-by

### Roadmap phases
See `plan.md` §10 (Phase 1 → 10).
