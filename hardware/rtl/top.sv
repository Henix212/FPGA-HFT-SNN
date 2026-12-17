`timescale 1ns / 1ps
// TODO: Basys3 top — clk/rst, UART RX/TX, kill switch, interconnect pipeline
module top (
    input  logic       clk,
    input  logic       btnC,       // reset
    input  logic       sw_kill,    // kill switch
    input  logic       uart_rxd,
    output logic       uart_txd,
    output logic [15:0] led
);
    // TODO: wire market_data_rx → parser → lob → features → spikes → snn → risk → order_tx
endmodule
