# Default is discovery only. `make program` requests volatile JTAG programming.
set root [file normalize [file join [file dirname [info script]] ..]]
set program [expr {[llength $argv] == 1 && [lindex $argv 0] eq "program"}]
if {[llength $argv] > 0 && !$program} { error "Usage: hardware.tcl ?program?" }
open_hw_manager
connect_hw_server -allow_non_jtag
set targets [get_hw_targets]
if {[llength $targets] != 1} {
    error "Expected one connected JTAG target; found [llength $targets]: $targets"
}
current_hw_target [lindex $targets 0]
open_hw_target
set devices [get_hw_devices -filter {PART == "xc7z020"}]
if {[llength $devices] != 1} {
    error "Expected one xc7z020; found [llength $devices]. Devices: [get_hw_devices]"
}
set device [lindex $devices 0]
puts "PYNQ-Z2 FPGA detected: $device"
if {$program} {
    set bitstream [file join $root build pynq_z2.bit]
    if {![file exists $bitstream]} { error "Missing $bitstream; run make bitstream" }
    current_hw_device $device
    set_property PROGRAM.FILE $bitstream $device
    program_hw_devices $device
    puts "Programmed $device with $bitstream"
}
close_hw_target
disconnect_hw_server
close_hw_manager
