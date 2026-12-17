# PROJECT DOCUMENTATION: Autonomous FPGA Trading System Using Spiking Neural Networks

**Document Version:** 1.0.0  
**Status:** Technical Specification & Reference Architecture  
**Target Domain:** Ultra-Low-Latency Quantitative Trading, Neuromorphic Hardware Engineering, Financial Market Microstructure  

---

## Table of Contents

1. [Project Vision & Engineering Philosophy](#1-project-vision--engineering-philosophy)
2. [General System Architecture](#2-general-system-architecture)
3. [Spiking Neural Networks for Autonomous Trading](#3-spiking-neural-networks-for-autonomous-trading)
4. [PC Environment – Software Development & Research Pipeline](#4-pc-environment--software-development--research-pipeline)
5. [FPGA Environment – Hardware Execution Engine](#5-fpga-environment--hardware-execution-engine)
6. [PC–FPGA Communication and Exchange Simulator](#6-pcfpga-communication-and-exchange-simulator)
7. [Tick-to-Trade Latency Optimization](#7-tick-to-trade-latency-optimization)
8. [Verification and Testing Strategy](#8-verification-and-testing-strategy)
9. [Trading & Hardware Performance Evaluation](#9-trading--hardware-performance-evaluation)
10. [Incremental Development Roadmap](#10-incremental-development-roadmap)
11. [Complete Repository Structure](#11-complete-repository-structure)
12. [Engineering Constraints & Explicit Assumptions](#12-engineering-constraints--explicit-assumptions)
13. [References and Technical Resources](#13-references-and-technical-resources)

---

## 1. Project Vision & Engineering Philosophy

### 1.1 Core Objective
The objective of this project is to design, implement, and validate an **Autonomous FPGA-Based Trading System powered by a Spiking Neural Network (SNN)**. Unlike conventional hardware accelerators that merely offload isolated mathematical kernels (such as matrix multiplications or packet parsing) while leaving strategic decision-making to a host CPU, this architecture implements a complete, self-contained **Tick-to-Trade pipeline directly in programmable silicon**.

Once configured and enabled, the FPGA operates as an autonomous algorithmic trading agent capable of executing the entire critical path in deterministic hardware:
1. **Receiving** incoming raw or framed market data packets directly from the physical network interface.
2. **Parsing** financial market events (order additions, cancellations, modifications, and trade executions) at wire speed.
3. **Maintaining** an internal, low-latency hardware representation of the Limit Order Book (LOB).
4. **Extracting** microstructure features (e.g., Order Book Imbalance, Order Flow Imbalance, spread, micro-price dynamics) alongside internal inventory and order states.
5. **Encoding** continuous and discrete market updates into asynchronous binary spike trains.
6. **Executing** real-time inference through a quantized, fixed-point Spiking Neural Network (SNN) policy engine.
7. **Selecting** discrete **market-making** actions (`HOLD`, `QUOTE_BID`, `QUOTE_ASK`, `QUOTE_BOTH`, `CANCEL_BID`, `CANCEL_ASK`, `CANCEL_ALL`; later `SKEW_LONG` / `SKEW_SHORT`) to capture **spread** PnL (maker), not directional mid bets.
8. **Enforcing** mandatory, independent hardware-level pre-trade risk controls and emergency kill-switch overrides.
9. **Generating** and framing outgoing binary order messages.
10. **Transmitting** orders over the physical interface while synchronously updating internal position and pending-order registers.

### 1.2 Architectural Separation of Concerns
A strict boundary separates the **Host PC Environment** from the **FPGA Target Hardware**:
* **Zero CPU Intervention in the Critical Path:** During active trading, no host CPU, operating system kernel, PCIe driver, or software thread participates in market data processing, neural inference, risk validation, or order generation.
* **Host PC Role:** The PC serves exclusively as an offline research, model training, quantization, hardware synthesis, configuration, exchange simulation, and post-trade telemetry workstation.

---

## 2. General System Architecture

The end-to-end system is partitioned into two asynchronous domains connected via a deterministic, low-latency physical link (Ethernet UDP for primary laboratory deployment, UART for early bring-up).

```
+---------------------------------------------------------------------------------------------------+
|                                  HOST PC ENVIRONMENT (Offline & Sim)                              |
|                                                                                                   |
|  [Historical L2/L3 Data] ---> [Python LOB & Feature Pipeline] ---> [snnTorch / PyTorch Training]   |
|                                                                             |                     |
|  [PnL & Telemetry UI] <--- [C++ Exchange & Matching Engine Sim] <--- [Fixed-Point Quantizer/BRAM] |
+--------------------------------------|--------------------------------------|---------------------+
                                       | Market Data Stream                   | Configuration / Control
                                       | (Ethernet UDP / UART)                | (Bitstream / AXI / UART)
                                       v                                      v
+---------------------------------------------------------------------------------------------------+
|                                FPGA AUTONOMOUS TRADING ENGINE (Real-Time)                         |
|                                                                                                   |
|  +---------------+    +---------------+    +---------------+    +---------------+                 |
|  | Stage 1:      |    | Stage 2:      |    | Stage 3:      |    | Stage 3b:     |                 |
|  | Market Data   |--->| Hardware LOB  |--->| Feature       |--->| Spike         |                 |
|  | RX & Parser   |    | Tracker       |    | Extractor     |    | Encoder       |                 |
|  +---------------+    +---------------+    +---------------+    +-------+-------+                 |
|                                                                         |                         |
|                                                                         v                         |
|  +---------------+    +---------------+    +---------------+    +---------------+                 |
|  | Stage 6:      |    | Stage 5:      |    | Stage 4b:     |    | Stage 4a:     |                 |
|  | Order Gen &   |<---| Hardware Risk |<---| Action Policy |<---| SNN Inference |                 |
|  | TX Framer     |    | Controller    |    | Decoder (WTA) |    | Core (LIF)    |                 |
|  +-------+-------+    +-------+-------+    +---------------+    +---------------+                 |
|          |                    ^                                         ^                         |
|          |                    |             +---------------+           |                         |
|          +--------------------+-------------| Inventory &   |-----------+                         |
|          | Outgoing Orders                  | Order Tracker | (State Feedback)                    |
|          v                                  +---------------+                                     |
|  [To C++ Matching Engine]                                                                         |
+---------------------------------------------------------------------------------------------------+
```

### 2.1 PC Side – Software Development and Trading Simulation
The PC environment provides the mathematical and software infrastructure required to discover alpha, train the SNN under realistic execution constraints, and verify hardware bit-accuracy:
* **Data Engineering:** Ingestion of tick-by-tick trade and Level 2/Level 3 order book datasets, reconstruction of historical book states, and computation of ground-truth microstructure features.
* **Neuromorphic Research & Training:** Implementation of Leaky Integrate-and-Fire (LIF) networks using PyTorch and `snnTorch`, utilizing Surrogate Gradient Descent or Policy Distillation to learn profitable execution policies.
* **Quantization & Export:** Conversion of floating-point synaptic weights ($W \in \mathbb{R}$) and membrane decay constants ($\beta \in (0,1)$) into signed fixed-point representations (e.g., `Q4.12` or `Q1.7`), exporting `.mem` files for FPGA Block RAM (BRAM) or register initialization.
* **Exchange & Matching Engine Simulator:** A high-performance C++ application that replays historical market feeds to the FPGA, accepts incoming FPGA order packets, simulates queue position, fill probability, maker/taker fees, and slippage, and returns execution reports (`ACK`, `FILL`, `REJECT`).

### 2.2 FPGA Side – Autonomous Trading Engine

#### Stage 1 – Market Data RX and Packet Parser
* **Physical & Link Interfaces:**
  * *Primary Reference Target:* 1Gbps / 10Gbps Ethernet MAC + UDP/IP hardware offload stack (custom lightweight RTL UDP parser bypassing TCP state overhead).
  * *Early Bring-Up Prototype:* High-speed UART (e.g., 921,600 bps or 3 Mbps) for deterministic cycle-stepped debugging on entry-level academic boards lacking Ethernet PHYs.
  * *Future Extension:* PCIe Gen3/Gen4 DMA streaming or direct SFP+ transceiver integration (10GBASE-R).
* **Event Extraction:** As bytes arrive on an AXI4-Stream bus (`tdata`, `tvalid`, `tready`, `tlast`), a finite state machine (FSM) extracts message headers and fields: `MSG_TYPE` (`ADD`, `MODIFY`, `CANCEL`, `TRADE`, `SNAPSHOT`), `SIDE` (`BID`/`ASK`), `PRICE` (fixed-point integer ticks), `QUANTITY`, and `TIMESTAMP`.
* **Raw Exchange Messages vs. Preprocessed LOB Updates:**
  * *Raw L3 Messages (e.g., Nasdaq ITCH 5.0):* Provide individual order IDs (`AddOrder`, `OrderExecuted`, `OrderDelete`). Requires the FPGA to store an active Order-ID hash table in BRAM/UltraRAM to map cancellations back to price levels. Higher informational alpha (reveals queue position and spoofing), higher BRAM cost.
  * *Preprocessed L2 Price-Level Updates (e.g., Crypto WebSocket depth diffs):* Directly report aggregated volume changes at specific price levels (`Set Bid Price P to Qty Q`). Eliminates Order-ID lookup tables, drastically reducing FPGA memory footprint. **Design Choice:** The initial prototype adopts a fixed-size binary L2/L3 hybrid message format suitable for both raw event replay and minimal BRAM usage.

#### Stage 2 – Limit Order Book (LOB) Tracker
* **Internal Market State:** Maintained in parallel Flip-Flop (FF) registers for Top-of-Book ($L_1$) and distributed/Block RAM for deeper levels ($L_2 \dots L_N$):
  * Best Bid Price ($P_b^{(1)}$) and Best Ask Price ($P_a^{(1)}$)
  * Best Bid Volume ($V_b^{(1)}$) and Best Ask Volume ($V_a^{(1)}$)
  * Aggregated Top-$K$ Bid/Ask Volumes ($K=5$)
  * Derived metrics updated combinatorially or within 1 pipeline cycle: Mid-Price, Spread, Recent Trade Direction ($D_{\text{trade}} \in \{-1, 0, +1\}$), and Last Trade Volume.
* **Trade-offs (Full LOB vs. Reduced-Depth LOB):**
  * A *Full LOB* (thousands of price levels) requires external DDR4/HBM memory or complex hardware B-trees/skip-lists in UltraRAM, introducing variable memory access latency (10–100+ cycles).
  * A *Reduced-Depth Sliding-Window LOB* (tracking $N = 8$ or $16$ price ticks around the current Mid-Price using circular register arrays) enables **$O(1)$ single-cycle access** to all relevant price levels, zero external DRAM dependency, and strictly deterministic latency.

#### Stage 3 – Market Feature Extraction
All features are computed in fixed-point integer arithmetic without division wherever possible (replacing division by powers of two with arithmetic right shifts `>>>`, or using pipelined non-restoring dividers / reciprocal lookup tables).

1. **Spread ($S_t$):**
   $$S_t = P_a^{(1)}(t) - P_b^{(1)}(t)$$
   *Hardware:* Single 32-bit integer subtractor (1 LUT level, combinatorial).

2. **Mid-Price ($M_t$) and Mid-Price Delta ($\Delta M_t$):**
   $$M_t = \frac{P_a^{(1)}(t) + P_b^{(1)}(t)}{2} = \left(P_a^{(1)}(t) + P_b^{(1)}(t)\right) \gg 1$$
   $$\Delta M_t = M_t - M_{t-1}$$
   *Hardware:* Adder + 1-bit right shift (zero logic cost for shift) + registered previous value.

3. **Order Book Imbalance ($\text{OBI}_t$):**
   $$\text{OBI}_t = \frac{V_b^{(1)}(t) - V_a^{(1)}(t)}{V_b^{(1)}(t) + V_a^{(1)}(t)} \in [-1, +1]$$
   *Hardware:* Numerator and denominator computed via parallel adders/subtractors; ratio approximated in 2 cycles using a reciprocal ROM lookup table indexed by the leading-one bit position of $(V_b^{(1)} + V_a^{(1)})$ multiplied by $(V_b^{(1)} - V_a^{(1)})$.

4. **Order Flow Imbalance ($\text{OFI}_t$, Cont et al., 2014):**
   Measures net supply/demand pressure at the best quotes between events $t-1$ and $t$:
   $$\text{OFI}_t = \Delta W_t - \Delta V_t$$
   where:
   $$\Delta W_t = \begin{cases} V_b^{(1)}(t) & \text{if } P_b^{(1)}(t) > P_b^{(1)}(t-1) \\ V_b^{(1)}(t) - V_b^{(1)}(t-1) & \text{if } P_b^{(1)}(t) = P_b^{(1)}(t-1) \\ -V_b^{(1)}(t-1) & \text{if } P_b^{(1)}(t) < P_b^{(1)}(t-1) \end{cases}$$
   $$\Delta V_t = \begin{cases} -V_a^{(1)}(t-1) & \text{if } P_a^{(1)}(t) > P_a^{(1)}(t-1) \\ V_a^{(1)}(t) - V_a^{(1)}(t-1) & \text{if } P_a^{(1)}(t) = P_a^{(1)}(t-1) \\ V_a^{(1)}(t) & \text{if } P_a^{(1)}(t) < P_a^{(1)}(t-1) \end{cases}$$
   *Hardware:* Purely combinatorial comparators and multiplexers operating on registered $t$ and $t-1$ Top-of-Book states (1 clock cycle).

5. **Micro-Price ($P_{\text{micro}, t}$):**
   $$P_{\text{micro}, t} = \frac{V_b^{(1)}(t) P_a^{(1)}(t) + V_a^{(1)}(t) P_b^{(1)}(t)}{V_b^{(1)}(t) + V_a^{(1)}(t)} = P_b^{(1)}(t) + S_t \cdot \frac{V_b^{(1)}(t)}{V_b^{(1)}(t) + V_a^{(1)}(t)}$$
   *Hardware:* Reuses the normalized bid volume ratio from the $\text{OBI}_t$ block multiplied by $S_t$ using a single DSP48 slice.

6. **Trade Intensity & Buy/Sell Pressure ($I_{\text{buy}, t}, I_{\text{sell}, t}$):**
   Exponentially weighted moving average (EWMA) of signed trade volume updated upon each `TRADE` event and decayed every $\Delta T$ clock cycles:
   $$I_{\text{buy}}[n] = I_{\text{buy}}[n-1] - \left(I_{\text{buy}}[n-1] \gg k_{\text{decay}}\right) + V_{\text{trade}} \cdot \mathbb{I}(\text{side} = \text{BUY})$$

7. **Short-Term Volatility ($\sigma_t$):**
   Approximated via EWMA of absolute mid-price returns $|\Delta M_t|$ to avoid square-root hardware overhead:
   $$\hat{\sigma}_t = \hat{\sigma}_{t-1} - \left(\hat{\sigma}_{t-1} \gg k_{\sigma}\right) + |\Delta M_t|$$

8. **Internal State Features:**
   Current signed inventory $q_t \in [-Q_{\max}, +Q_{\max}]$, unrealized PnL exposure, and active resting order flags (`has_open_bid`, `has_open_ask`).

* **Raw Data vs. Normalized Neural Inputs:** Raw quantities (e.g., prices in $10^{-2}$ USD, volumes in satoshis or shares) exhibit wide dynamic ranges. Before spike encoding, features are clipped to symmetric bounds $[-F_{\max}, +F_{\max}]$ and bit-shifted into standardized fixed-point `Q1.15` or `Q4.12` signed representations matching the Python training normalization bounds.

#### Stage 4 – SNN Decision Engine (Market Making)
Rather than outputting a passive price forecast, the SNN implements a **direct state-to-action market-making policy** $\pi_\theta(s_t, q_t) \rightarrow a_t$ whose economic objective is **spread capture** (maker fills) minus adverse selection and inventory penalty. By receiving both microstructure features ($s_t$) and current inventory / open-order state ($q_t$, `has_open_bid`, `has_open_ask`), the network learns when to **quote**, **cancel**, or **hold**. When $q_t \gg 0$ (heavily long), it should prefer `CANCEL_BID` / `QUOTE_ASK` (and later `SKEW_SHORT`) over adding bid liquidity — inventory control in the spirit of Avellaneda & Stoikov (2008).  
`# TODO: map_action_to_order_intents(...)` · `# TODO: apply_skew_offsets(...) // SKEW_* later`

#### Stage 5 – Hardware Risk Management
A hardwired, non-bypassable finite state machine and combinatorial rule engine sits between the SNN Action Decoder and the Order Generator. Even if the SNN suffers adversarial input noise, quantization artifacts, or runaway spiking, the Risk Controller enforces absolute invariants:
* Max net inventory ($|q_t + \Delta q| \le Q_{\max}$)
* Max single-order size ($0 < \Delta q \le Q_{\text{order\_max}}$)
* Max notional exposure ($|q_t + \Delta q| \cdot M_t \le E_{\max}$)
* Token-bucket order rate limiter (max $R_{\max}$ orders per sliding time window)
* Duplicate order suppression (cool-down timer on identical price/side orders)
* Physical hardware `KILL_SWITCH` (mapped to an onboard slide switch/GPIO pin) and software `TRADING_ENABLE` register.

#### Stage 6 – Order Generation and TX
Valid MM actions trigger the Order Manager to assign a monotonically increasing 32-bit `Order_ID`, set limit price by **joining Best Bid/Ask** (maker; optional 1-tick improve — see `config/protocol.yaml`), emit cancel-by-side or cancel-all as required, serialize the binary packet, compute an XOR/CRC checksum, and stream bytes to the TX MAC/UART interface. V1 does **not** use IOC/taker crossing as the primary PnL path.  
`# TODO: resolve_quote_price(side, best_bid, best_ask, improve_ticks)` · `# TODO: encode_order_packet(...)`

---

## 3. Spiking Neural Networks for Autonomous Trading

### 3.1 Theoretical Foundations of SNNs
Spiking Neural Networks represent the third generation of artificial neural networks (Maass, 1997). Unlike conventional Artificial Neural Networks (ANNs/DNNs) that process dense, continuous-valued activation vectors synchronously at every inference step, SNNs communicate via sparse, asynchronous binary events called **spikes** ($S_i(t) \in \{0, 1\}$) distributed across continuous or discrete time.

* **Biological Inspiration & Membrane Dynamics:** Each neuron maintains an internal state variable—the **membrane potential** $V(t)$—analogous to electrical charge across a biological lipid bilayer. Incoming presynaptic spikes inject current through weighted synapses ($w_{ij}$), integrating charge over time. In the absence of input, the membrane potential decays exponentially toward a resting baseline ($V_{\text{rest}}$). When $V(t)$ crosses a firing threshold ($V_{\text{th}}$), the neuron emits an output spike and resets its potential.
* **Why SNNs Fit Tick-by-Tick Financial Microstructure:**
  1. **Native Asynchronous Event Processing:** Financial order books do not evolve on a uniform clock; bursts of hundreds of messages occur within microseconds around news or liquidations, followed by milliseconds of inactivity. SNNs process events natively as they arrive without artificial fixed-window resampling.
  2. **Implicit Temporal Memory:** Membrane leakage ($\tau_m$) acts as a built-in, hardware-cheap exponential decay filter, allowing neurons to correlate sequences of events (e.g., aggressive sweeping of the ask followed by rapid bid replenishment) without requiring heavy recurrent matrix multiplications (LSTM/GRU) or quadratic self-attention (Transformers).
  3. **Hardware Multiplication Elimination:** Because spikes are binary ($S_j[t] \in \{0, 1\}$), the synaptic accumulation $\sum_j w_{ij} S_j[t]$ reduces from multiply-accumulate (MAC) operations to **conditional additions** (`if (spike[j]) acc += weight[i][j]`), saving scarce FPGA DSP slices and reducing critical path delay.

### 3.2 Leaky Integrate-and-Fire (LIF) Neuron Model

#### Continuous-Time Differential Equation
The sub-threshold dynamics of a current-based Leaky Integrate-and-Fire (LIF) neuron are governed by:
$$\tau_m \frac{dV(t)}{dt} = -\left(V(t) - V_{\text{rest}}\right) + R \cdot I(t)$$
where:
* $V(t)$: Membrane potential at time $t$.
* $V_{\text{rest}}$: Resting membrane potential (set to $0$ in hardware for zero-offset efficiency).
* $\tau_m = R C$: Membrane time constant controlling decay speed.
* $R$: Membrane input resistance (absorbed into synaptic weights $w_{ij}$).
* $I(t) = \sum_j w_{ij} \sum_k \delta(t - t_j^{(k)})$: Total synaptic input current from presynaptic spikes.

When $V(t) \ge V_{\text{th}}$:
1. Emit output spike: $S_i(t) = 1$.
2. Reset membrane potential: $V(t^+) \leftarrow V_{\text{reset}}$ (hard reset to $0$) or $V(t^+) \leftarrow V(t) - V_{\text{th}}$ (soft reset by subtraction).
3. Enter refractory state for duration $T_{\text{ref}}$ during which incoming spikes are ignored.

#### Discrete-Time Formulation for Synchronous FPGA Logic
Discretizing with time step $\Delta t$ (corresponding either to a fixed inference tick or an incoming market event step) using Forward Euler approximation and setting $V_{\text{rest}} = 0$:
$$V[n] = \beta \cdot V[n-1] + \sum_{j=1}^{N_{\text{in}}} w_{ij} S_j[n] - S_i[n-1] \cdot V_{\text{th}}$$
where $\beta = \exp(-\Delta t / \tau_m) \approx 1 - \frac{\Delta t}{\tau_m} \in (0, 1)$ is the membrane decay factor, and the spike generation rule is:
$$S_i[n] = \Theta\left(V[n] - V_{\text{th}}\right) = \begin{cases} 1 & \text{if } V[n] \ge V_{\text{th}} \\ 0 & \text{otherwise} \end{cases}$$

#### Fixed-Point Hardware Optimization (Multiplier-Free Leakage)
To eliminate DSP multipliers in the leakage term $\beta \cdot V[n-1]$, $\beta$ is constrained to the form:
$$\beta = 1 - 2^{-k}, \quad k \in \{1, 2, 3, 4, 5, 6\}$$
Thus, leakage is implemented using an **arithmetic right shift (`>>>`) and a single subtractor**:
$$V_{\text{leaked}}[n] = V[n-1] - (V[n-1] \ggg k)$$
For example, $k = 3 \implies \beta = 1 - 0.125 = 0.875$; $k = 4 \implies \beta = 0.9375$.

| Operation | Hardware Implementation | Resource Cost (16-bit Signed `Q4.12`) | Latency |
| :--- | :--- | :--- | :--- |
| **Synaptic Accumulation** | Adder tree gated by input spike bits (`spike[j] ? weight[j] : 0`) | ~16 LUTs per active synapse | 1–2 cycles (pipelined) |
| **Membrane Leakage** | Arithmetic right shift (`V >>> k`) + 16-bit Subtractor | 16 LUTs, 0 DSPs | Combinatorial |
| **Threshold Comparison** | 16-bit Signed Comparator (`V_next >= V_th`) | ~8 LUTs | Combinatorial |
| **Reset & Refractory** | 2:1 Multiplexer + 4-bit down-counter | 16 LUTs + 20 Flip-Flops | 1 cycle (registered) |

### 3.3 Financial Market Spike Encoding
Transforming continuous and event-based LOB states into binary spike trains requires an encoding scheme aligned with tick-level dynamics:

| Encoding Scheme | Mechanism | Latency | Hardware Cost | Suitability for HFT SNN |
| :--- | :--- | :--- | :--- | :--- |
| **Rate Coding** | Feature magnitude mapped to spike firing frequency over $T$ steps. | High ($T$ cycles needed to estimate rate) | Low (LFSR + Comparator) | **Poor** – Introduces unacceptable windowing delay. |
| **Latency (TTFS) Coding** | Larger feature magnitudes fire earlier within a synchronization frame. | Medium | Medium (Timers per channel) | **Moderate** – Requires artificial frame synchronization. |
| **Delta / Event Coding** | Fires a spike whenever a feature changes by $\pm \Delta_{\text{th}}$ or an atomic LOB event occurs. | **Zero / Immediate (1 cycle)** | **Very Low** (Subtractor + Comparator) | **Optimal** – Native to asynchronous tick-by-tick data. |
| **Population / Thermometer** | Multiple threshold neurons per feature fire simultaneously based on magnitude bins. | **Immediate (1 cycle)** | Low (Parallel comparators) | **Optimal** – Captures instantaneous magnitude in 1 step. |

#### Recommended Hybrid Encoding Architecture (Event + Dual-Rail Threshold Coding)
Each normalized signed feature $x_m[n]$ (e.g., $\text{OBI}_t$, $\text{OFI}_t$, $\Delta M_t$, Inventory $q_t$) is mapped to **two complementary spike channels** (ON/Positive and OFF/Negative) plus **direct event spikes**:
1. **Direct Event Channels (6 bits):**
   * `SPK_BID_ADD`: Bid volume increased at or above Best Bid.
   * `SPK_BID_CANCEL`: Bid volume decreased at Best Bid.
   * `SPK_ASK_ADD`: Ask volume increased at or below Best Ask.
   * `SPK_ASK_CANCEL`: Ask volume decreased at Best Ask.
   * `SPK_TRADE_BUY`: Aggressive buyer-initiated trade occurred.
   * `SPK_TRADE_SELL`: Aggressive seller-initiated trade occurred.
2. **Dual-Rail Threshold Channels (10 bits):**
   * `SPK_OBI_POS` / `SPK_OBI_NEG`: Fires if $\text{OBI}_t > +\theta_{\text{obi}}$ or $\text{OBI}_t < -\theta_{\text{obi}}$.
   * `SPK_OFI_STRONG_POS` / `SPK_OFI_STRONG_NEG`: Fires when cumulative $\text{OFI}_t$ exceeds high-conviction threshold.
   * `SPK_SPREAD_TIGHT` / normal / wide: **relative** bins vs rolling/session median spread (do **not** use a raw absolute tick ceiling that stays always-on when spread ≡ 1 tick). `# TODO: encode_spread_bins(...)`
   * `SPK_VOLATILITY_HIGH`: Fires when $\hat{\sigma}_t > \theta_{\sigma}$ (adverse selection warning).
   * `SPK_INV_LONG_WARN` / `SPK_INV_SHORT_WARN`: Fires when $|q_t| > 0.5 Q_{\max}$ (**inventory_enabled: true**).
   * `SPK_INV_MAX_LONG` / `SPK_INV_MAX_SHORT`: Fires when $|q_t| \ge 0.85 Q_{\max}$.
   * Open-order flags (via dual-rail / dedicated bits as packed in the 16-ch map): `has_open_bid` / `has_open_ask`. `# TODO: encode_open_order_spikes(...)`

*Practical Example:* When a large market buy order sweeps the Best Ask, the parser emits `TRADE (BUY)`. In a single clock cycle:
* `SPK_TRADE_BUY` fires (`1`).
* Because Ask volume dropped sharply, $\text{OBI}_t$ becomes strongly positive $\rightarrow$ `SPK_OBI_POS` fires (`1`).
* $\text{OFI}_t$ spikes upward $\rightarrow$ `SPK_OFI_STRONG_POS` fires (`1`).
* If the agent already holds maximum long inventory, `SPK_INV_MAX_LONG` is also `1`, inhibiting further buying in the SNN hidden layer.

### 3.4 Proposed Reference SNN Architecture
*Note: The following layer dimensions represent a validated reference baseline sized to fit comfortably within entry-to-mid-range academic FPGAs (e.g., Xilinx Artix-7 35T/100T or Intel Cyclone V) while meeting single-digit cycle latency targets. Dimensions are parameterized in SystemVerilog (`localparam`) and can be scaled.*

* **Topology:** Fully Connected Feedforward + Lateral Inhibition (`16 -> 32 -> 16 -> 7`)
  * **Input Layer ($N_{\text{in}} = 16$):** 16 binary spike channels from the Hybrid Spike Encoder (market microstructure + inventory + open-order state).
  * **Hidden Layer 1 ($N_{h1} = 32$ LIF Neurons):** Fast time constant ($\beta_1 = 0.75$, $k_1 = 2$) to detect immediate sub-millisecond order-flow bursts and micro-price imbalances.
  * **Hidden Layer 2 ($N_{h2} = 16$ LIF Neurons):** Slower time constant ($\beta_2 = 0.9375$, $k_2 = 4$) acting as a temporal context integrator that tracks persistent pressure and inventory drift across consecutive ticks.
  * **Output Layer ($N_{\text{out}} = 7$ Action Neurons) — MM V1:**
    * `Neuron 0`: `HOLD` — leave resting quotes unchanged
    * `Neuron 1`: `QUOTE_BID` — post/keep limit buy at best bid (maker)
    * `Neuron 2`: `QUOTE_ASK` — post/keep limit sell at best ask (maker)
    * `Neuron 3`: `QUOTE_BOTH` — quote both sides
    * `Neuron 4`: `CANCEL_BID` — cancel resting bid
    * `Neuron 5`: `CANCEL_ASK` — cancel resting ask
    * `Neuron 6`: `CANCEL_ALL` — cancel all resting
    * *Reserved later:* `SKEW_LONG` / `SKEW_SHORT` (inventory price skew; bump $N_{\text{out}}$ + retrain)

### 3.5 Trading Policy and Output Interpretation
To prevent erratic order spamming ("chattering") when multiple output neurons approach threshold simultaneously:
1. **Winner-Takes-All (WTA) Arbitration:** If multiple action neurons spike on the same cycle, the neuron with the largest membrane potential excess $(V_i[n] - V_{\text{th}, i})$ wins. Priority tie-breaking favors safety (`CANCEL_ALL` > `CANCEL_BID`/`CANCEL_ASK` > `HOLD` > `QUOTE_BID`/`QUOTE_ASK` > `QUOTE_BOTH`).
2. **Confidence Margin:** An active quote/cancel spike is only accepted if $V_{\text{winner}}[n] - V_{\text{runner\_up}}[n] \ge \Delta V_{\text{margin}}$.
3. **Minimum Action Refractory Cooldown ($T_{\text{cooldown}}$):** After executing a `QUOTE_*` or `CANCEL_*` action, a hardware cooldown timer blocks identical actions for $N_{\text{cool}}$ clock cycles (or until the next LOB state change), ensuring stability and exchange rate-limit compliance.

### 3.6 SNN Training Methodology
Because the spike function $\Theta(V - V_{\text{th}})$ has a derivative of zero almost everywhere and $\infty$ at $V = V_{\text{th}}$, standard backpropagation fails.

1. **Surrogate Gradient Descent (Neftci et al., 2019):**
   During the backward pass in PyTorch/`snnTorch`, the Heaviside step function is replaced with a smooth surrogate derivative such as the **ArcTan** or **Fast Sigmoid** gradient:
   $$\frac{\partial S}{\partial V} \approx \frac{1}{\pi (1 + (\pi (V - V_{\text{th}}))^2)}$$
   This enables end-to-end Backpropagation Through Time (BPTT) on unrolled tick sequences.

2. **Two-Stage Training Strategy (Recommended Practical Workflow):**
   * **Stage A – Supervised Imitation / Policy Distillation (MM):** Generate oracle labels among MM actions (`HOLD`, `QUOTE_*`, `CANCEL_*`) on historical L2 using a look-ahead **maker** profitability solver: expected spread capture + rebates − adverse mid move after fill − inventory penalty $-\lambda q_t^2$ − message penalty. Do **not** label pure mid-direction BUY/SELL. Train via weighted Cross-Entropy on output membranes/spike counts.  
     `# TODO: build_mm_oracle_labels(...)` · `# TODO: simulate_maker_fill(...)` · `# TODO: score_mm_action(...)`
   * **Stage B – Hardware-Aware Fine-Tuning & RL Validation:** Quantize weights (`Q4.12`), clamp decay factors to $1 - 2^{-k}$, and fine-tune using **Proximal Policy Optimization (PPO)** or **Evolutionary Strategies (CMA-ES)** directly inside the C++/Python matching engine simulator using a risk-adjusted reward function:
     $$R_t = \Delta \text{PnL}_{\text{realized}, t} + \Delta \text{PnL}_{\text{unrealized}, t} - c_{\text{fee}} |\Delta q_t| - \lambda_{\text{inv}} q_t^2 - \lambda_{\text{churn}} \mathbb{I}(\text{cancel}_t)$$
   * **Why Prediction Accuracy $\ne$ Trading Profitability:** A classifier with 65% mid-price direction accuracy can still lose money consistently if its profitable predictions occur when the spread is wide (unprofitable to cross) while its errors occur during adverse-selection sweeps. Evaluating policies inside an execution simulator with queue priority and fees is mandatory.

---

## 4. PC Environment – Software Development & Research Pipeline

### 4.1 Software Stack Architecture
* **Mandatory Core:**
  * **Python 3.10+:** Primary orchestration, data pipeline, and model export language.
  * **PyTorch 2.x & `snnTorch`:** SNN construction, LIF dynamics simulation, and surrogate gradient training.
  * **NumPy & Pandas:** Vectorized LOB reconstruction and feature computation.
  * **C++17/20 (with `asio` / raw POSIX sockets):** High-throughput, low-jitter Exchange & Matching Engine Simulator for deterministic packet replay to the FPGA.
* **Optional / Analytical:**
  * **Matplotlib / Plotly:** Visualizing spike rasters, membrane potentials, equity curves, and latency histograms.
  * **Jupyter Notebooks:** Exploratory microstructure research and hyperparameter sweeps.

### 4.2 Historical Market Data Sources & Processing
* **Data Formats:**
  * *Tick-by-Tick Trades:* `[timestamp_us, price, quantity, is_buyer_maker]`
  * *Level 2 Order Book Diffs & Snapshots:* `[timestamp_us, first_update_id, final_update_id, bids[[price, qty]...], asks[[price, qty]...]]`
* **Public Educational Data Sources:**
  * **Binance Vision (`data.binance.vision`):** Free historical tick-level trades (`aggTrades`) and L2 depth snapshots/updates for liquid pairs (e.g., `BTCUSDT`, `ETHUSDT`).
  * **FI-2010 Dataset (Ntakaris et al., 2018):** Benchmark normalized LOB dataset from Nasdaq Nordic widely used in academic HFT machine learning papers.
* **Historical Replay vs. Live Market Data:** Historical replay enforces strict causality by feeding recorded timestamps to the FPGA; in the laboratory simulator, replay speed can be throttled (for UART debugging) or accelerated to stress-test maximum FPGA throughput (packets/second).

### 4.3 Market Data Processing & Spike Generation (Python Example)

```python
import numpy as np
import pandas as pd

def compute_microstructure_features(df: pd.DataFrame, max_inv: float = 10.0) -> np.ndarray:
    """
    Computes hardware-aligned microstructure features from reconstructed L1/L2 LOB events.
    All features are normalized to [-1.0, 1.0] to match FPGA Q1.15 fixed-point scaling.
    """
    bid_p = df["best_bid_price"].to_numpy(dtype=np.float64)
    ask_p = df["best_ask_price"].to_numpy(dtype=np.float64)
    bid_v = df["best_bid_vol"].to_numpy(dtype=np.float64)
    ask_v = df["best_ask_vol"].to_numpy(dtype=np.float64)

    # 1. Spread & Mid-Price
    spread = ask_p - bid_p
    mid_price = 0.5 * (ask_p + bid_p)
    delta_mid = np.diff(mid_price, prepend=mid_price[0])

    # 2. Order Book Imbalance (OBI) in [-1, 1]
    denom = np.maximum(bid_v + ask_v, 1e-8)
    obi = (bid_v - ask_v) / denom

    # 3. Order Flow Imbalance (OFI - Cont et al.)
    prev_bid_p = np.roll(bid_p, 1); prev_bid_p[0] = bid_p[0]
    prev_ask_p = np.roll(ask_p, 1); prev_ask_p[0] = ask_p[0]
    prev_bid_v = np.roll(bid_v, 1); prev_bid_v[0] = bid_v[0]
    prev_ask_v = np.roll(ask_v, 1); prev_ask_v[0] = ask_v[0]

    delta_w = np.where(bid_p > prev_bid_p, bid_v,
              np.where(bid_p == prev_bid_p, bid_v - prev_bid_v, -prev_bid_v))
    delta_v = np.where(ask_p > prev_ask_p, -prev_ask_v,
              np.where(ask_p == prev_ask_p, ask_v - prev_ask_v, ask_v))
    ofi = delta_w - delta_v

    # Hardware-aligned clipping and scaling
    ofi_norm = np.clip(ofi / np.percentile(np.abs(ofi) + 1e-8, 99), -1.0, 1.0)
    spread_norm = np.clip(spread / (np.median(spread) * 4.0 + 1e-8), 0.0, 1.0)
    dmid_norm = np.clip(delta_mid / (np.std(delta_mid) * 3.0 + 1e-8), -1.0, 1.0)

    # 4. Simulated Inventory Channel (populated during closed-loop rollout)
    inventory = df.get("inventory", pd.Series(np.zeros(len(df)))).to_numpy()
    inv_norm = np.clip(inventory / max_inv, -1.0, 1.0)

    features = np.stack([obi, ofi_norm, spread_norm, dmid_norm, inv_norm], axis=-1)
    return features.astype(np.float32)

def encode_to_hardware_spikes(features: np.ndarray, thresholds: dict) -> np.ndarray:
    """
    Replicates the exact combinatorial spike encoder implemented in FPGA RTL.
    Input: [T, 5] normalized features -> Output: [T, 10] binary spikes {0, 1}.
    """
    obi, ofi, spread, dmid, inv = features.T
    spikes = np.zeros((len(features), 10), dtype=np.uint8)

    spikes[:, 0] = (obi > thresholds["obi"]).astype(np.uint8)
    spikes[:, 1] = (obi < -thresholds["obi"]).astype(np.uint8)
    spikes[:, 2] = (ofi > thresholds["ofi"]).astype(np.uint8)
    spikes[:, 3] = (ofi < -thresholds["ofi"]).astype(np.uint8)
    spikes[:, 4] = (spread < thresholds["spread_tight"]).astype(np.uint8)
    spikes[:, 5] = (dmid > thresholds["dmid"]).astype(np.uint8)
    spikes[:, 6] = (dmid < -thresholds["dmid"]).astype(np.uint8)
    spikes[:, 7] = (inv > 0.5).astype(np.uint8)
    spikes[:, 8] = (inv < -0.5).astype(np.uint8)
    spikes[:, 9] = (np.abs(inv) >= 0.85).astype(np.uint8)
    return spikes
```

### 4.4 SNN Development and Training Workflow (`snnTorch` Example)

```python
import torch
import torch.nn as nn
import snntorch as snn
from snntorch import surrogate

class HardwareAlignedTradingSNN(nn.Module):
    """
    Spiking Neural Network designed for exact fixed-point RTL synthesis:
    - Zero biases (thresholds absorb bias terms)
    - Power-of-two compatible beta decay constants (beta = 1 - 2^-k)
    - Hard reset mechanism (reset_mechanism='zero')
    """
    def __init__(self, num_inputs: int = 16, hidden1: int = 32, hidden2: int = 16, num_actions: int = 7):  # MM V1; +2 later for SKEW_*
        super().__init__()
        spike_grad = surrogate.atan(alpha=2.0)

        # Hardware-friendly decay rates: 1 - 2^-2 = 0.75, 1 - 2^-4 = 0.9375
        beta1 = 0.75
        beta2 = 0.9375
        beta_out = 0.75

        self.fc1 = nn.Linear(num_inputs, hidden1, bias=False)
        self.lif1 = snn.Leaky(beta=beta1, threshold=1.0, spike_grad=spike_grad, reset_mechanism="zero")

        self.fc2 = nn.Linear(hidden1, hidden2, bias=False)
        self.lif2 = snn.Leaky(beta=beta2, threshold=1.0, spike_grad=spike_grad, reset_mechanism="zero")

        self.fc3 = nn.Linear(hidden2, num_actions, bias=False)
        self.lif3 = snn.Leaky(beta=beta_out, threshold=1.0, spike_grad=spike_grad, reset_mechanism="zero")

    def forward(self, spike_seq: torch.Tensor):
        """
        spike_seq shape: [Time_Steps, Batch_Size, num_inputs]
        """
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
```

### 4.5 Model Quantization and Hardware Export
After training, weights are quantized from 32-bit IEEE-754 floating-point (`FP32`) to **16-bit signed fixed-point (`Q4.12`)**:
* **Format:** 1 sign bit, 3 integer bits, 12 fractional bits. Range: $[-8.0, +7.99975]$, resolution: $2^{-12} \approx 2.44 \times 10^{-4}$.
* **Threshold Scaling:** Since $V_{\text{th}} = 1.0$ in Python, the hardware threshold integer is $V_{\text{th, hw}} = 1.0 \times 2^{12} = 4096$ (`16'sh1000`).

```python
import os
import torch
import numpy as np

def export_snn_to_mem(model: nn.Module, output_dir: str, frac_bits: int = 12):
    """
    Quantizes SNN weights to signed Q4.12 fixed-point and exports Verilog $readmemh files.
    """
    os.makedirs(output_dir, exist_ok=True)
    scale = 1 << frac_bits
    min_val, max_val = -(1 << 15), (1 << 15) - 1

    layers = [("fc1", model.fc1), ("fc2", model.fc2), ("fc3", model.fc3)]
    for name, layer in layers:
        w_float = layer.weight.detach().cpu().numpy()  # Shape: [out_features, in_features]
        w_fixed = np.clip(np.round(w_float * scale), min_val, max_val).astype(np.int16)

        filepath = os.path.join(output_dir, f"{name}_weights.mem")
        with open(filepath, "w") as f:
            f.write(f"// Quantized Q4.12 weights for {name} | Shape: {w_fixed.shape}\n")
            for row in w_fixed:
                hex_vals = [f"{(int(val) & 0xFFFF):04x}" for val in row]
                f.write(" ".join(hex_vals) + "\n")
        print(f"Exported {filepath}: shape={w_fixed.shape}, min={w_fixed.min()}, max={w_fixed.max()}")
```

---

## 5. FPGA Environment – Hardware Execution Engine

### 5.1 FPGA Architectural Building Blocks for Low-Latency Trading
* **Look-Up Tables (LUTs):** Implement combinatorial boolean functions, small synaptic adder trees, spike encoders, and risk rule comparators in sub-nanosecond propagation delays.
* **Flip-Flops (FFs):** Store synchronous pipeline registers, Top-of-Book prices/volumes, neuron membrane potentials ($V[n]$), and inventory counters with deterministic 1-cycle access.
* **Block RAM (BRAM):** Dual-port on-chip SRAM blocks (typically 18 Kb or 36 Kb each) used for deeper LOB price-level tables, synaptic weight storage in time-multiplexed architectures, and packet TX/RX FIFOs.
* **DSP Slices (e.g., Xilinx DSP48E1/E2):** Dedicated hardware multiply-accumulate units reserved strictly for micro-price scaling or feature normalization where bit-shifting is insufficient.
* **Clock Domains & CDC:** A single primary trading clock domain (`clk_core`, e.g., 100 MHz to 250 MHz) governs the entire `Parser -> LOB -> Features -> SNN -> Risk -> OrderGen` critical path. Asynchronous Ethernet MAC RX/TX clocks cross into `clk_core` via dual-clock asynchronous FIFOs (Gray-code pointers) to prevent metastability.

### 5.2 FPGA Development & Verification Toolchain
* **AMD/Xilinx Vivado Design Suite:** Primary synthesis, Place & Route (PnR), static timing analysis (STA), and Integrated Logic Analyzer (ILA) tool for Xilinx Artix-7, Kintex-7, Zynq-7000, or Zynq UltraScale+ boards.
* **Intel Quartus Prime:** Equivalent synthesis/PnR toolchain for Intel/Altera Cyclone V or Arria 10 academic boards.
* **Verilator (Open-Source Cycle-Accurate Simulator):** Compiles synthesizable SystemVerilog directly into multi-threaded C++ executables, enabling rapid regression testing of millions of historical market ticks at speeds 100x faster than event-driven HDL simulators.
* **ModelSim / QuestaSim / Vivado XSim:** Waveform-level timing and signal debugging for individual RTL modules.

### 5.3 Modular SystemVerilog RTL Hierarchy

```
hardware/
├── rtl/
│   ├── top.sv                 # Top-level pinout, clock/reset management, CDC FIFOs
│   ├── market_data_rx.sv      # Physical/MAC byte stream receiver (AXI4-Stream)
│   ├── packet_parser.sv       # Wire-speed binary market message decoder FSM
│   ├── lob_tracker.sv         # Register-based Top-of-Book & sliding-window LOB
│   ├── feature_extractor.sv   # Fixed-point OBI, OFI, spread, micro-price calculator
│   ├── spike_encoder.sv       # Combinatorial Event + Dual-Rail Threshold spike generator
│   ├── snn_core.sv            # Top-level multi-layer SNN pipeline controller
│   ├── lif_neuron.sv          # Parameterized fixed-point LIF neuron cell
│   ├── synapse_array.sv       # Parallel spike-gated synaptic adder tree
│   ├── inventory_tracker.sv   # Real-time signed position, open orders, and PnL tracker
│   ├── risk_controller.sv     # Independent hardwired pre-trade risk & rate limiter
│   ├── order_manager.sv       # Action policy decoder (WTA), Order ID & price selector
│   ├── order_tx.sv            # Binary order packet serializer & TX MAC/UART driver
│   └── kill_switch.sv         # Hardware debounced emergency kill-switch override
├── testbench/                 # Self-checking SystemVerilog & Verilator C++ testbenches
├── constraints/               # XDC / SDC pin assignments & clock period constraints
├── simulation/                # Waveform configs & test vector .mem files
└── ip/                        # Vendor Clocking Wizard, Async FIFOs, Ethernet MAC IPs
```

### 5.4 LOB Tracker Hardware Design
The `lob_tracker.sv` module updates market state on the exact clock cycle `msg_valid` is asserted by `packet_parser.sv`:
* **Top-of-Book Registers:** `best_bid_price [31:0]`, `best_bid_vol [31:0]`, `best_ask_price [31:0]`, `best_ask_vol [31:0]`.
* **Previous-Tick Registers:** Latched simultaneously on each update to allow combinatorial computation of Order Flow Imbalance ($\text{OFI}_t$) and Mid-Price Delta ($\Delta M_t$) in the immediately following pipeline stage.
* **Reduced-Depth Array:** An 8-level register array (`bid_levels[0:7]`, `ask_levels[0:7]`) indexed relative to `best_bid_price` and `best_ask_price` tracks near-touch liquidity depth without requiring external DRAM.

### 5.5 SNN Hardware Core & Execution Architectures
When mapping the SNN onto FPGA silicon, two primary scheduling strategies exist:
1. **Fully Parallel / Pipelined Execution (Selected for Reference Architecture):**
   * Every neuron in a layer is instantiated physically in parallel (`generate for`).
   * All synaptic accumulations for a layer execute simultaneously in 1–2 clock cycles using spike-gated adder trees.
   * **Latency:** Constant $O(L)$ cycles where $L = 3$ layers ($\approx 4\text{–}6$ clock cycles total).
   * **Resource Trade-off:** Uses more LUTs/FFs (~2,500–4,500 LUTs for `16->32->16->7` MM V1), which easily fits inside even small entry-level FPGAs while achieving deterministic nanosecond-scale inference.
2. **Time-Multiplexed Execution:**
   * Reuses a small bank of physical LIF units across multiple clock cycles, reading weights sequentially from BRAM.
   * **Resource Trade-off:** Scales to thousands of neurons on small FPGAs, but increases latency linearly with neuron count ($O(N)$ cycles).

#### Synthesizable SystemVerilog: Fixed-Point LIF Neuron (`lif_neuron.sv`)

```systemverilog
`timescale 1ns / 1ps

module lif_neuron #(
    parameter int WIDTH       = 16,           // Q4.12 signed fixed-point width
    parameter int LEAK_SHIFT  = 2,            // beta = 1 - 2^(-LEAK_SHIFT); 2 => 0.75
    parameter logic signed [WIDTH-1:0] V_TH    = 16'sh1000, // Threshold = 1.0 in Q4.12
    parameter logic signed [WIDTH-1:0] V_RESET = 16'sh0000, // Hard reset = 0.0
    parameter int REFRAC_CYCLES = 2           // Minimum cycles between spikes
)(
    input  logic                    clk,
    input  logic                    rst_n,
    input  logic                    step_en,      // Asserted when new input step arrives
    input  logic signed [WIDTH-1:0] syn_current,  // Accumulated synaptic input I[n]
    output logic                    spike_out,    // Output binary spike S[n]
    output logic signed [WIDTH-1:0] v_mem_debug   // Exposed for WTA arbitration & monitoring
);

    logic signed [WIDTH-1:0] v_mem;
    logic signed [WIDTH:0]   v_leaked;     // Extra bit to prevent overflow before saturation
    logic signed [WIDTH:0]   v_next_raw;
    logic signed [WIDTH-1:0] v_next_sat;
    logic [3:0]              refrac_cnt;

    localparam logic signed [WIDTH-1:0] MAX_POS = {1'b0, {(WIDTH-1){1'b1}}};
    localparam logic signed [WIDTH-1:0] MAX_NEG = {1'b1, {(WIDTH-1){1'b0}}};

    // Combinatorial membrane leakage & synaptic integration
    always_comb begin
        // V_leaked = V[n-1] - (V[n-1] >>> LEAK_SHIFT)
        v_leaked   = $signed({v_mem[WIDTH-1], v_mem}) - $signed({v_mem[WIDTH-1], (v_mem >>> LEAK_SHIFT)});
        v_next_raw = v_leaked + $signed({syn_current[WIDTH-1], syn_current});

        // Signed saturation logic
        if (v_next_raw > $signed({1'b0, MAX_POS}))
            v_next_sat = MAX_POS;
        else if (v_next_raw < $signed({1'b1, MAX_NEG}))
            v_next_sat = MAX_NEG;
        else
            v_next_sat = v_next_raw[WIDTH-1:0];
    end

    // Synchronous state update, threshold check, and hard reset
    always_ff @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            v_mem      <= V_RESET;
            spike_out  <= 1'b0;
            refrac_cnt <= 4'd0;
        end else if (step_en) begin
            if (refrac_cnt != 4'd0) begin
                refrac_cnt <= refrac_cnt - 4'd1;
                spike_out  <= 1'b0;
                v_mem      <= V_RESET;
            end else if (v_next_sat >= V_TH) begin
                spike_out  <= 1'b1;
                v_mem      <= V_RESET;
                refrac_cnt <= REFRAC_CYCLES[3:0];
            end else begin
                spike_out  <= 1'b0;
                v_mem      <= v_next_sat;
            end
        end else begin
            spike_out <= 1'b0; // Single-cycle pulse output
        end
    end

    assign v_mem_debug = v_mem;

endmodule
```

#### Synthesizable SystemVerilog: Spike-Gated Synaptic Accumulator (`synapse_array.sv`)

```systemverilog
`timescale 1ns / 1ps

module synapse_array #(
    parameter int NUM_INPUTS = 16,
    parameter int WIDTH      = 16
)(
    input  logic [NUM_INPUTS-1:0]           spikes_in,
    input  logic signed [WIDTH-1:0]         weights [NUM_INPUTS],
    output logic signed [WIDTH-1:0]         current_out
);

    logic signed [WIDTH+4:0] sum_acc; // Guard bits for adder tree
    localparam logic signed [WIDTH-1:0] MAX_POS = {1'b0, {(WIDTH-1){1'b1}}};
    localparam logic signed [WIDTH-1:0] MAX_NEG = {1'b1, {(WIDTH-1){1'b0}}};

    // Multiplier-free conditional addition gated by binary input spikes
    always_comb begin
        sum_acc = '0;
        for (int i = 0; i < NUM_INPUTS; i++) begin
            if (spikes_in[i]) begin
                sum_acc = sum_acc + $signed({{5{weights[i][WIDTH-1]}}, weights[i]});
            end
        end

        // Saturate output current to WIDTH bits
        if (sum_acc > $signed({{5{1'b0}}, MAX_POS}))
            current_out = MAX_POS;
        else if (sum_acc < $signed({{5{1'b1}}, MAX_NEG}))
            current_out = MAX_NEG;
        else
            current_out = sum_acc[WIDTH-1:0];
    end

endmodule
```

### 5.6 Trading Decision Hardware & Action Encoding (Market Making V1)
The 7 output spikes (`spk_out[6:0]`) from the SNN core enter `order_manager.sv`, which maps them into a **4-bit** canonical action code (room for later `SKEW_*`):

| Action Code | Mnemonic | Trigger Condition | Execution Behavior |
| :--- | :--- | :--- | :--- |
| `4'h0` | `HOLD` | No active spike, `spk_out[0]`, or cooldown | Keep resting quotes / inventory unchanged. |
| `4'h1` | `QUOTE_BID` | `spk_out[1]` wins WTA | Post/keep maker limit buy at best bid (optional 1-tick improve). |
| `4'h2` | `QUOTE_ASK` | `spk_out[2]` wins WTA | Post/keep maker limit sell at best ask. |
| `4'h3` | `QUOTE_BOTH` | `spk_out[3]` wins WTA | Quote both sides (≤1 open bid + ≤1 open ask). |
| `4'h4` | `CANCEL_BID` | `spk_out[4]` wins WTA | Cancel resting bid only. |
| `4'h5` | `CANCEL_ASK` | `spk_out[5]` wins WTA | Cancel resting ask only. |
| `4'h6` | `CANCEL_ALL` | `spk_out[6]` wins WTA (safety priority) | Cancel all resting quotes. |
| `4'h7`/`4'h8` | `SKEW_*` | *reserved* | Inventory price skew — not in V1 train set. |

`# TODO: map_action_to_order_intents(...)` in `order_manager.sv`

### 5.7 Independent Hardware Risk Controller (`risk_controller.sv`)

```systemverilog
`timescale 1ns / 1ps

// Market-making risk gate — action_code per config/protocol.yaml (QUOTE_*/CANCEL_*/HOLD).
// TODO: risk_approve_mm_action(action_code, inventory, open_bid, open_ask, rate_state)
// TODO: inventory_allows_quote(side, inventory, max_inventory, block_fraction)
module risk_controller #(
    parameter int QTY_WIDTH      = 16,
    parameter int PRICE_WIDTH    = 32,
    parameter logic signed [QTY_WIDTH-1:0] MAX_INVENTORY = 16'sd100,
    parameter logic [QTY_WIDTH-1:0]        MAX_ORDER_QTY = 16'd10,
    parameter int MAX_OPEN_ORDERS = 2,       // MM V1: 1 bid + 1 ask
    parameter int RATE_LIMIT_MAX  = 20,      // Max quote posts per window
    parameter int RATE_WINDOW_CYC = 100_000  // Window duration in clock cycles (1ms @ 100MHz)
)(
    input  logic                          clk,
    input  logic                          rst_n,
    input  logic                          hw_kill_switch,   // Physical switch (1 = HALT → treat as CANCEL_ALL upstream)
    input  logic                          sw_trading_enable,// Control register (1 = RUN)

    // Proposed action from SNN Decision Engine (4-bit MM codes)
    input  logic                          action_valid,
    input  logic [3:0]                    action_code,      // 0=HOLD .. 6=CANCEL_ALL (see §5.6)
    input  logic [QTY_WIDTH-1:0]          proposed_qty,
    input  logic [PRICE_WIDTH-1:0]        proposed_price,
    input  logic                          has_open_bid,
    input  logic                          has_open_ask,

    // Real-time state from Inventory Tracker
    input  logic signed [QTY_WIDTH-1:0]   current_inventory,
    input  logic [3:0]                    open_order_count,

    // Validated output to Order TX Framer
    output logic                          approved_valid,
    output logic [3:0]                    approved_action,
    output logic [QTY_WIDTH-1:0]          approved_qty,
    output logic [PRICE_WIDTH-1:0]        approved_price,
    output logic [3:0]                    reject_reason_flags
);

    logic [31:0] window_timer;
    logic [7:0]  orders_in_window;
    logic        rate_limit_ok;
    logic        inv_limit_ok;
    logic        qty_limit_ok;
    logic        open_ord_ok;
    logic        is_cancel;
    logic        is_quote;

    assign is_cancel = (action_code == 4'h4) || (action_code == 4'h5) || (action_code == 4'h6);
    assign is_quote  = (action_code == 4'h1) || (action_code == 4'h2) || (action_code == 4'h3);

    // Sliding window rate limiter (quotes only; cancels bypass)
    always_ff @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            window_timer     <= 32'd0;
            orders_in_window <= 8'd0;
        end else begin
            if (window_timer >= RATE_WINDOW_CYC) begin
                window_timer     <= 32'd0;
                orders_in_window <= 8'd0;
            end else begin
                window_timer <= window_timer + 32'd1;
                if (approved_valid && is_quote)
                    orders_in_window <= orders_in_window + 8'd1;
            end
        end
    end

    // Combinatorial safety checks (Zero added pipeline latency)
    always_comb begin
        rate_limit_ok = is_cancel || (orders_in_window < RATE_LIMIT_MAX[7:0]);
        qty_limit_ok  = is_cancel || ((proposed_qty > 0) && (proposed_qty <= MAX_ORDER_QTY));
        open_ord_ok   = is_cancel || (open_order_count < MAX_OPEN_ORDERS[3:0]);

        // Inventory: block adding to the overloaded side; cancels always OK
        // TODO: inventory_allows_quote — refine with block_fraction from risk.yaml
        if (action_code == 4'h1 || action_code == 4'h3) // QUOTE_BID / BOTH implies bid
            inv_limit_ok = ((current_inventory + $signed({1'b0, proposed_qty})) <= MAX_INVENTORY);
        else if (action_code == 4'h2) // QUOTE_ASK
            inv_limit_ok = ((current_inventory - $signed({1'b0, proposed_qty})) >= -MAX_INVENTORY);
        else
            inv_limit_ok = 1'b1;

        reject_reason_flags = {~rate_limit_ok, ~open_ord_ok, ~qty_limit_ok, ~inv_limit_ok};
    end

    // Final gating authority
    always_ff @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            approved_valid  <= 1'b0;
            approved_action <= 4'h0;
            approved_qty    <= '0;
            approved_price  <= '0;
        end else if (hw_kill_switch || !sw_trading_enable) begin
            // Prefer forcing CANCEL_ALL at order_manager when kill asserts
            approved_valid  <= 1'b0;
            approved_action <= 4'h0;
        end else if (action_valid && (action_code != 4'h0)) begin
            if (is_cancel) begin
                // CANCEL_* bypasses position/rate limits to allow risk reduction
                approved_valid  <= 1'b1;
                approved_action <= action_code;
                approved_qty    <= '0;
                approved_price  <= '0;
            end else if (rate_limit_ok && qty_limit_ok && open_ord_ok && inv_limit_ok) begin
                approved_valid  <= 1'b1;
                approved_action <= action_code;
                approved_qty    <= proposed_qty;
                approved_price  <= proposed_price;
            end else begin
                approved_valid  <= 1'b0;
                approved_action <= 4'h0;
            end
        end else begin
            approved_valid <= 1'b0;
        end
    end

endmodule
```

### 5.8 Custom Binary Order Protocol (Laboratory Prototype)
Real exchanges utilize protocols such as **Nasdaq OUCH 5.0** (compact fixed-offset binary messages over SoupBinTCP) or **FIX 4.4/5.0** (ASCII tag-value pairs, rarely parsed in raw string form on FPGAs due to variable field lengths). For the laboratory simulator environment, a **24-byte fixed-width little-endian binary protocol** eliminates variable-length framing overhead:

**Incoming Market Event Packet (PC $\rightarrow$ FPGA, 24 Bytes):**
* `Bytes [0:1]`: Magic Header (`0x4D44` = `"MD"`)
* `Byte  [2]`: Message Type (`0x01`=Add, `0x02`=Modify, `0x03`=Cancel, `0x04`=Trade, `0x05`=ExecReport)
* `Byte  [3]`: Side (`0x01`=Bid/Buy, `0x02`=Ask/Sell)
* `Bytes [4:7]`: Sequence Number (`uint32`)
* `Bytes [8:11]`: Price in fixed-point integer ticks (`uint32`)
* `Bytes [12:15]`: Quantity in base lots (`uint32`)
* `Bytes [16:22]`: Hardware Timestamp / Reserved (`uint56`)
* `Byte  [23]`: XOR Checksum (`uint8`)

**Outgoing Trading Order Packet (FPGA $\rightarrow$ PC, 24 Bytes):**
* `Bytes [0:1]`: Magic Header (`0x4F52` = `"OR"`)
* `Byte  [2]`: Action Code MM V1 (`0x00`=HOLD, `0x01`=QUOTE_BID, `0x02`=QUOTE_ASK, `0x03`=QUOTE_BOTH, `0x04`=CANCEL_BID, `0x05`=CANCEL_ASK, `0x06`=CANCEL_ALL; `0x07`/`0x08`=SKEW_* reserved)
* `Byte  [3]`: Order Type (`0x01`=Limit, `0x02`=IOC/Marketable)
* `Bytes [4:7]`: FPGA Monotonic Order ID (`uint32`)
* `Bytes [8:11]`: Limit Price (`uint32`)
* `Bytes [12:15]`: Order Quantity (`uint32`)
* `Bytes [16:19]`: Internal FPGA Tick-to-Trade Cycle Count (`uint32`, for live latency telemetry!)
* `Bytes [20:22]`: Risk Status & Reserved
* `Byte  [23]`: XOR Checksum (`uint8`)

### 5.9 Non-Intrusive Hardware Monitoring
All debugging interfaces tap read-only copies of internal registers so they add **zero combinatorial load** to the critical trading path:
* **Onboard LEDs:** `LED[0]` = Heartbeat (`clk_core` alive), `LED[1]` = Kill-Switch Active, `LED[2]` = Long Position ($q > 0$), `LED[3]` = Short Position ($q < 0$), `LED[4]` = Order TX Pulse (stretched 50 ms).
* **7-Segment Display:** Multiplexed hex display showing total executed orders or live internal Tick-to-Trade latency in clock cycles.
* **Integrated Logic Analyzer (ILA):** Captures multi-hundred-cycle waveform snapshots of `packet_parser`, `snn_core` spikes, and `risk_controller` signals directly over JTAG.
* **AXI4-Lite Control/Status Registers (for Zynq SoC boards):** Allows a non-critical ARM core or UART bridge to configure `MAX_INVENTORY` and read cumulative counters without touching the real-time execution pipeline.

---

## 6. PC–FPGA Communication and Exchange Simulator

### 6.1 C++ Exchange & Matching Engine Simulator
The PC hosts a multi-threaded C++17 simulator (`software/exchange_simulator/`) comprising three decoupled components:
1. **Market Replay Feeder:** Reads binary-encoded historical L2/L3 ticks and transmits UDP datagrams (or UART frames) to the FPGA at configurable replay rates (from 100 msg/s for visual inspection up to >500,000 msg/s for throughput stress testing).
2. **Simulated Matching Engine:** Maintains the live reference order book. When an order packet arrives from the FPGA:
   * *Aggressive Orders (Buy Price $\ge$ Best Ask or Sell Price $\le$ Best Bid):* Filled immediately against available book liquidity, modeling partial fills and multi-level slippage if order size exceeds Top-of-Book volume.
   * *Passive Limit Orders (Buy Price $<$ Best Ask or Sell Price $>$ Best Bid):* Inserted into a simulated FIFO queue at that price level. Subsequent historical trades at or through that price decrement the queue ahead of the FPGA's order before generating a fill.
   * *Execution Reports:* Sends a `0x05` (`ExecReport`) packet back to the FPGA upon fill so the FPGA's `inventory_tracker.sv` updates its hardware position $q_t$ and decrements `open_order_count`.
3. **Accounting & Telemetry Logger:** Records every market tick, FPGA order, fill price, maker/taker fee (e.g., -0.01% maker rebate / +0.04% taker fee), realized/unrealized PnL, and the embedded `Tick-to-Trade Cycle Count` returned inside every FPGA order header.

### 6.2 Communication Interface Comparison

| Interface | Round-Trip Latency (Host $\leftrightarrow$ FPGA) | Bandwidth | RTL Complexity | Academic Board Availability | Verdict |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **UART (3 Mbps)** | ~80–150 $\mu$s per 24B packet | ~300 KB/s | **Trivial** (~100 LUTs) | **100% of boards** (USB-UART) | **Phase 1–8 Bring-Up** |
| **1GbE Raw UDP** | ~2–5 $\mu$s (PHY + MAC + OS bypass) | 1,000 Mbps | **Moderate** (~1,500 LUTs) | High (Arty A7, Nexys, ZedBoard) | **Primary Target** |
| **10GbE SFP+ UDP** | ~0.5–1.2 $\mu$s | 10,000 Mbps | High (10G PCS/PMA IP) | High-end boards (Kintex/ZCU102) | Production HFT grade |
| **PCIe Gen3 x4/x8** | ~0.8–2.0 $\mu$s (DMA) | 32–64 Gbps | Very High (XDMA/AXI-MM) | PCIe-equipped cards | Complex host driver setup |
| **Ethernet TCP** | ~15–100+ $\mu$s (Kernel/TOE jitter) | 1–10 Gbps | Very High (Full TOE needed) | Same as Ethernet | Unsuitable without TOE |

### 6.3 End-to-End Closed-Loop Sequence Diagram

```
PC (C++ Exchange Sim)                                  FPGA (Autonomous SNN Trader)
         |                                                          |
         |--- (1) Market Event Packet (24B UDP/UART) -------------->| [Stage 1: RX & Parser]
         |                                                          |-- (2) Parse Add/Cancel/Trade
         |                                                          |-- (3) Update LOB Registers
         |                                                          |-- (4) Compute OBI, OFI, Spread
         |                                                          |-- (5) Encode Market + Inv Spikes
         |                                                          |-- (6) SNN LIF Inference (3 Layers)
         |                                                          |-- (7) WTA Action Policy Decode
         |                                                          |-- (8) Hardware Risk Check & Gate
         |                                                          |-- (9) Build 24B Order Frame
         |<-- (10) Outgoing Order Packet (24B UDP/UART) ------------| [Stage 6: Order TX]
         |                                                          |
  [Matching Engine]                                                 |
  - Match vs LOB                                                    |
  - Apply Fees/Slippage                                             |
  - Update Sim PnL                                                  |
         |                                                          |
         |--- (11) Execution Report (Fill Confirmation) ----------->| [Inventory Tracker]
         |                                                          |-- (12) Update q_t & Open Orders
```

---

## 7. Tick-to-Trade Latency Optimization

### 7.1 Latency Breakdown & Measurement Definitions
**Internal FPGA Tick-to-Trade Latency ($L_{\text{internal}}$)** is defined as the exact elapsed time between the arrival of the final valid byte (`tlast`) of an incoming market data packet at the parser input and the assertion of the first valid byte (`tvalid`) of the resulting outgoing order packet at the TX MAC/UART interface:
$$L_{\text{internal}} \text{ [ns]} = N_{\text{cycles}} \times T_{\text{clk}} = \frac{N_{\text{cycles}}}{f_{\text{clk}} \text{ [GHz]}}$$
*Note: Specific nanosecond figures depend on the target FPGA speed grade and achieved post-Place-and-Route clock frequency ($f_{\text{clk}}$) and must only be reported after Static Timing Analysis (STA) and hardware cycle-counter verification.*

The total internal pipeline decomposes into deterministic stages:
$$N_{\text{total}} = N_{\text{parse}} + N_{\text{LOB}} + N_{\text{feat}} + N_{\text{enc}} + N_{\text{SNN}} + N_{\text{risk}} + N_{\text{tx\_frame}}$$
* **End-to-End Laboratory Latency ($L_{\text{E2E}}$):** Includes $L_{\text{internal}}$ plus Ethernet PHY serialization/deserialization delays, RJ45 magnetics, switch/NIC latency, and PC kernel/DPDK socket overhead.

### 7.2 Hardware Optimization Techniques
1. **Zero-Stall Streaming Pipeline:** Every module accepts 1 event per clock cycle without backpressure (`tready` permanently high in the core pipeline).
2. **Register-Based State Storage:** Keeping Top-of-Book prices, neuron potentials, and inventory in Flip-Flops eliminates multi-cycle BRAM read/write hazards.
3. **Multiplier-Free Arithmetic:** Replacing floating-point operations with `Q4.12` fixed-point integers, bit-shift leakage ($V - (V \ggg k)$), and binary-spike conditional adders keeps critical combinatorial paths shallow, enabling higher $f_{\text{clk}}$ closure.
4. **Parallel Risk Evaluation:** Risk checks execute combinatorially in parallel with Order ID assignment, adding **0 cycles** of latency overhead.
5. **Latency vs. Throughput:** Pipelining increases *throughput* (packets/sec) while maintaining constant *latency* (cycles/packet). Over-pipelining trivial combinatorial logic adds unnecessary register delays; pipeline registers are inserted strictly where needed to meet setup timing at $f_{\text{clk}}$.

---

## 8. Verification and Testing Strategy

A multi-tier verification methodology ensures bit-exact equivalence between the Python SNN research model and the synthesized FPGA bitstream:

1. **Tier 1 – Python Golden Reference Model:** Executes the quantized integer (`int16`) SNN and fixed-point feature pipeline on a 100,000-tick test dataset, dumping cycle-by-cycle golden vectors (`inputs.mem`, `expected_spikes.mem`, `expected_actions.mem`).
2. **Tier 2 – Unit-Level SystemVerilog Testbenches:** Dedicated self-checking testbenches for `packet_parser`, `lob_tracker`, `feature_extractor`, `lif_neuron`, `snn_core`, and `risk_controller`.
3. **Tier 3 – Full-Pipeline Verilator Co-Simulation:** Replays the entire 100,000-tick golden vector file through the compiled RTL and asserts `100.0%` bit-exact match on SNN spikes and action codes.
4. **Tier 4 – Corner-Case & Adversarial Fault Injection:**
   * *Market Edge Cases:* Zero volume on Best Bid/Ask (division-by-zero protection in OBI), crossed/locked book ($P_b \ge P_a$), sudden 100-tick price gap, corrupted packet checksum (`bad_crc` dropped silently without state corruption).
   * *Neural & Risk Edge Cases:* Simultaneous firing of all 7 MM output neurons (WTA resolution test), reaching $+Q_{\max}$ and $-Q_{\max}$ (verifying `QUOTE_BID` blocked while `QUOTE_ASK` / `CANCEL_*` remain permitted), triggering `RATE_LIMIT_MAX` on quotes, and asserting `hw_kill_switch` → `CANCEL_ALL` mid-packet transmission.
5. **Tier 5 – Hardware-in-the-Loop (HIL) Verification:** Running the physical FPGA connected to the C++ Exchange Simulator while capturing internal cycle timestamps via Vivado ILA to confirm deterministic cycle counts under sustained packet bursts.

---

## 9. Trading & Hardware Performance Evaluation

### 9.1 Hardware Resource & Timing Metrics (Post-Place-and-Route)
Reported directly from Vivado/Quartus utilization and timing reports:
* **Logic & Memory Utilization:** Total LUTs, Flip-Flops (FFs), Block RAM tiles (BRAM), and DSP slices used (absolute count and % of target device).
* **Timing Closure:** Maximum achieved clock frequency ($f_{\max}$ in MHz) and Worst Negative Slack (WNS $\ge 0$ ns).
* **Latency & Throughput:** Internal Tick-to-Trade latency (min/mean/max clock cycles and nanoseconds) and sustained peak throughput (million market updates/second).
* **Power Efficiency:** Estimated dynamic + static on-chip power (mW) and energy per processed market tick ($\text{nJ/tick} = P_{\text{dynamic}} \times L_{\text{internal}}$).

### 9.2 Quantitative Trading Metrics (Simulated Replay)
Evaluated strictly out-of-sample with realistic transaction fees, latency penalties, and queue modeling:
* **Profitability:** Gross PnL, Net PnL (after fees/rebates), and Profit Factor ($\sum \text{Gross Wins} / |\sum \text{Gross Losses}|$).
* **Risk-Adjusted Return:** Annualized/intraday Sharpe Ratio, Sortino Ratio, and Maximum Intraday Drawdown (MDD).
* **Execution Quality:** Fill rate (%), Maker-to-Taker fill ratio, average realized slippage (ticks), inventory turnover, and time-weighted average absolute inventory exposure ($\frac{1}{T}\sum |q_t|$).
* *Disclaimer:* Simulated historical replay results do not account for market impact (how real market participants react to the FPGA's orders) and must be clearly distinguished from live production exchange performance.

---

## 10. Incremental Development Roadmap

| Phase | Title | Objectives & Implementation | Deliverables & Verification Criteria |
| :--- | :--- | :--- | :--- |
| **1** | **PC Market Replay & Matching Engine** | Build Python LOB reconstructor and C++ exchange simulator with fee/slippage accounting. | Working C++ simulator capable of replaying L2 data over UDP/UART and logging PnL. |
| **2** | **SNN Software Model & Quantization (MM)** | Train `16->32->16->7` LIF SNN on **MM oracle labels** (spread PnL); quantize to `Q4.12` `.mem`. | Outperforms quote-always / hold-always baselines on maker PnL (fees + queue); `# TODO: build_mm_oracle_labels`. |
| **3** | **Single Hardware LIF Neuron** | Implement `lif_neuron.sv` with shift-based leakage and hard reset. | SystemVerilog testbench passing bit-exact comparison against Python single-neuron trace. |
| **4** | **Multi-Neuron SNN Core** | Build `synapse_array.sv` and `snn_core.sv` loading `.mem` weights. | Full 3-layer RTL SNN matching Python golden spike outputs across 10,000 test ticks. |
| **5** | **FPGA LOB & Feature Extractor** | Implement `packet_parser.sv`, `lob_tracker.sv`, `feature_extractor.sv`, and `spike_encoder.sv`. | Verified OBI, OFI, spread, and spike generation against Python feature pipeline. |
| **6** | **Autonomous Decision Engine (MM)** | Connect `spike_encoder` $\rightarrow$ `snn_core` $\rightarrow$ `order_manager` (WTA MM decoder). | RTL sim emitting valid `QUOTE_*` / `CANCEL_*` / `HOLD` codes; maker quotes at best bid/ask. |
| **7** | **Hardware Risk Controller** | Implement `inventory_tracker.sv`, `risk_controller.sv`, and debounced `kill_switch.sv`. | 100% pass rate on fault-injection tests (inventory cap, rate limit, kill-switch override). |
| **8** | **Order Generation & TX Link** | Implement `order_tx.sv` and UART/Ethernet UDP loopback with PC simulator. | FPGA successfully transmitting valid 24-byte binary order frames to PC receiver. |
| **9** | **Closed-Loop HIL Integration** | Connect live C++ Exchange Simulator $\leftrightarrow$ physical FPGA board in closed execution loop. | Continuous autonomous multi-hour replay run with live execution reports and inventory updates. |
| **10** | **Optimization & Benchmarking** | Close timing at maximum $f_{\text{clk}}$, measure cycle-accurate Tick-to-Trade latency, publish report. | Final post-PnR hardware utilization table, ILA latency captures, and out-of-sample PnL report. |

---

## 11. Complete Repository Structure

```text
autonomous-fpga-trader/
├── README.md                      # Quick-start build, simulation, and flashing instructions
├── PROJECT_DOCUMENTATION.md       # Master technical specification (this document)
│
├── software/
│   ├── data/                      # Raw market data downloaders (Binance Vision / LOBSTER parsers)
│   ├── market_replay/             # High-precision historical event timestamp scheduler
│   ├── exchange_simulator/        # C++ UDP/UART network server & session manager
│   ├── matching_engine/           # C++ price-time priority matching & queue position simulator
│   ├── lob/                       # Reference Python/C++ L2/L3 order book reconstruction
│   ├── features/                  # Fixed-point-aligned microstructure feature extractors
│   ├── snn/                       # snnTorch LIF network definitions & surrogate gradient modules
│   ├── training/                  # Supervised distillation & RL fine-tuning training scripts
│   ├── backtesting/               # Event-driven Python strategy backtester & fee models
│   ├── model_export/              # Q4.12 weight quantizer & Verilog .mem generator
│   ├── communication/             # Python/C++ binary packet serialization & checksum helpers
│   └── visualization/             # Spike raster plots, membrane traces, and PnL dashboards
│
├── hardware/
│   ├── rtl/                       # Synthesizable SystemVerilog source modules (.sv)
│   ├── testbench/                 # Self-checking SystemVerilog & Verilator C++ testbenches
│   ├── constraints/               # Board-specific pinout & timing constraint files (.xdc / .sdc)
│   ├── simulation/                # Simulator scripts (Verilator Makefile, Vivado XSim Tcl)
│   ├── ip/                        # Vendor IP cores (Clocking Wizard, Async FIFOs, TEMAC)
│   └── synthesis/                 # Non-project mode Tcl build scripts for bitstream generation
│
├── models/
│   ├── checkpoints/               # PyTorch FP32 model checkpoints (.pt)
│   ├── quantized/                 # Fixed-point validated model artifacts
│   └── exported/                  # Ready-to-synthesize Verilog weight initialization files (.mem)
│
├── data/
│   ├── raw/                       # Unprocessed exchange archives (git-ignored)
│   ├── processed/                 # Reconstructed LOB states & normalized feature arrays
│   └── test/                      # Deterministic golden test vectors for RTL verification
│
├── results/
│   ├── backtests/                 # Equity curves, trade logs, and Sharpe/drawdown metrics
│   ├── hardware/                  # Vivado/Quartus timing, utilization, and power reports
│   └── benchmarks/                # Tick-to-Trade latency histograms & throughput stress logs
│
├── scripts/                       # End-to-end automation (train -> quantize -> sim -> synth)
├── config/                        # YAML/JSON configs for SNN hyperparameters & risk limits
└── docs/                          # Block diagrams, protocol specs, and lab bring-up notes
```

---

## 12. Engineering Constraints & Explicit Assumptions

### 12.1 Non-Negotiable Engineering Invariants
1. **Hardware Autonomy:** The FPGA executes the entire real-time trading loop independently; no host CPU participates after configuration.
2. **Deterministic Fixed-Point Pipeline:** Floating-point arithmetic (`IEEE-754`) is prohibited inside the critical real-time FPGA execution path. All state variables use explicitly sized signed/unsigned fixed-point integers (`Q4.12`, `Q16.16`, or integer ticks).
3. **Independent Safety Gating:** The `risk_controller` operates outside the SNN core and retains unconditional veto authority over all outgoing orders.
4. **Laboratory Isolation:** Initial deployment targets the C++ Exchange Simulator over an isolated local network or UART link; direct connectivity to regulated live exchanges requires certified co-location infrastructure and regulatory pre-trade compliance testing beyond the scope of an academic prototype.

### 12.2 Explicit Hardware Assumptions (To Be Adapted to Target School Board)
Because specific university laboratory FPGA boards vary, the reference design makes the following explicit assumptions that must be configured in `config/` and `hardware/constraints/` prior to synthesis:
* **Target Device Class:** Assumed mid-range SRAM-based FPGA with at least 20,000 LUTs, 40,000 FFs, and 50 BRAM tiles (e.g., Xilinx Artix-7 XC7A35T/XC7A100T, Zynq XC7Z020, or Intel Cyclone V 5CSEMA5).
* **System Clock Frequency:** Assumed $f_{\text{clk}} = 100\text{ MHz}$ ($T_{\text{clk}} = 10\text{ ns}$) derived from an onboard crystal oscillator via PLL/MMCM; scalable to $200\text{–}250\text{ MHz}$ on `-1`/`-2` speed-grade devices after pipelining verification.
* **Physical Communication Interface:** Assumed 1Gbps RGMII/MII Ethernet PHY for primary UDP operation, with a fallback 3.3V USB-UART bridge (`115,200` to `3,000,000` baud) for boards without Ethernet ports.
* **Minimum Price/Size Granularity:** Assumed asset prices and quantities fit within 32-bit unsigned integer ticks (e.g., BTC/USDT priced in $0.01$ USD ticks up to $\$42,949,672.95$).

---

## 13. References and Technical Resources

### Spiking Neural Networks & Neuromorphic Engineering
1. **Maass, W. (1997).** *Networks of spiking neurons: The third generation of neural network models.* Neural Networks, 10(9), 1659–1671.
2. **Gerstner, W., Kistler, W. M., Naud, R., & Paninski, L. (2014).** *Neuronal Dynamics: From Single Neurons to Networks and Models of Cognition.* Cambridge University Press. (Foundational reference for Leaky Integrate-and-Fire models).
3. **Neftci, E. O., Mostafa, H., & Zenke, F. (2019).** *Surrogate Gradient Learning in Spiking Neural Networks: Bringing the Power of Gradient-Based Optimization to Spiking Neural Networks.* IEEE Signal Processing Magazine, 36(6), 51–63.
4. **Eshraghian, J. K., Ward, M., Neftci, E. O., et al. (2023).** *Training Spiking Neural Networks Using Lessons From Deep Learning.* Proceedings of the IEEE, 111(9), 1016–1054. (Official `snnTorch` architectural reference).
5. **Bouvier, M., Valentian, A., Mesquida, T., et al. (2019).** *Spiking Neural Networks Hardware Implementations and Challenges: A Survey.* ACM Journal on Emerging Technologies in Computing Systems (JETC), 15(2), 1–35.

### Financial Market Microstructure & Limit Order Books
6. **Cont, R., Kukanov, A., & Stoikov, S. (2014).** *The Price Impact of Order Book Events.* Journal of Financial Econometrics, 12(1), 47–88. (Formal derivation of Order Flow Imbalance – OFI).
7. **Avellaneda, M., & Stoikov, S. (2008).** *High-frequency trading in a limit order book.* Quantitative Finance, 8(3), 217–224. (Inventory-aware optimal market-making control).
8. **Gould, M. D., Porter, M. A., Williams, S., McDonald, M., Fenn, D. J., & Howison, S. D. (2013).** *Limit order books.* Quantitative Finance, 13(11), 1709–1742.
9. **Ntakaris, A., Magris, M., Kanniainen, J., Gabbouj, M., & Iosifidis, A. (2018).** *Benchmark dataset for mid-price forecasting of limit order book data with machine learning methods.* Journal of Forecasting, 37(8), 852–866. (FI-2010 dataset).

### FPGA Architecture, SystemVerilog & Low-Latency Trading Systems
10. **Lockwood, J. W., Gupte, A., Mehta, N., Blott, M., English, T., & Vissers, K. (2012).** *A Low-Latency Library in FPGA Hardware for High-Frequency Trading (HFT).* IEEE 20th Annual Symposium on High-Performance Interconnects (HOTI), 9–16.
11. **Boutros, A., Grady, B., Abbas, M., & Chow, P. (2017).** *Build fast, trade fast: FPGA-based high-frequency trading using high-level synthesis.* International Conference on Reconfigurable Computing and FPGAs (ReConFig), 1–6.
12. **IEEE Standard 1800-2017.** *IEEE Standard for SystemVerilog—Unified Hardware Design, Specification, and Verification Language.*
13. **AMD/Xilinx Documentation.** *7 Series FPGAs Configurable Logic Block User Guide (UG474)* & *Vivado Design Suite User Guide: Synthesis (UG901)*.
