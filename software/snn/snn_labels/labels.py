"""Oracle action labels V1 — see docs/SNN_LABELS_AND_TRAINING.md §2."""

from __future__ import annotations

import argparse
import json
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import yaml

HOLD, BUY, SELL = 0, 1, 2


@dataclass(frozen=True)
class LabelConfig:
    version: int
    horizon: int
    kappa: float
    drop_tail: bool


def load_label_config(cfg_dict: dict) -> LabelConfig:
    lab = cfg_dict["labels"]
    return LabelConfig(
        version=int(lab["version"]),
        horizon=int(lab["horizon"]),
        kappa=float(lab["kappa"]),
        drop_tail=bool(lab.get("drop_tail", True)),
    )


def load_config(path) -> LabelConfig:
    with Path(path).open() as f:
        data = yaml.safe_load(f)
    return load_label_config(data)


def iter_ticks(path):
    with Path(path).open() as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            yield json.loads(line)


def label_session(ticks, cfg: LabelConfig):
    """
    Returns:
      labels: int8 [N]  — HOLD/BUY/SELL; undefined where valid=False (set to -1)
      valid:  bool [N]  — False on last `horizon` ticks when drop_tail
      seqs:   int64 [N]
    """
    mids = []
    spreads = []
    seqs = []
    for t in ticks:
        mids.append(int(t["mid"]))
        spreads.append(int(t["spread"]))
        seqs.append(int(t["seq"]))

    n = len(mids)
    mids_a = np.asarray(mids, dtype=np.int64)
    spreads_a = np.asarray(spreads, dtype=np.int64)
    seqs_a = np.asarray(seqs, dtype=np.int64)

    labels = np.full(n, -1, dtype=np.int8)
    valid = np.ones(n, dtype=bool)
    h = cfg.horizon

    if cfg.drop_tail:
        if h <= 0:
            raise ValueError("labels.horizon must be > 0")
        if n <= h:
            valid[:] = False
            return labels, valid, seqs_a
        valid[n - h :] = False

    for i in range(n):
        if not valid[i]:
            continue
        delta = mids_a[i + h] - mids_a[i]
        cost = spreads_a[i] * cfg.kappa
        if delta > cost:
            labels[i] = BUY
        elif delta < -cost:
            labels[i] = SELL
        else:
            labels[i] = HOLD

    return labels, valid, seqs_a


def save_labels(out_path, labels, valid, seqs, cfg: LabelConfig):
    out = Path(out_path)
    out.parent.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(
        out,
        labels=labels,
        valid=valid,
        seq=seqs,
        labels_version=np.int32(cfg.version),
        horizon=np.int32(cfg.horizon),
        kappa=np.float64(cfg.kappa),
    )


def main(argv=None):
    p = argparse.ArgumentParser(description="Oracle labels from ticks.jsonl (V1)")
    p.add_argument("--ticks", required=True)
    p.add_argument("--config", required=True)
    p.add_argument("--out", required=True, help="Output labels.npz")
    args = p.parse_args(argv)

    cfg = load_config(args.config)
    labels, valid, seqs = label_session(iter_ticks(args.ticks), cfg)
    save_labels(args.out, labels, valid, seqs, cfg)

    n_valid = int(valid.sum())
    dist = {
        "HOLD": int((labels[valid] == HOLD).sum()),
        "BUY": int((labels[valid] == BUY).sum()),
        "SELL": int((labels[valid] == SELL).sum()),
    }
    print(f"wrote {args.out} n={len(labels)} valid={n_valid} dist={dist}")


if __name__ == "__main__":
    main()
