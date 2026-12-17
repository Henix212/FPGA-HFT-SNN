"""FP32 → Q4.12 weight export for FPGA .mem files."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import torch


def quantize_to_q412(
    w_float: np.ndarray | torch.Tensor,
    frac_bits: int = 12,
    width: int = 16,
) -> np.ndarray:
    """TODO: clip+round to signed Q4.12 int16 (see plan.md quantization)."""
    raise NotImplementedError("TODO: quantize_to_q412")


def export_weight_mem(
    weights: dict[str, np.ndarray],
    out_dir: str | Path,
) -> list[Path]:
    """TODO: write one .mem (hex) per layer for Vivado $readmemh."""
    raise NotImplementedError("TODO: export_weight_mem")


def export_model_checkpoint(
    ckpt_path: str | Path,
    out_dir: str | Path,
    cfg: dict,
) -> list[Path]:
    """TODO: load Stage-A ckpt → quantize all Linear weights → .mem."""
    raise NotImplementedError("TODO: export_model_checkpoint")
