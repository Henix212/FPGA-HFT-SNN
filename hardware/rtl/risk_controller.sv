`timescale 1ns / 1ps
// TODO: approve QUOTE_*/CANCEL_* vs inventory / open orders / rate (risk.yaml)
// TODO: inventory_allows_quote / risk_approve_mm_action
module risk_controller #(
    parameter int QTY_WIDTH = 16,
    parameter logic signed [QTY_WIDTH-1:0] MAX_INVENTORY = 16'sd100,
    parameter int MAX_OPEN_ORDERS = 2,
    parameter int RATE_LIMIT_MAX  = 20,
    parameter int RATE_WINDOW_CYC = 100_000
)(
    input  logic                          clk,
    input  logic                          rst_n,
    input  logic                          hw_kill_switch,
    input  logic                          sw_trading_enable,
    input  logic                          action_valid,
    input  logic [3:0]                    action_code,
    input  logic [QTY_WIDTH-1:0]          proposed_qty,
    input  logic                          has_open_bid,
    input  logic                          has_open_ask,
    input  logic signed [QTY_WIDTH-1:0]   current_inventory,
    output logic                          approved_valid,
    output logic [3:0]                    approved_action,
    output logic [3:0]                    reject_reason_flags
);
    // TODO: implement (skeleton in plan.md §5.7)
endmodule
