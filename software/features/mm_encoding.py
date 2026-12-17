import json
from pathlib import Path

import numpy as np
from sympy.core.symbol import Boolean
import yaml

ROOT = Path(__file__).resolve().parents[2]
CFG_PATH = ROOT / "config" / "snn.yaml"


def load_cfg():
    with CFG_PATH.open(encoding="utf-8") as f:
        return yaml.safe_load(f)


def compute_rolling_median_spread(spreads: np.ndarray, window=1024) -> float:
    w = spreads[-window:] if len(spreads) else spreads
    return float(np.median(w) if len(w) else 0.0)


# output format (tight, normal, wide)
def encode_spread_bins(spread, median, tight_mult=1.0, wide_mult=2.0) -> (Boolean, Boolean, Boolean):
    if median <= 0:
        return True, False, False
    tight = spread <= median * tight_mult
    wide = spread >= median * wide_mult
    # when spread is not tight and not wide it's normal
    normal = not (tight) and not (wide)
    return tight, normal, wide


# output format (long_warn, short_warn, extreme)
def encode_inventory_spikes(inventory, q_max, inv_warn, inv_max) -> (Boolean, Boolean, Boolean):
    if inventory == 0:
        return False, False, False

    q_norm = inventory / q_max
    long_warn = q_norm > inv_warn
    short_warn = q_norm < -inv_warn
    extreme = np.abs(q_norm) >= inv_max
    return long_warn, short_warn, extreme


def encode_open_order_spikes():
    pass


def encode_tick_to_spikes():
    pass
