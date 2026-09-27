# Generated project: edit Spade, XDC, and this script, then run make project.
set root [file normalize [file join [file dirname [info script]] ..]]
set out [file join $root build vivado]
set inputs [file join $out inputs]
set sources [list \
    [file join $root build spade.sv] \
    [file join $root constraints pynq_z2.xdc] \
    [file normalize [info script]]]

proc read_binary {path} {
    set channel [open $path rb]
    set contents [read $channel]
    close $channel
    return $contents
}

# Compare contents: swim may rewrite identical Verilog with a new timestamp.
set unchanged [file exists [file join $out pynq_z2.xpr]]
foreach source $sources {
    set snapshot [file join $inputs [file tail $source]]
    if {![file exists $snapshot] ||
        [read_binary $source] ne [read_binary $snapshot]} {
        set unchanged 0
    }
}
if {$unchanged} {
    puts "Project unchanged: reusing build/vivado/pynq_z2.xpr"
    return
}

# Only a successfully configured project may be reused on the next invocation.
file delete -force [file join $inputs project.tcl]
create_project -force pynq_z2 $out -part xc7z020clg400-1
file mkdir $inputs
# Use stable project-local inputs so timestamp-only changes cannot stale runs.
foreach source [lrange $sources 0 1] {
    file copy -force $source [file join $inputs [file tail $source]]
}
set_property target_language Verilog [current_project]
add_files [file join $inputs spade.sv]
add_files -fileset constrs_1 [file join $inputs pynq_z2.xdc]
set_property top main [current_fileset]
update_compile_order -fileset sources_1
close_project
file copy -force [lindex $sources 2] [file join $inputs project.tcl]
puts "Project ready: build/vivado/pynq_z2.xpr"
