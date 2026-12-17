`timescale 1ns / 1ps
// TODO: MM action_code enum (7 V1 + SKEW reserved) — mirror config/protocol.yaml
package pkg_trading;
    typedef enum logic [3:0] {
        ACT_HOLD       = 4'h0,
        ACT_QUOTE_BID  = 4'h1,
        ACT_QUOTE_ASK  = 4'h2,
        ACT_QUOTE_BOTH = 4'h3,
        ACT_CANCEL_BID = 4'h4,
        ACT_CANCEL_ASK = 4'h5,
        ACT_CANCEL_ALL = 4'h6
        // ACT_SKEW_LONG  = 4'h7,  // reserved
        // ACT_SKEW_SHORT = 4'h8
    } action_e;

    localparam int N_IN      = 16;
    localparam int N_HIDDEN1 = 32;
    localparam int N_HIDDEN2 = 16;
    localparam int N_OUT     = 7;
    localparam int W_Q412    = 16;
endpackage
