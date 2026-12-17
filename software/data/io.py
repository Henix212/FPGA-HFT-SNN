"""Data I/O helpers."""

from __future__ import annotations

from pathlib import Path
from typing import Any

import numpy as np


def load_ticks_jsonl(path: str | Path, max_ticks: int | None = None) -> list[dict]:
    """TODO: read session_*_ticks.jsonl into list[dict]."""
    raise NotImplementedError("TODO: load_ticks_jsonl")


def save_npz(path: str | Path, **arrays: Any) -> Path:
    """TODO: np.savez_compressed wrapper."""
    raise NotImplementedError("TODO: save_npz")


def build_spikes_and_labels(
    ticks_path: str | Path,
    out_npz: str | Path,
    cfg: dict | None = None,
) -> Path:
    """
    TODO: encode_ticks_jsonl + build_mm_oracle_labels → save npz
    keys: spikes, labels, seq (optional).
    """
    raise NotImplementedError("TODO: build_spikes_and_labels")
