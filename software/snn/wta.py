"""Winner-takes-all action decode (mirrors hardware WTA)."""

from __future__ import annotations

import numpy as np


def wta_select_action(
    membranes: np.ndarray | list[float],
    spikes: np.ndarray | list[int] | None,
    margin: float,
    priority: list[str],
    action_names: list[str],
    cooldown_left: int = 0,
) -> int:
    """
    TODO: pick action_id among spiking outputs with margin + safety priority.
    priority e.g. CANCEL_ALL > CANCEL_* > HOLD > QUOTE_* (snn.yaml wta.priority).
    If cooldown_left > 0 and action is quote spam → HOLD.
    """
    raise NotImplementedError("TODO: wta_select_action")
