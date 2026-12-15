"""Sliding spike windows + temporal split. Label = last tick of window (V1)."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import yaml

try:
    import torch
    from torch.utils.data import DataLoader, Dataset
except ImportError:  # pragma: no cover
    torch = None
    DataLoader = None
    Dataset = object


def load_session_arrays(spikes_path, labels_path):
    sp = np.load(spikes_path)
    lb = np.load(labels_path)
    spikes = sp["spikes"].astype(np.float32)
    seq_s = sp["seq"]
    labels = lb["labels"].astype(np.int64)
    valid = lb["valid"].astype(bool)
    seq_l = lb["seq"]
    if len(spikes) != len(labels):
        raise ValueError(f"length mismatch spikes={len(spikes)} labels={len(labels)}")
    if not np.array_equal(seq_s, seq_l):
        raise ValueError("seq mismatch between spikes.npz and labels.npz")
    return spikes, labels, valid, seq_s


def window_end_indices(valid: np.ndarray, seq_len: int) -> np.ndarray:
    """Indices i where window [i-T+1, i] is in-bounds and label at i is valid."""
    n = len(valid)
    if seq_len < 1:
        raise ValueError("sequence_length must be >= 1")
    starts = seq_len - 1
    idx = np.arange(starts, n, dtype=np.int64)
    return idx[valid[idx]]


def temporal_split_indices(indices: np.ndarray, train_frac: float, val_frac: float):
    """Split ordered end-indices 70/15/15 (no shuffle)."""
    n = len(indices)
    if n == 0:
        return indices, indices, indices
    n_train = int(n * train_frac)
    n_val = int(n * val_frac)
    train = indices[:n_train]
    val = indices[n_train : n_train + n_val]
    test = indices[n_train + n_val :]
    return train, val, test


class SpikeWindowDataset(Dataset):
    """
    Each item:
      spikes: float32 [T, 16]
      label:  int64 scalar (action at window end)
    """

    def __init__(self, spikes, labels, end_indices, seq_len: int):
        self.spikes = spikes
        self.labels = labels
        self.end_indices = np.asarray(end_indices, dtype=np.int64)
        self.seq_len = int(seq_len)

    def __len__(self):
        return len(self.end_indices)

    def __getitem__(self, i):
        end = int(self.end_indices[i])
        start = end - self.seq_len + 1
        x = self.spikes[start : end + 1]  # [T, 16]
        y = self.labels[end]
        if torch is not None:
            return torch.from_numpy(x), torch.tensor(y, dtype=torch.long)
        return x, y


def make_dataloaders(
    spikes_path,
    labels_path,
    config_path,
    batch_size: int | None = None,
    num_workers: int = 0,
):
    if torch is None:
        raise ImportError("torch required for make_dataloaders")

    with Path(config_path).open() as f:
        cfg = yaml.safe_load(f)
    tr = cfg["training"]
    seq_len = int(tr["sequence_length"])
    bs = int(batch_size if batch_size is not None else tr["batch_size"])
    train_frac = float(tr["train_frac"])
    val_frac = float(tr["val_frac"])

    spikes, labels, valid, _seq = load_session_arrays(spikes_path, labels_path)
    ends = window_end_indices(valid, seq_len)
    train_i, val_i, test_i = temporal_split_indices(ends, train_frac, val_frac)

    train_ds = SpikeWindowDataset(spikes, labels, train_i, seq_len)
    val_ds = SpikeWindowDataset(spikes, labels, val_i, seq_len)
    test_ds = SpikeWindowDataset(spikes, labels, test_i, seq_len)

    train_loader = DataLoader(
        train_ds, batch_size=bs, shuffle=True, num_workers=num_workers, drop_last=False
    )
    val_loader = DataLoader(
        val_ds, batch_size=bs, shuffle=False, num_workers=num_workers
    )
    test_loader = DataLoader(
        test_ds, batch_size=bs, shuffle=False, num_workers=num_workers
    )
    meta = {
        "seq_len": seq_len,
        "n_train": len(train_ds),
        "n_val": len(val_ds),
        "n_test": len(test_ds),
        "batch_size": bs,
    }
    return train_loader, val_loader, test_loader, meta
