"""Quick plots for spikes / actions / PnL."""

from __future__ import annotations

from pathlib import Path

import numpy as np


def plot_spike_raster(spikes: np.ndarray, out_path: str | Path | None = None):
    """TODO: matplotlib raster [T, 16]."""
    raise NotImplementedError("TODO: plot_spike_raster")


def plot_action_timeline(labels: np.ndarray, out_path: str | Path | None = None):
    """TODO: plot MM action_ids over time."""
    raise NotImplementedError("TODO: plot_action_timeline")


def plot_equity(ledger: list[dict], out_path: str | Path | None = None):
    """TODO: cumulative maker PnL curve."""
    raise NotImplementedError("TODO: plot_equity")
