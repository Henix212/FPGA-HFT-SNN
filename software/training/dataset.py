"""Spike + MM label datasets for Stage-A training."""

from __future__ import annotations

from pathlib import Path

import numpy as np


def load_spike_label_npz(path: str | Path) -> tuple[np.ndarray, np.ndarray]:
    """TODO: load spikes [T, 16] uint8 and labels [T] int64 from npz."""
    raise NotImplementedError("TODO: load_spike_label_npz")


def split_train_val_test(
    n: int,
    train_frac: float = 0.7,
    val_frac: float = 0.15,
    seed: int = 0,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """TODO: return index arrays (train_idx, val_idx, test_idx)."""
    raise NotImplementedError("TODO: split_train_val_test")


def make_sequences(
    spikes: np.ndarray,
    labels: np.ndarray,
    sequence_length: int,
    stride: int | None = None,
) -> tuple[np.ndarray, np.ndarray]:
    """
    TODO: window into [N, T, 16] spikes and [N] or [N, T] labels.
    sequence_length from snn.yaml training.sequence_length.
    """
    raise NotImplementedError("TODO: make_sequences")


class SpikeLabelDataset:
    """TODO: torch Dataset wrapping sequences (implement __len__/__getitem__)."""

    def __init__(self, spikes: np.ndarray, labels: np.ndarray):
        self.spikes = spikes
        self.labels = labels

    def __len__(self) -> int:
        raise NotImplementedError("TODO: SpikeLabelDataset.__len__")

    def __getitem__(self, idx: int):
        raise NotImplementedError("TODO: SpikeLabelDataset.__getitem__")
