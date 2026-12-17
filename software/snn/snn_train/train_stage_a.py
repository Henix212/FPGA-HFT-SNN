"""Stage A supervised imitation training (CE on pooled V_out)."""

from __future__ import annotations

import argparse
from pathlib import Path

import numpy as np
import torch
import torch.nn as nn
import yaml


def _macro_f1(y_true, y_pred, labels=(0, 1, 2)):
    scores = []
    for c in labels:
        tp = ((y_pred == c) & (y_true == c)).sum().item()
        fp = ((y_pred == c) & (y_true != c)).sum().item()
        fn = ((y_pred != c) & (y_true == c)).sum().item()
        prec = tp / (tp + fp) if (tp + fp) else 0.0
        rec = tp / (tp + fn) if (tp + fn) else 0.0
        scores.append(0.0 if prec + rec == 0 else 2 * prec * rec / (prec + rec))
    return sum(scores) / len(scores)


def _pool_logits(mem: torch.Tensor, pool: str) -> torch.Tensor:
    """mem: [T, B, C] → logits [B, C]."""
    if pool == "last":
        return mem[-1]
    if pool == "mean":
        return mem.mean(dim=0)
    if pool == "sum":
        return mem.sum(dim=0)
    raise ValueError(f"unknown training.loss_pool={pool!r} (use mean|last|sum)")


def _class_weights(cfg: dict, labels_path: str, device: torch.device) -> torch.Tensor:
    """Yaml weights if set; else inverse-frequency on {0,1,2} from labels.npz."""
    tw = cfg.get("training", {}).get("class_weights")
    n_actions = int(cfg["architecture"]["num_actions"])
    if tw is not None:
        w = torch.tensor([float(x) for x in tw], dtype=torch.float32, device=device)
        if w.numel() != n_actions:
            raise ValueError(f"class_weights len {w.numel()} != num_actions {n_actions}")
        return w

    z = np.load(labels_path)
    lab = z["labels"][z["valid"].astype(bool)]
    counts = np.bincount(lab.astype(np.int64), minlength=3).astype(np.float64)
    active = max(int((counts > 0).sum()), 1)
    total = float(counts.sum())
    w = np.zeros(n_actions, dtype=np.float64)
    for c in range(3):
        w[c] = total / (active * counts[c]) if counts[c] > 0 else 0.0
    return torch.tensor(w, dtype=torch.float32, device=device)


def _evaluate(model, loader, device, loss_fn, pool: str):
    model.eval()
    total_loss = 0.0
    n = 0
    ys, preds = [], []
    with torch.no_grad():
        for x, y in loader:
            x = x.transpose(0, 1).to(device)
            y = y.to(device)
            _spk, mem = model(x)
            logits = _pool_logits(mem, pool)
            # Predictions only among active trading classes 0..2
            pred = logits[:, :3].argmax(dim=1)
            loss = loss_fn(logits, y)
            total_loss += loss.item() * y.size(0)
            n += y.size(0)
            ys.append(y.cpu())
            preds.append(pred.cpu())
    y_all = torch.cat(ys)
    p_all = torch.cat(preds)
    acc = (y_all == p_all).float().mean().item()
    f1 = _macro_f1(y_all, p_all)
    return total_loss / max(n, 1), float(acc), float(f1)


def main(argv=None):
    p = argparse.ArgumentParser(description="Stage A SNN train (imitation)")
    p.add_argument("--spikes", required=True)
    p.add_argument("--labels", required=True)
    p.add_argument("--config", required=True)
    p.add_argument(
        "--out-dir",
        default="models/checkpoints",
        help="PyTorch .pt dir (repo layout: models/checkpoints)",
    )
    p.add_argument(
        "--dry-run",
        action="store_true",
        help="Only build dataloaders / one forward (no epochs)",
    )
    p.add_argument("--max-epochs", type=int, default=None)
    args = p.parse_args(argv)

    from snn_data.dataset import make_dataloaders
    from snn_model.model import HardwareAlignedTradingSNN

    train_loader, val_loader, test_loader, meta = make_dataloaders(
        args.spikes, args.labels, args.config
    )
    print(
        f"dataloaders ok train={meta['n_train']} val={meta['n_val']} "
        f"test={meta['n_test']} T={meta['seq_len']} bs={meta['batch_size']}"
    )

    with Path(args.config).open() as f:
        cfg = yaml.safe_load(f)

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    model = HardwareAlignedTradingSNN(cfg).to(device)
    pool = str(cfg.get("training", {}).get("loss_pool", "mean"))
    weights = _class_weights(cfg, args.labels, device)
    loss_fn = nn.CrossEntropyLoss(weight=weights)
    print(f"loss_pool={pool} class_weights={weights.tolist()}")

    if args.dry_run:
        x, y = next(iter(train_loader))
        x_t = x.transpose(0, 1).to(device)
        spk, mem = model(x_t)
        logits = _pool_logits(mem, pool)
        print(
            f"forward ok spikes_in={tuple(x.shape)} "
            f"spk_out={tuple(spk.shape)} mem_out={tuple(mem.shape)} "
            f"logits={tuple(logits.shape)} labels={tuple(y.shape)} device={device}"
        )
        return

    opt = torch.optim.Adam(model.parameters(), lr=float(cfg["training"]["lr"]))
    epochs = int(args.max_epochs or cfg["training"]["epochs_stage_a"])
    out = Path(args.out_dir)
    out.mkdir(parents=True, exist_ok=True)

    best_val = float("inf")
    patience, bad = 10, 0

    for epoch in range(1, epochs + 1):
        model.train()
        total_loss, n = 0.0, 0
        for x, y in train_loader:
            x = x.transpose(0, 1).to(device)
            y = y.to(device)
            opt.zero_grad(set_to_none=True)
            _spk, mem = model(x)
            loss = loss_fn(_pool_logits(mem, pool), y)
            loss.backward()
            opt.step()
            total_loss += loss.item() * y.size(0)
            n += y.size(0)

        train_loss = total_loss / max(n, 1)
        val_loss, val_acc, val_f1 = _evaluate(model, val_loader, device, loss_fn, pool)
        print(
            f"epoch {epoch:03d} train_loss={train_loss:.4f} "
            f"val_loss={val_loss:.4f} val_acc={val_acc:.3f} val_f1={val_f1:.3f}"
        )

        ckpt = {
            "epoch": epoch,
            "model": model.state_dict(),
            "cfg": cfg,
            "val_loss": val_loss,
            "val_acc": val_acc,
            "val_f1": val_f1,
            "loss_pool": pool,
        }
        torch.save(ckpt, out / "stage_a_last.pt")
        if val_loss < best_val:
            best_val = val_loss
            bad = 0
            torch.save(ckpt, out / "stage_a.pt")
        else:
            bad += 1
            if bad >= patience:
                print(f"early stop at epoch {epoch}")
                break

    test_loss, test_acc, test_f1 = _evaluate(model, test_loader, device, loss_fn, pool)
    print(f"test_loss={test_loss:.4f} test_acc={test_acc:.3f} test_f1={test_f1:.3f}")


if __name__ == "__main__":
    main()
