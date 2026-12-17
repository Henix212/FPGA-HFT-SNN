`timescale 1ns / 1ps
// TODO: decode MD magic/type/side/price/qty → msg_* pulses
module packet_parser (
    input  logic         clk,
    input  logic         rst_n,
    input  logic [191:0] frame,
    input  logic         frame_valid,
    output logic         msg_valid,
    output logic [7:0]   msg_type,
    output logic [7:0]   msg_side,
    output logic [31:0]  msg_price,
    output logic [31:0]  msg_qty,
    output logic         bad_crc
);
    // TODO: implement + XOR checksum check
endmodule
