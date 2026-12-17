`timescale 1ns / 1ps
// TODO: fixed-point OBI, OFI, spread, delta_mid (Q4.12 / internal)
module feature_extractor (
    input  logic                clk,
    input  logic                rst_n,
    input  logic                tob_valid,
    input  logic [31:0]         best_bid_price,
    input  logic [31:0]         best_bid_vol,
    input  logic [31:0]         best_ask_price,
    input  logic [31:0]         best_ask_vol,
    output logic signed [15:0]  obi_q,
    output logic signed [15:0]  ofi_q,
    output logic [31:0]         spread,
    output logic signed [31:0]  delta_mid,
    output logic                feat_valid
);
    // TODO: implement
endmodule
