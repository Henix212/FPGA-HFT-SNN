"""16→32→16→7 LIF SNN for MM V1 (snnTorch)."""

from __future__ import annotations

import torch
import torch.nn as nn


class MMSnn(nn.Module):
    """
    TODO: fc1/lif1 → fc2/lif2 → fc3/lif3 with betas from snn.yaml.
    forward(spike_seq): spike_seq [T, B, 16] → (spk_out [T,B,7], mem_out [...])
    """

    def __init__(
        self,
        num_inputs: int = 16,
        hidden1: int = 32,
        hidden2: int = 16,
        num_actions: int = 7,
        beta1: float = 0.75,
        beta2: float = 0.9375,
        beta_out: float = 0.75,
        surrogate_alpha: float = 2.0,
    ):
        super().__init__()
        raise NotImplementedError("TODO: MMSnn.__init__")

    def forward(self, spike_seq: torch.Tensor):
        raise NotImplementedError("TODO: MMSnn.forward")

    def reset_state(self):
        """TODO: clear LIF membrane/spk state between sequences."""
        raise NotImplementedError("TODO: MMSnn.reset_state")
