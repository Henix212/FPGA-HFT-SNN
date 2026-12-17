`timescale 1ns / 1ps
// TODO: Q4.12 LIF — see plan.md §5.5 (leak shift, thresh, refrac)
module lif_neuron #(
    parameter int WIDTH = 16,
    parameter int LEAK_SHIFT = 2,
    parameter logic signed [WIDTH-1:0] V_TH = 16'sh1000,
    parameter int REFRAC_CYCLES = 2
)(
    input  logic                      clk,
    input  logic                      rst_n,
    input  logic                      enable,
    input  logic signed [WIDTH-1:0]   syn_current,
    output logic                      spike_out,
    output logic signed [WIDTH-1:0]   v_mem
);
    // TODO: implement
endmodule
