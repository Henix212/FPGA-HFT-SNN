`timescale 1ns / 1ps
// TODO: 16→32→16→7 pipeline of synapse_array + lif_neuron banks
module snn_core #(
    parameter int N_IN      = 16,
    parameter int N_HIDDEN1 = 32,
    parameter int N_HIDDEN2 = 16,
    parameter int N_OUT     = 7
)(
    input  logic               clk,
    input  logic               rst_n,
    input  logic [N_IN-1:0]   spikes_in,
    input  logic               spikes_valid,
    output logic [N_OUT-1:0]   spikes_out,
    output logic signed [15:0] mem_out [N_OUT-1:0],
    output logic               out_valid
);
    // TODO: implement layers + WTA feed to order_manager
endmodule
