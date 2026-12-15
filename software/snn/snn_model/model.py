"""Hardware-aligned 16→32→16→5 LIF SNN (plan.md §4.4, config/snn.yaml)."""

from __future__ import annotations

import torch
import torch.nn as nn
import snntorch as snn
from snntorch import surrogate


class HardwareAlignedTradingSNN(nn.Module):
    """
    - bias=False (thresholds absorb bias)
    - beta from yaml (power-of-two friendly)
    - reset_mechanism='zero'

    forward(spike_seq):
      spike_seq: [T, B, num_inputs]
      returns: spk_out [T, B, num_actions], mem_out [T, B, num_actions]
    """

    def __init__(self, cfg: dict):
        super().__init__()
        arch = cfg["architecture"]
        lif = cfg["lif"]
        tr = cfg.get("training", {})

        num_inputs = int(arch["num_inputs"])
        hidden1 = int(arch["hidden1"])
        hidden2 = int(arch["hidden2"])
        num_actions = int(arch["num_actions"])

        alpha = float(tr.get("surrogate_alpha", 2.0))
        spike_grad = surrogate.atan(alpha=alpha)

        beta1 = float(lif["beta1"])
        beta2 = float(lif["beta2"])
        beta_out = float(lif["beta_out"])
        v_th = float(lif.get("v_th", 1.0))
        reset = str(lif.get("reset", "zero"))

        self.fc1 = nn.Linear(num_inputs, hidden1, bias=False)
        self.lif1 = snn.Leaky(
            beta=beta1, threshold=v_th, spike_grad=spike_grad, reset_mechanism=reset
        )

        self.fc2 = nn.Linear(hidden1, hidden2, bias=False)
        self.lif2 = snn.Leaky(
            beta=beta2, threshold=v_th, spike_grad=spike_grad, reset_mechanism=reset
        )

        self.fc3 = nn.Linear(hidden2, num_actions, bias=False)
        self.lif3 = snn.Leaky(
            beta=beta_out, threshold=v_th, spike_grad=spike_grad, reset_mechanism=reset
        )

    def forward(self, spike_seq: torch.Tensor):
        # spike_seq: [T, B, C]
        mem1 = self.lif1.init_leaky()
        mem2 = self.lif2.init_leaky()
        mem3 = self.lif3.init_leaky()

        spk_out_rec = []
        mem_out_rec = []

        for step in range(spike_seq.size(0)):
            cur1 = self.fc1(spike_seq[step])
            spk1, mem1 = self.lif1(cur1, mem1)

            cur2 = self.fc2(spk1)
            spk2, mem2 = self.lif2(cur2, mem2)

            cur3 = self.fc3(spk2)
            spk3, mem3 = self.lif3(cur3, mem3)

            spk_out_rec.append(spk3)
            mem_out_rec.append(mem3)

        return torch.stack(spk_out_rec, dim=0), torch.stack(mem_out_rec, dim=0)
