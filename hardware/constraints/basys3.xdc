## TODO: Basys3 pin map — clk, UART, LEDs, kill switch (board_basys3.yaml)
## Example placeholders — verify against Digilent Basys3 master XDC before synth.
# set_property PACKAGE_PIN W5 [get_ports clk]
# set_property IOSTANDARD LVCMOS33 [get_ports clk]
# create_clock -add -name sys_clk -period 10.00 [get_ports clk]
