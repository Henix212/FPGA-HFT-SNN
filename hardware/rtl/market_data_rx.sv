`timescale 1ns / 1ps
// TODO: assemble bytes → 24 B MD frames
module market_data_rx (
    input  logic       clk,
    input  logic       rst_n,
    input  logic [7:0] uart_data,
    input  logic       uart_valid,
    output logic [191:0] frame,   // 24*8
    output logic       frame_valid
);
    // TODO: implement
endmodule
