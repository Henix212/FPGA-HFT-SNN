# Spike encoding V1

How continuous LOB ticks become the **16 binary inputs** of the SNN (Python today, FPGA `spike_encoder.sv` later). Spec is frozen: same channel order and rules on both sides.

| | |
|---|---|
| **Input** | `data/processed/.../ticks.jsonl` |
| **Output** | `spikes.npz` — `spikes` uint8 `[N,16]`, `seq` int64 `[N]` |
| **Config** | `config/snn.yaml` → `encoding` |
| **Code** | `software/snn/snn_encode/` |

Background: hybrid event + dual-rail encoding in `plan.md` §3.3. V1 uses features already in processed ticks (no EWMA volatility; inventory channels forced off).

---

## Channel map (HW/SW contract)

| i | Name | Type | Fires when |
|---|---|---|---|
| 0 | `SPK_BID_ADD` | event | Best bid qty ↑ or best bid px ↑ vs previous tick |
| 1 | `SPK_BID_CANCEL` | event | Best bid qty ↓ (same px) or best bid px ↓ |
| 2 | `SPK_ASK_ADD` | event | Best ask qty ↑ or best ask px ↓ |
| 3 | `SPK_ASK_CANCEL` | event | Best ask qty ↓ (same px) or best ask px ↑ |
| 4 | `SPK_TRADE_BUY` | event | `TRADE` and `trade_buyer_maker == false` (buy aggressor) |
| 5 | `SPK_TRADE_SELL` | event | `TRADE` and `trade_buyer_maker == true` (sell aggressor) |
| 6 | `SPK_OBI_POS` | threshold | `obi > +θ_obi` |
| 7 | `SPK_OBI_NEG` | threshold | `obi < -θ_obi` |
| 8 | `SPK_OFI_POS` | threshold | `ofi_norm > +θ_ofi` |
| 9 | `SPK_OFI_NEG` | threshold | `ofi_norm < -θ_ofi` |
| 10 | `SPK_SPREAD_TIGHT` | threshold | `spread <= spread_ticks_max` (V1: one price tick) |
| 11 | `SPK_DMID_POS` | threshold | `dmid_norm > +θ_dmid` |
| 12 | `SPK_DMID_NEG` | threshold | `dmid_norm < -θ_dmid` |
| 13 | `SPK_INV_LONG_WARN` | state | inventory long warn — **always 0 in V1** |
| 14 | `SPK_INV_SHORT_WARN` | state | inventory short warn — **always 0 in V1** |
| 15 | `SPK_INV_EXTREME` | state | inventory extreme — **always 0 in V1** |

Do not reorder channels without bumping `encoding.version`.

---

## Tick fields used

| Field | Role |
|---|---|
| `seq` | 1:1 alignment tick → spike row |
| `event` | `SNAPSHOT` / `DEPTH` / `TRADE` |
| `bid_px`, `bid_qty`, `ask_px`, `ask_qty` | book events 0–3 |
| `trade_buyer_maker` | trade events 4–5 |
| `obi` | already in [-1, 1] |
| `ofi` | may be `null` on SNAPSHOT → treat as `0` |
| `spread`, `delta_mid` | integer price ticks |

First tick: channels 0–3 stay 0 (no previous TOB). After every tick, TOB state is updated for the next comparison (including on `TRADE`).

---

## Normalization

Thresholds in yaml apply to **normalized** features in [-1, 1] (spread is special-cased).

| Feature | Rule |
|---|---|
| OBI | as-is |
| OFI | `clip(ofi / ofi_scale, -1, 1)` — `ofi_scale` = train-set P99 \|ofi\| |
| Δmid | `clip(delta_mid / dmid_scale, -1, 1)` |
| Spread | fire channel 10 if `spread <= spread_ticks_max` (default `1000000`) |
| Inventory | disabled (`inventory_enabled: false`) |

Freeze scales in `config/snn.yaml` for a given training dataset; recalculate when the corpus changes.

Default thresholds: `obi=0.7`, `ofi=0.5`, `dmid=0.2`. Scales `ofi_scale` / `dmid_scale` are frozen per training corpus in `config/snn.yaml`.

---

## Event → which channels may fire

| `event` | 0–3 (book Δ) | 4–5 (trade) | 6–12 (thresholds) | 13–15 |
|---|---|---|---|---|
| `SNAPSHOT` | no | no | yes | no |
| `DEPTH` | yes | no | yes | no |
| `TRADE` | no | yes | yes | no |

---

## Running the encoder

```bash
PYTHONPATH=software/snn uv run python -m snn_encode.encode \
  --ticks data/processed/binance/btcusdt/<session>/ticks.jsonl \
  --config config/snn.yaml \
  --out data/processed/binance/btcusdt/<session>/spikes.npz
```

`spikes.npz` also stores `encoding_version`, scales, and thresholds for traceability.

---

## Out of scope (V1)

- `SPK_VOLATILITY_HIGH` from the plan → replaced by `DMID_*`
- Separate max-long / max-short inventory rails → single `INV_EXTREME` + two warns (inactive)
- Rate / TTFS coding
