`timescale 1ns / 1ps
// TODO: debounce GPIO → force CANCEL_ALL upstream
module kill_switch #(
    parameter int DEBOUNCE_CYCLES = 1_000_000
)(
    input  logic clk,
    input  logic rst_n,
    input  logic sw_raw,
    output logic kill_active
);
    // TODO: implement
endmodule
