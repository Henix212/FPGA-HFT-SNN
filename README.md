# FPGA-HFT-SNN

Autonomous FPGA trading engine (SNN) — lab target: **Basys 3** + UART.

Spec: [plan.md](./plan.md) · layout: [docs/STRUCTURE.md](./docs/STRUCTURE.md)

## Setup (PC)

```bash
uv sync
source .venv/bin/activate
```

## Monday (Basys3 + Vivado)

1. Implement RTL under `hardware/rtl/` (order in `plan.md` §10).
2. Add Basys3 pins in `hardware/constraints/`.
3. Train / export weights → `models/exported/*.mem`.
4. C++ exchange sim in `software/exchange_simulator/` (UART ↔ board).

## Layout

```
software/   PC research, training, sim
hardware/   SystemVerilog, constraints, synth
config/     board / SNN / risk / protocol
models/     checkpoints + .mem
data/       raw / processed / golden vectors
results/    backtests + PnR reports
scripts/    automation
```
