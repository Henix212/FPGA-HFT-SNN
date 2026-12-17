from pathlib import Path

import torch
import yaml

from snn_model.model import HardwareAlignedTradingSNN


def test_forward_shapes():
    cfg_path = Path(__file__).resolve().parents[3] / "config" / "snn.yaml"
    with cfg_path.open() as f:
        cfg = yaml.safe_load(f)
    model = HardwareAlignedTradingSNN(cfg)
    t, b, c = 8, 4, cfg["architecture"]["num_inputs"]
    x = torch.randint(0, 2, (t, b, c), dtype=torch.float32)
    spk, mem = model(x)
    assert spk.shape == (t, b, 5)
    assert mem.shape == (t, b, 5)
