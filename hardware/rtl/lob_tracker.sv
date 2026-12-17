`timescale 1ns / 1ps
// TODO: top-of-book + prev tick registers for OFI / delta_mid
module lob_tracker (
    input  logic        clk,
    input  logic        rst_n,
    input  logic        msg_valid,
    input  logic [7:0]  msg_type,
    input  logic [7:0]  msg_side,
    input  logic [31:0] msg_price,
    input  logic [31:0] msg_qty,
    output logic [31:0] best_bid_price,
    output logic [31:0] best_bid_vol,
    output logic [31:0] best_ask_price,
    output logic [31:0] best_ask_vol,
    output logic        tob_valid
);
    // TODO: implement
endmodule
