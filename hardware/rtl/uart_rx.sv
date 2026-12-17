`timescale 1ns / 1ps
// TODO: UART RX @ baud from board_basys3.yaml
module uart_rx #(
    parameter int CLK_HZ  = 100_000_000,
    parameter int BAUD    = 115_200
)(
    input  logic       clk,
    input  logic       rst_n,
    input  logic       rxd,
    output logic [7:0] data,
    output logic       valid
);
    // TODO: implement
endmodule
