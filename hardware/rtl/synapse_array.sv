`timescale 1ns / 1ps
// TODO: spike-gated adder tree; weights from .mem / BRAM
module synapse_array #(
    parameter int N_IN  = 16,
    parameter int N_OUT = 32,
    parameter int WIDTH = 16
)(
    input  logic                        clk,
    input  logic                        rst_n,
    input  logic [N_IN-1:0]             spikes_in,
    input  logic                        valid_in,
    output logic signed [WIDTH-1:0]     currents [N_OUT-1:0],
    output logic                        valid_out
);
    // TODO: implement + $readmemh weights
endmodule
