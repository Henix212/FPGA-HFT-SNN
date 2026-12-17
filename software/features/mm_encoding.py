import json
from collections import deque
from pathlib import Path

import numpy as np
import yaml

ROOT = Path(__file__).resolve().parents[2]
CFG_PATH = ROOT / "config" / "snn.yaml"
RISK_PATH = ROOT / "config" / "risk.yaml"

# 16-ch MM V1 map
#  0 BID_ADD          1 BID_CANCEL
#  2 ASK_ADD          3 ASK_CANCEL
#  4 TRADE_BUY        5 TRADE_SELL
#  6 OBI_POS          7 OBI_NEG
#  8 OFI_POS          9 OFI_NEG
# 10 SPREAD_TIGHT
# 11 INV_LONG_WARN   12 INV_SHORT_WARN   13 INV_EXTREME
# 14 OPEN_BID        15 OPEN_ASK
N_IN = 16
SPREAD_WINDOW = 1024


def load_cfg():
    with CFG_PATH.open(encoding="utf-8") as f:
        return yaml.safe_load(f)


def load_risk():
    with RISK_PATH.open(encoding="utf-8") as f:
        return yaml.safe_load(f)


def default_state(cfg: dict | None = None, risk: dict | None = None) -> dict:
    risk = risk or load_risk()
    return {
        "inventory": 0.0,
        "has_open_bid": False,
        "has_open_ask": False,
        "q_max": float(risk["limits"]["max_inventory"]),
        "spreads": deque(maxlen=SPREAD_WINDOW),
        "median_spread": 0.0,
    }


def compute_rolling_median_spread(spreads: np.ndarray, window=SPREAD_WINDOW) -> float:
    w = spreads[-window:] if len(spreads) else spreads
    return float(np.median(w) if len(w) else 0.0)


# output format (tight, normal, wide)
def encode_spread_bins(spread, median, tight_mult=1.0, wide_mult=2.0) -> tuple[bool, bool, bool]:
    if median <= 0:
        return True, False, False
    tight = spread <= median * tight_mult
    wide = spread >= median * wide_mult
    normal = (not tight) and (not wide)
    return tight, normal, wide


# output format (long_warn, short_warn, extreme)
def encode_inventory_spikes(inventory, q_max, inv_warn, inv_max) -> tuple[bool, bool, bool]:
    if q_max <= 0:
        return False, False, False
    q_norm = inventory / q_max
    long_warn = q_norm > inv_warn
    short_warn = q_norm < -inv_warn
    extreme = abs(q_norm) >= inv_max
    return bool(long_warn), bool(short_warn), bool(extreme)


def encode_open_order_spikes(has_open_bid, has_open_ask) -> tuple[bool, bool]:
    return bool(has_open_bid), bool(has_open_ask)


def _normalize_ofi(tick: dict) -> float:
    ofi = tick.get("ofi")
    if ofi is None:
        return 0.0
    den = float(tick.get("bid_qty") or 0) + float(tick.get("ask_qty") or 0) + 1.0
    return float(ofi) / den


def _update_spread_median(state: dict, spread) -> float:
    if spread is None:
        return float(state.get("median_spread") or 0.0)
    hist = state.setdefault("spreads", deque(maxlen=SPREAD_WINDOW))
    if not isinstance(hist, deque):
        hist = deque(hist, maxlen=SPREAD_WINDOW)
        state["spreads"] = hist
    hist.append(float(spread))
    median = float(np.median(hist)) if hist else 0.0
    state["median_spread"] = median
    return median


# shape (16,), dtype uint8
def encode_tick_to_spikes(tick: dict, prev: dict | None, state: dict, cfg: dict) -> np.ndarray:
    spike = np.zeros(N_IN, dtype=np.uint8)
    thresholds = cfg["encoding"]["thresholds"]
    spread_cfg = cfg["encoding"]["spread"]
    enc = cfg["encoding"]

    if prev is not None:
        if tick["bid_qty"] > prev["bid_qty"]:
            spike[0] = 1
        if tick["bid_qty"] < prev["bid_qty"]:
            spike[1] = 1
        if tick["ask_qty"] > prev["ask_qty"]:
            spike[2] = 1
        if tick["ask_qty"] < prev["ask_qty"]:
            spike[3] = 1

    event = str(tick.get("event", "")).upper()
    if "TRADE" in event:
        # Binance: trade_buyer_maker=True => seller aggressed => TRADE_SELL
        buyer_maker = tick.get("trade_buyer_maker")
        if buyer_maker is False:
            spike[4] = 1
        elif buyer_maker is True:
            spike[5] = 1

    obi = float(tick.get("obi") or 0.0)
    obi_th = thresholds["obi"]
    if obi > obi_th:
        spike[6] = 1
    if obi < -obi_th:
        spike[7] = 1

    ofi_n = _normalize_ofi(tick)
    ofi_th = thresholds["ofi"]
    if ofi_n > ofi_th:
        spike[8] = 1
    if ofi_n < -ofi_th:
        spike[9] = 1

    median = _update_spread_median(state, tick.get("spread"))
    tight, _normal, _wide = encode_spread_bins(
        float(tick.get("spread") or 0.0),
        median,
        tight_mult=spread_cfg.get("tight_mult", 1.0),
        wide_mult=spread_cfg.get("wide_mult", 2.0),
    )
    spike[10] = int(tight)

    if enc.get("inventory_enabled", True):
        long_w, short_w, extreme = encode_inventory_spikes(
            float(state.get("inventory", 0.0)),
            float(state.get("q_max", 1.0)),
            thresholds["inv_warn"],
            thresholds["inv_max"],
        )
        spike[11] = int(long_w)
        spike[12] = int(short_w)
        spike[13] = int(extreme)

    if enc.get("open_order_flags_enabled", True):
        open_bid, open_ask = encode_open_order_spikes(
            state.get("has_open_bid", False),
            state.get("has_open_ask", False),
        )
        spike[14] = int(open_bid)
        spike[15] = int(open_ask)

    return spike


def encode_ticks_to_spikes(
    ticks: list[dict],
    cfg: dict | None = None,
    state: dict | None = None,
) -> np.ndarray:
    cfg = cfg or load_cfg()
    state = state or default_state(cfg)
    out = np.zeros((len(ticks), N_IN), dtype=np.uint8)
    prev = None
    for i, tick in enumerate(ticks):
        out[i] = encode_tick_to_spikes(tick, prev, state, cfg)
        prev = tick
    return out


def encode_ticks_jsonl(
    path: str | Path,
    cfg: dict | None = None,
    state: dict | None = None,
) -> np.ndarray:
    ticks = []
    with Path(path).open(encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                ticks.append(json.loads(line))
    return encode_ticks_to_spikes(ticks, cfg=cfg, state=state)
