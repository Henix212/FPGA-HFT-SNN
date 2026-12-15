# Labels and Stage A training

Supervised path from processed ticks to a checkpointed LIF policy. Encoding details: `docs/SNN_SPIKE_ENCODING.md`. Hyperparameters: `config/snn.yaml`.

Architecture: **16 → 32 → 16 → 5** LIF (`HOLD=0`, `BUY=1`, `SELL=2`, `CANCEL=3`, `MODIFY=4`).

---

## Pipeline overview

```text
ticks.jsonl
    → snn_encode     → spikes.npz     [N, 16]
    → snn_labels     → labels.npz     labels + valid mask
    → snn_data       → windows [T, 16] + label at window end
    → snn_train      → models/checkpoints/stage_a.pt
```

Python package root: `software/snn/` (run with `PYTHONPATH=software/snn`).

| Package | Role |
|---|---|
| `snn_encode` | Tick → 16 spike channels |
| `snn_labels` | Look-ahead oracle actions |
| `snn_data` | Sliding windows + temporal split + DataLoaders |
| `snn_model` | `HardwareAlignedTradingSNN` (snnTorch) |
| `snn_train` | Stage A cross-entropy training |

---

## Oracle labels (V1)

Without a matching engine, labels come from a simple mid look-ahead.

- Horizon `H` (yaml `labels.horizon`, default 32): signal `Δ = mid[t+H] - mid[t]`
- Cost: `κ * spread[t]` (`labels.kappa`, default 1.0; fees ignored)
- Mapping:
  - `Δ > +cost` → `BUY` (1)
  - `Δ < -cost` → `SELL` (2)
  - otherwise → `HOLD` (0)
- Last `H` ticks: `valid=false`, label `-1` (dropped from training)
- `CANCEL` / `MODIFY` exist in the 5-way head but are **not** labeled in V1

Output `labels.npz`: `labels` int8 `[N]`, `valid` bool `[N]`, `seq`, plus horizon/kappa metadata.

```bash
PYTHONPATH=software/snn uv run python -m snn_labels.labels \
  --ticks data/processed/binance/btcusdt/<session>/ticks.jsonl \
  --config config/snn.yaml \
  --out data/processed/binance/btcusdt/<session>/labels.npz
```

---

## Windows and split

- Window length `T = training.sequence_length` (default 128)
- Sample: spikes `[t-T+1 .. t]` → label at index `t` (must be `valid`)
- Temporal split on ordered window ends: **70% / 15% / 15%** train / val / test (no global shuffle of time)
- Multi-session later: prefer whole sessions in one split, not mixed ticks

Implemented in `software/snn/snn_data/dataset.py`.

---

## Model and loss

`HardwareAlignedTradingSNN` (`software/snn/snn_model/model.py`):

- Linear layers **without bias**, LIF `reset=zero`, β from yaml (`0.75` / `0.9375` / `0.75`)
- Surrogate: `atan` (`training.surrogate_alpha`)
- Forward input shape: `[T, B, 16]` (the train loop transposes DataLoader `[B, T, 16]`)
- Stage A loss: **cross-entropy** on pooled output membrane (`training.loss_pool: mean` by default), with optional `class_weights` for HOLD/BUY/SELL

Checkpoints land under `models/checkpoints/` (gitignored payloads; folders kept):

- `stage_a.pt` — best validation loss
- `stage_a_last.pt` — last epoch

Early stopping: 10 epochs without val improvement.

```bash
# Forward smoke
PYTHONPATH=software/snn uv run python -m snn_train.train_stage_a \
  --spikes data/processed/binance/btcusdt/<session>/spikes.npz \
  --labels data/processed/binance/btcusdt/<session>/labels.npz \
  --config config/snn.yaml \
  --dry-run

# Full Stage A (epochs from yaml, optional --max-epochs)
PYTHONPATH=software/snn uv run python -m snn_train.train_stage_a \
  --spikes data/processed/binance/btcusdt/<session>/spikes.npz \
  --labels data/processed/binance/btcusdt/<session>/labels.npz \
  --config config/snn.yaml \
  --out-dir models/checkpoints
```

Tests: `PYTHONPATH=software/snn uv run pytest software/snn/tests -q`

---

## Quantization and FPGA export (next)

After a Stage A model that beats naive baselines on held-out data:

1. Quantize weights to `Q4.12` → `models/quantized/`
2. Export `.mem` for RTL → `models/exported/`
3. Dump golden spike/action vectors for Verilator co-sim

Short smoke captures are enough to validate the software path; train a production-like policy on longer joint depth+trade sessions (`docs/CAPTURE_LOB_TRADES.md`).

After a solid Stage A checkpoint, evaluate **trading PnL** (not only classification accuracy) with **barter-rs** — see `docs/BARTER_EVAL.md` and `plan.md` §6.0 / phase 2b.
