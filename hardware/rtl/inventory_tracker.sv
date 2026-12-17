`timescale 1ns / 1ps
// TODO: signed position, open bid/ask flags, PnL from EXEC_REPORT
module inventory_tracker (
    input  logic                      clk,
    input  logic                      rst_n,
    input  logic                      fill_valid,
    input  logic                      fill_side_bid,
    input  logic signed [15:0]         fill_qty,
    input  logic [31:0]                fill_price,
    input  logic                      set_open_bid,
    input  logic                      clr_open_bid,
    input  logic                      set_open_ask,
    input  logic                      clr_open_ask,
    output logic signed [15:0]         inventory,
    output logic                      has_open_bid,
    output logic                      has_open_ask,
    output logic [3:0]                 open_order_count
);
    // TODO: implement
endmodule
