# Run from the repository root through `make bitstream`.
set root [file normalize [file join [file dirname [info script]] ..]]
set out [file join $root build vivado]
open_project [file join $out pynq_z2.xpr]

if {[get_property PROGRESS [get_runs synth_1]] ne "100%" ||
    [get_property NEEDS_REFRESH [get_runs synth_1]]} {
    reset_run synth_1
    launch_runs synth_1 -jobs 4
    wait_on_run synth_1
} else {
    puts "Synthesis unchanged: reusing synth_1"
}
if {[get_property PROGRESS [get_runs synth_1]] ne "100%"} {
    error "Synthesis failed; see chip/build/vivado/pynq_z2.runs/synth_1/runme.log"
}
if {[get_property STATUS [get_runs impl_1]] ne "write_bitstream Complete!" ||
    [get_property NEEDS_REFRESH [get_runs impl_1]] ||
    ![file exists [file join $out pynq_z2.runs impl_1 pynq_top.bit]]} {
    reset_run impl_1
    launch_runs impl_1 -to_step write_bitstream -jobs 4
    wait_on_run impl_1
} else {
    puts "Implementation unchanged: reusing impl_1"
}
if {[get_property PROGRESS [get_runs impl_1]] ne "100%"} {
    error "Implementation failed; see chip/build/vivado/pynq_z2.runs/impl_1/runme.log"
}
open_run impl_1
report_timing_summary -file [file join $out timing_summary.rpt]
report_utilization -file [file join $out utilization.rpt]
report_drc -file [file join $out drc.rpt]
foreach delay_type {max min} {
    set paths [get_timing_paths -delay_type $delay_type -max_paths 1]
    if {[llength $paths] == 0} { error "No $delay_type timing paths found" }
    if {[get_property SLACK $paths] < 0} { error "$delay_type timing failed" }
}
file copy -force [file join $out pynq_z2.runs impl_1 pynq_top.bit] \
    [file join $root build pynq_z2.bit]
puts "Bitstream ready: chip/build/pynq_z2.bit"
close_project
