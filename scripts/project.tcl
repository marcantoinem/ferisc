# Generated project: edit Spade, XDC, and this script, then run make project.
set root [file normalize [file join [file dirname [info script]] ..]]
set out [file join $root build vivado]
create_project -force pynq_z2 $out -part xc7z020clg400-1
set_property target_language Verilog [current_project]
add_files [file join $root build spade.sv]
add_files -fileset constrs_1 [file join $root constraints pynq_z2.xdc]
set_property top main [current_fileset]
update_compile_order -fileset sources_1
close_project
puts "Project ready: build/vivado/pynq_z2.xpr"
