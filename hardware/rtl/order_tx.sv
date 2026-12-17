`timescale 1ns / 1ps
// TODO: serialize approved action → 24 B OR packet → uart_tx
module order_tx (
    input  logic        clk,
    input  logic        rst_n,
    input  logic        approved_valid,
    input  logic [3:0]  approved_action,
    input  logic [31:0] price,
    input  logic [15:0] qty,
    output logic [7:0]  uart_data,
    output logic        uart_valid,
    input  logic        uart_ready
);
    // TODO: implement encode_order_packet in HW
endmodule
