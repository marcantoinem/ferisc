# PDN configuration for ferisc: LibreLane 3.1.0.dev3
# scripts/openroad/common/pdn_cfg.tcl without its macro grid, then the
# Metal4 hookup of the SRAM macros (ferisc part at the end).
#
# Copyright 2025 LibreLane Contributors
#
# Adapted from OpenLane
#
# Copyright 2020-2022 Efabless Corporation
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#      http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

source $::env(SCRIPTS_DIR)/openroad/common/io.tcl
source $::env(SCRIPTS_DIR)/openroad/common/set_global_connections.tcl
set_global_connections

set secondary []
foreach vdd $::env(VDD_NETS) gnd $::env(GND_NETS) {
    if { $vdd != $::env(VDD_NET)} {
        lappend secondary $vdd

        set db_net [[ord::get_db_block] findNet $vdd]
        if {$db_net == "NULL"} {
            set net [odb::dbNet_create [ord::get_db_block] $vdd]
            $net setSpecial
            $net setSigType "POWER"
        }
    }

    if { $gnd != $::env(GND_NET)} {
        lappend secondary $gnd

        set db_net [[ord::get_db_block] findNet $gnd]
        if {$db_net == "NULL"} {
            set net [odb::dbNet_create [ord::get_db_block] $gnd]
            $net setSpecial
            $net setSigType "GROUND"
        }
    }
}

set_voltage_domain -name CORE -power $::env(VDD_NET) -ground $::env(GND_NET) \
    -secondary_power $secondary



if { $::env(PDN_MULTILAYER) == 1 } {

    set arg_list [list]
    if { $::env(PDN_ENABLE_PINS) } {
        lappend arg_list -pins "$::env(PDN_VERTICAL_LAYER) $::env(PDN_HORIZONTAL_LAYER)"
    }

    define_pdn_grid \
        -name stdcell_grid \
        -starts_with POWER \
        -voltage_domain CORE \
        {*}$arg_list

    set arg_list [list]
    append_if_equals arg_list PDN_EXTEND_TO "core_ring" -extend_to_core_ring
    append_if_equals arg_list PDN_EXTEND_TO "boundary" -extend_to_boundary

    add_pdn_stripe \
        -grid stdcell_grid \
        -layer $::env(PDN_VERTICAL_LAYER) \
        -width $::env(PDN_VWIDTH) \
        -pitch $::env(PDN_VPITCH) \
        -offset $::env(PDN_VOFFSET) \
        -spacing $::env(PDN_VSPACING) \
        -starts_with POWER \
        {*}$arg_list

    add_pdn_stripe \
        -grid stdcell_grid \
        -layer $::env(PDN_HORIZONTAL_LAYER) \
        -width $::env(PDN_HWIDTH) \
        -pitch $::env(PDN_HPITCH) \
        -offset $::env(PDN_HOFFSET) \
        -spacing $::env(PDN_HSPACING) \
        -starts_with POWER \
        {*}$arg_list

    add_pdn_connect \
        -grid stdcell_grid \
        -layers "$::env(PDN_VERTICAL_LAYER) $::env(PDN_HORIZONTAL_LAYER)"
} else {

    set arg_list [list]
    if { $::env(PDN_ENABLE_PINS) } {
        lappend arg_list -pins "$::env(PDN_VERTICAL_LAYER)"
    }

    define_pdn_grid \
        -name stdcell_grid \
        -starts_with POWER \
        -voltage_domain CORE \
        {*}$arg_list

    set arg_list [list]
    append_if_equals arg_list PDN_EXTEND_TO "core_ring" -extend_to_core_ring
    append_if_equals arg_list PDN_EXTEND_TO "boundary" -extend_to_boundary

    add_pdn_stripe \
        -grid stdcell_grid \
        -layer $::env(PDN_VERTICAL_LAYER) \
        -width $::env(PDN_VWIDTH) \
        -pitch $::env(PDN_VPITCH) \
        -offset $::env(PDN_VOFFSET) \
        -spacing $::env(PDN_VSPACING) \
        -starts_with POWER \
        {*}$arg_list
}

# Adds the standard cell rails if enabled.
if { $::env(PDN_ENABLE_RAILS) == 1 } {
    add_pdn_stripe \
        -grid stdcell_grid \
        -layer $::env(PDN_RAIL_LAYER) \
        -width $::env(PDN_RAIL_WIDTH) \
        -followpins

    add_pdn_connect \
        -grid stdcell_grid \
        -layers "$::env(PDN_RAIL_LAYER) $::env(PDN_VERTICAL_LAYER)"
}


# Adds the core ring if enabled.
if { $::env(PDN_CORE_RING) == 1 } {
    if { $::env(PDN_MULTILAYER) == 1 } {
        set arg_list [list]
        append_if_flag arg_list PDN_CORE_RING_ALLOW_OUT_OF_DIE -allow_out_of_die
        append_if_flag arg_list PDN_CORE_RING_CONNECT_TO_PADS -connect_to_pads
        append_if_equals arg_list PDN_EXTEND_TO "boundary" -extend_to_boundary
        append_if_exists_argument arg_list PDN_CORE_RING_CONNECT_TO_PAD_LAYERS -connect_to_pad_layers

        set pdn_core_vertical_layer $::env(PDN_VERTICAL_LAYER)
        set pdn_core_horizontal_layer $::env(PDN_HORIZONTAL_LAYER)

        if { [info exists ::env(PDN_CORE_VERTICAL_LAYER)] } {
            set pdn_core_vertical_layer $::env(PDN_CORE_VERTICAL_LAYER)
        }

        if { [info exists ::env(PDN_CORE_HORIZONTAL_LAYER)] } {
            set pdn_core_horizontal_layer $::env(PDN_CORE_HORIZONTAL_LAYER)
        }

        add_pdn_ring \
            -grid stdcell_grid \
            -layers "$pdn_core_vertical_layer $pdn_core_horizontal_layer" \
            -widths "$::env(PDN_CORE_RING_VWIDTH) $::env(PDN_CORE_RING_HWIDTH)" \
            -spacings "$::env(PDN_CORE_RING_VSPACING) $::env(PDN_CORE_RING_HSPACING)" \
            -core_offset "$::env(PDN_CORE_RING_VOFFSET) $::env(PDN_CORE_RING_HOFFSET)" \
            {*}$arg_list

        if { [info exists ::env(PDN_CORE_VERTICAL_LAYER)] } {
            add_pdn_connect \
                -grid stdcell_grid \
                -layers "$::env(PDN_CORE_VERTICAL_LAYER) $::env(PDN_HORIZONTAL_LAYER)"
        }

        if { [info exists ::env(PDN_CORE_HORIZONTAL_LAYER)] } {
            add_pdn_connect \
                -grid stdcell_grid \
                -layers "$::env(PDN_CORE_HORIZONTAL_LAYER) $::env(PDN_VERTICAL_LAYER)"
        }

        if { [info exists ::env(PDN_CORE_VERTICAL_LAYER)] && [info exists ::env(PDN_CORE_HORIZONTAL_LAYER)] } {
            add_pdn_connect \
                -grid stdcell_grid \
                -layers "$::env(PDN_CORE_VERTICAL_LAYER) $::env(PDN_CORE_HORIZONTAL_LAYER)"
        }

    } else {
        throw APPLICATION "PDN_CORE_RING cannot be used when PDN_MULTILAYER is set to false."
    }
}

# ferisc: no macro grid (see ferisc_extend_macro_stripes below).

# ferisc: SRAM macro power hookup on Metal4 only.
# The IHP SRAM power pins (VDD!, VDDARRAY!, VSS!) are vertical Metal4
# columns and TopMetal1 is not available to the tile, so pdngen cannot
# connect them with vias: it cuts the core Metal4 stripes at each macro
# and would drop any macro-grid stripe as floating. After pdngen, every
# Metal4 stripe column that crosses a macro is run over the full grid
# height. The macros are placed so that these columns lie inside the
# matching pin columns (the macro GDS holds no other Metal4: the LEF OBS
# between VDD! and VDDARRAY! is empty, so a VPWR stripe ties both).
proc ferisc_macro_pin_columns {inst pin_names} {
    set cols {}
    set orient [$inst getOrient]
    if {$orient ne "R0" && $orient ne "MX"} {
        error "ferisc_extend_macro_stripes: unsupported orientation $orient for [$inst getName]"
    }
    set x0 [[$inst getBBox] xMin]
    foreach mterm [[$inst getMaster] getMTerms] {
        if {[lsearch -exact $pin_names [$mterm getName]] < 0} continue
        foreach mpin [$mterm getMPins] {
            foreach box [$mpin getGeometry] {
                if {[[$box getTechLayer] getName] ne "Metal4"} continue
                lappend cols [list [expr {$x0 + [$box xMin]}] [expr {$x0 + [$box xMax]}]]
            }
        }
    }
    return $cols
}

# The pin of a stripe that was run over a macro must cover the whole stripe
# too: Tiny Tapeout's precheck wants every Metal4 power pin to reach within
# 10 um of the top and bottom edges. Replaces the pin box of column xl-xh.
proc ferisc_extend_stripe_pin {net layer xl xh ylo yhi} {
    foreach bterm [$net getBTerms] {
        set hits {}
        foreach bpin [$bterm getBPins] {
            foreach box [$bpin getBoxes] {
                if {[$box getTechLayer] ne $layer} continue
                if {[$box xMin] != $xl || [$box xMax] != $xh} continue
                lappend hits [list $bpin [$bpin getPlacementStatus] [$box yMin] [$box yMax]]
            }
        }
        foreach hit $hits {
            lassign $hit bpin status by ty
            odb::dbBPin_destroy $bpin
            set nb [odb::dbBPin_create $bterm]
            $nb setPlacementStatus $status
            odb::dbBox_create $nb $layer $xl [expr {min($by, $ylo)}] $xh [expr {max($ty, $yhi)}]
        }
    }
}

proc ferisc_extend_macro_stripes {} {
    set block [ord::get_db_block]
    set m4 [[ord::get_db_tech] findLayer Metal4]
    set pins [dict create VPWR {VDD! VDDARRAY!} VGND {VSS!}]
    set macros {}
    foreach inst [$block getInsts] {
        if {[[$inst getMaster] isBlock]} { lappend macros $inst }
    }
    foreach net_name {VPWR VGND} {
        set net [$block findNet $net_name]
        set cols [dict create]
        set ylo ""
        set yhi ""
        set swire ""
        foreach sw [$net getSWires] {
            set swire $sw
            foreach sb [$sw getWires] {
                if {[$sb isVia]} continue
                if {[$sb getTechLayer] ne $m4} continue
                if {[$sb getWireShapeType] ne "STRIPE"} continue
                if {[$sb getDY] <= [$sb getDX]} continue
                dict set cols "[$sb xMin] [$sb xMax]" 1
                if {$ylo eq "" || [$sb yMin] < $ylo} { set ylo [$sb yMin] }
                if {$yhi eq "" || [$sb yMax] > $yhi} { set yhi [$sb yMax] }
            }
        }
        set done [dict create]
        foreach inst $macros {
            set ib [$inst getBBox]
            set pcols [ferisc_macro_pin_columns $inst [dict get $pins $net_name]]
            foreach col [dict keys $cols] {
                lassign $col xl xh
                if {$xh <= [$ib xMin] || $xl >= [$ib xMax]} continue
                set ok 0
                foreach p $pcols {
                    lassign $p pl ph
                    if {$xl >= $pl && $xh <= $ph} { set ok 1 }
                }
                if {!$ok} {
                    error "ferisc_extend_macro_stripes: $net_name Metal4 stripe at x [expr {$xl/1000.0}]-[expr {$xh/1000.0}] crosses [$inst getName] outside its [dict get $pins $net_name] pin columns"
                }
                if {[dict exists $done $col]} continue
                dict set done $col 1
                odb::dbSBox_create $swire $m4 $xl $ylo $xh $yhi "STRIPE"
                ferisc_extend_stripe_pin $net $m4 $xl $xh $ylo $yhi
                puts "\[INFO\] ferisc: $net_name stripe x [expr {$xl/1000.0}]-[expr {$xh/1000.0}] run over [$inst getName]"
            }
        }
    }
}

if {[info commands ferisc_pdngen_orig] eq ""} {
    rename pdngen ferisc_pdngen_orig
}
proc pdngen {args} {
    ferisc_pdngen_orig {*}$args
    ferisc_extend_macro_stripes
}
