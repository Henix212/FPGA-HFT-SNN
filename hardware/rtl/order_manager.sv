`timescale 1ns / 1ps
// TODO: map_action_to_order_intents — WTA → quote/cancel at best
module order_manager (
    input  logic               clk,
    input  logic               rst_n,
    input  logic [6:0]         snn_spikes,
    input  logic signed [15:0] snn_mem [6:0],
    input  logic               snn_valid,
    input  logic [31:0]        best_bid,
    input  logic [31:0]        best_ask,
    input  logic               has_open_bid,
    input  logic               has_open_ask,
    output logic               action_valid,
    output logic [3:0]         action_code,
    output logic [31:0]        proposed_price,
    output logic [15:0]        proposed_qty
);
    // TODO: WTA + resolve_quote_price
endmodule
