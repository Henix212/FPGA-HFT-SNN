`timescale 1ns / 1ps
// TODO: mirror software/features/mm_encoding.py 16-ch map
// BID_ADD/CANCEL, ASK_*, TRADE_*, OBI_*, OFI_*, SPREAD_TIGHT, INV_*, OPEN_*
module spike_encoder (
    input  logic               clk,
    input  logic               rst_n,
    input  logic               feat_valid,
    input  logic signed [15:0] obi_q,
    input  logic signed [15:0] ofi_q,
    input  logic [31:0]        spread,
    input  logic [31:0]        bid_vol,
    input  logic [31:0]        ask_vol,
    input  logic [31:0]        prev_bid_vol,
    input  logic [31:0]        prev_ask_vol,
    input  logic               trade_buy,
    input  logic               trade_sell,
    input  logic signed [15:0] inventory,
    input  logic               has_open_bid,
    input  logic               has_open_ask,
    output logic [15:0]        spikes_out,
    output logic               spikes_valid
);
    // TODO: thresholds from snn.yaml; relative spread bins
endmodule
