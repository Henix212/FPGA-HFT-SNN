"""Stage-A supervised MM training loop (snnTorch + CE on actions)."""

from __future__ import annotations

from pathlib import Path


def build_dataloaders(cfg: dict, npz_path: str | Path):
    """TODO: load npz → sequences → train/val/test DataLoaders."""
    raise NotImplementedError("TODO: build_dataloaders")


def train_epoch(model, loader, optimizer, criterion, device) -> float:
    """TODO: one epoch BPTT; return mean loss."""
    raise NotImplementedError("TODO: train_epoch")


def eval_epoch(model, loader, criterion, device) -> dict:
    """TODO: val loss + accuracy / confusion over 7 MM classes."""
    raise NotImplementedError("TODO: eval_epoch")


def train_stage_a(cfg: dict, npz_path: str | Path, out_dir: str | Path) -> Path:
    """
    TODO: full Stage-A: build model, train epochs_stage_a, save best ckpt.
    Returns path to checkpoint.
    """
    raise NotImplementedError("TODO: train_stage_a")


def main():
    """TODO: CLI — load snn.yaml, run train_stage_a on session_*_mm.npz."""
    raise NotImplementedError("TODO: train_stage_a.main")


if __name__ == "__main__":
    main()
