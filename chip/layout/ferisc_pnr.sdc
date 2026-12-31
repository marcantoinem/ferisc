# ferisc constraints: LibreLane's default SDC, plus the clock of the host SPI
# port, an exception for the write data of the FIFO latches and an earlier
# clock for the four program memory SRAMs.
#
# Used as PNR_SDC_FILE and SIGNOFF_SDC_FILE (src/config.json). Every OpenROAD
# PnR step and every STA step reads it right after loading the design, so
# apart from what follows the constraints are LibreLane's scripts/base.sdc.
#
# Host SPI clock
# --------------
# SCK (ui_in[0]) clocks the flops of ferisc_spi_front (chip/sv/ferisc_spi.sv): a
# second clock, `sck`, constrained to the period of the system clock, which
# is as fast as the host may drive it. The two clocks are unrelated. What
# crosses between them is either a toggle that two flops bring over, or data
# that its domain holds still while the other one reads it (chip/src/host.spade),
# so no path between the two is timed.
#
# Seen from SCK at the pins of the design:
#   - MOSI and the quad lanes (ui_in[5:2]) may change from FERISC_SCK_HOLD
#     (default 2 ns) after the rising edge until FERISC_SCK_SETUP (default
#     4 ns) before the next one. A mode 0 host changes them on the falling
#     edge, half a period away from both. Asking for no hold time at all
#     made timing repair put 3 to 5 delay cells on each of these inputs,
#     which then missed setup at the slow corner;
#   - MISO and its lanes (uo_out[7:4]) are valid FERISC_SCK_TCO (default
#     5 ns) after the rising edge at the latest, and never change before it.
# CS (ui_in[1]) resets the flops of the port asynchronously. The host keeps
# it away from the SCK edges by half an SCK period, and it is not timed
# against SCK.
#
# LibreLane's default SDC takes ui_in[0] for an ordinary input and gives it
# an arrival time after the system clock: that is removed. It also decides
# after reading this file whether clocks are ideal or follow their trees,
# for every clock defined here, as long as this file does not say so itself:
# it must not.
#
# FIFO write data
# ---------------
# A FIFO word latch closes on the falling clock edge, and takes its data from
# one of two banks of master latches (even and odd words, held_even and
# held_odd in chip/sv/ferisc_ram.sv) that open on that same edge. STA therefore
# checks that the bank output holds after the edge. But the bank a closing
# word reads is never the one that opens then: the write pointer has moved to
# a word of the other parity, and it selects the bank through a register and
# a glitch-free gate. The data the word reads stays for at least one more
# whole cycle, so these hold checks cannot fail on silicon, and padding them
# with delay cells would only cost area and routing. Setup on the same paths
# stays checked. chip/test/lockstep and the whole-chip tests stop on two writes in
# a row to words of the same parity (ferisc_latch_ram).
#
# SRAM clock bypass
# -----------------
# TritonCTS balances the SRAM clock pins (A_CLK of the four imem macros) with
# the flops by putting a chain of delay buffers on each SRAM branch. With the
# synthesis buffers kept on the clock net, the chains were 30 to 40 long and
# after routing those branches ended up late, which cost setup on the
# SRAM -> flop paths. In OpenROAD.ResizerTimingPostCTS only, before any
# repair, this file shortens each such chain to FERISC_SRAM_CLK_KEEP
# (default 22) delay buffers by removing the first ones, nearest the clock
# root: the next buffer of the chain is reconnected to the net that fed the
# first one. Keeping a fixed length rather than removing a fixed number
# keeps the SRAM clock offset when an RTL change makes CTS build longer or
# shorter chains. Nothing else in the clock tree changes.
# FERISC_SRAM_CLK_KEEP is read from the environment, which reaches OpenROAD
# only when LibreLane runs without --dockerized; as tt_tool runs it, 22.
# Since the synthesis buffers are removed before design repair
# (DESIGN_REPAIR_REMOVE_BUFFERS), CTS builds chains of 4 or 5 and this step
# leaves them as they are; it stays as a guard against long chains.
#
# - Any other step, or a design where no such chain is found: nothing is
#   changed, a warning is printed, and the flow continues.
# - Idempotent: the design records the bypass (block property
#   ferisc_sram_clk_bypass), and a second run in the same or a later
#   ResizerTimingPostCTS does nothing.
#
# SRAM input hold
# ---------------
# The inputs of the SRAMs (address, data, write enable) come from flops and
# must hold after the SRAM clock, which a few delay buffers and a long wire
# bring to the macro. Timing repair works on estimated wires, and after
# routing that clock arrives up to 0.5 ns later than it assumed: depending
# on the placement, an address bit then misses hold at the fast corner by
# some tens of picoseconds. In the timing repair steps only
# (OpenROAD.ResizerTiming*), the hold uncertainty at the four SRAM clock
# pins is FERISC_SRAM_HOLD_EXTRA (0.25 ns) larger, so that repair pads these
# hundred or so paths that much more. Sign-off STA reads this file too and
# keeps the normal uncertainty.
#
# FIFO write hold
# ---------------
# The master latches of the FIFOs (held_even, held_odd) close on the rising
# edge on which the flops that feed them launch new data. Their clock goes
# through the parity gate and a clock tree of its own, so it reaches them
# about half a nanosecond after the flops' clock, and routing makes that gap
# larger than timing repair estimated: it is the hold check with the least
# slack once routed. Rather than raising the hold margin of the whole design
# (GRT_RESIZER_HOLD_SLACK_MARGIN, whose padding of every short path breaks
# routing past 0.5), the timing repair steps only add FERISC_FIFO_HOLD_EXTRA
# (0.10 ns) to the hold uncertainty at the clock pins of these 512 latches.
# The FIFO reads have the same kind of race: a word latch opens on the rising
# edge on which the flops that read the head capture, with a clock that comes
# later than theirs. The flops in the fan-out of the 2,048 word latches get
# FERISC_FIFO_READ_HOLD_EXTRA (0.12 ns) more hold uncertainty on their clock
# pin, in the same steps. Sign-off STA keeps the normal uncertainty. With
# 0.07 ns, the AREA 0 netlist under LibreLane 3.1.0.dev4 signed off with
# only +0.074 ns on these paths at the fast corner.
#
# FIFO clock gate guard
# ---------------------
# The 64 FIFO word clock gates are and2 cells (ferisc_clock_and in
# chip/sv/ferisc_ram.sv) whose A input is a sink of the clk tree. On some
# placements TritonCTS drops one of them: the A pin is left without a
# driver, 83 sinks are buffered instead of 84, and the flow stops much
# later at Checker.DisconnectedPins (that FIFO word would never be
# written). No CTS setting avoids it. At the start of
# OpenROAD.ResizerTimingPostCTS, right after CTS and before any repair or
# routing, every clock gate whose A pin has no driver is connected to the
# clock net of the nearest clock gate whose A pin has one. Timing repair,
# routing and sign-off STA then see it like the others. The gates are found
# by structure (an and2 whose output clocks latch GATE pins, directly or
# through the tree CTS built on it), not by name.
# With nothing to repair, nothing changes.
#
# Clock tree placement
# --------------------
# Timing repair after CTS and after global routing inserts thousands of hold
# buffers and then legalizes the placement, which may push a clock buffer
# far from the sinks it was placed among: in one run a leaf buffer of a FIFO
# master latch clock moved 280 um and that clock arrived 0.65 ns later. At
# the start of both timing repair steps, the cells CTS added (clkbuf_*,
# delaybuf_*, clkload*) are marked FIRM, so legalization places the new
# cells around them and leaves them where CTS put them.

source $::env(SCRIPTS_DIR)/base.sdc

set ferisc_sck_port [get_ports {ui_in[0]}]
# LibreLane's base.sdc keeps the name of the system clock in `clock_name`
# (3.1.0.dev8 and later) or in `clock_port` (3.1.0.dev4).
if {[info exists clock_name]} {
    set ferisc_clk_name $clock_name
} else {
    set ferisc_clk_name $clock_port
}
set ferisc_clk [get_clocks $ferisc_clk_name]
create_clock $ferisc_sck_port -name sck -period $::env(CLOCK_PERIOD)
set ferisc_sck [get_clocks sck]
set_clock_groups -asynchronous -name ferisc_host -group $ferisc_sck -group $ferisc_clk
set_clock_uncertainty $::env(CLOCK_UNCERTAINTY_CONSTRAINT) $ferisc_sck
set_clock_transition $::env(CLOCK_TRANSITION_CONSTRAINT) $ferisc_sck
if {[catch {unset_input_delay -clock $ferisc_clk $ferisc_sck_port} ferisc_err]} {
    puts "\[WARNING\] ferisc: the arrival time of the default SDC stays on the SCK port: $ferisc_err"
}
set ferisc_sck_setup 4.0
if {[info exists ::env(FERISC_SCK_SETUP)]} { set ferisc_sck_setup $::env(FERISC_SCK_SETUP) }
set ferisc_sck_hold 2.0
if {[info exists ::env(FERISC_SCK_HOLD)]} { set ferisc_sck_hold $::env(FERISC_SCK_HOLD) }
set ferisc_sck_tco 5.0
if {[info exists ::env(FERISC_SCK_TCO)]} { set ferisc_sck_tco $::env(FERISC_SCK_TCO) }
set ferisc_sck_in [get_ports {ui_in[2] ui_in[3] ui_in[4] ui_in[5]}]
set ferisc_sck_out [get_ports {uo_out[4] uo_out[5] uo_out[6] uo_out[7]}]
set_input_delay -clock $ferisc_sck -add_delay -max [expr {$::env(CLOCK_PERIOD) - $ferisc_sck_setup}] $ferisc_sck_in
set_input_delay -clock $ferisc_sck -add_delay -min $ferisc_sck_hold $ferisc_sck_in
set_output_delay -clock $ferisc_sck -add_delay -max [expr {$::env(CLOCK_PERIOD) - $ferisc_sck_tco}] $ferisc_sck_out
set_output_delay -clock $ferisc_sck -add_delay -min 0 $ferisc_sck_out
puts "\[INFO\] ferisc: host SPI clock sck on ui_in\[0\], period $::env(CLOCK_PERIOD) ns, asynchronous to $ferisc_clk_name; inputs settle $ferisc_sck_setup ns before SCK and hold $ferisc_sck_hold ns after it, outputs valid $ferisc_sck_tco ns after it."

set ferisc_held [get_nets -quiet {*held_even* *held_odd*}]
if {[llength $ferisc_held] > 0} {
    set_false_path -hold -through $ferisc_held
    puts "\[INFO\] ferisc: no hold check on [llength $ferisc_held] FIFO master latch outputs."
} else {
    puts "\[WARNING\] ferisc: FIFO master latch outputs not found, their hold checks are kept."
}

namespace eval ferisc_eco {
    variable prop "ferisc_sram_clk_bypass"

    proc signal_iterms {inst dir} {
        set out {}
        foreach it [$inst getITerms] {
            if {[$it getSigType] in {POWER GROUND}} { continue }
            if {$dir eq "in" && [$it isInputSignal]} { lappend out $it }
            if {$dir eq "out" && [$it isOutputSignal]} { lappend out $it }
        }
        return $out
    }

    proc driver {net} {
        if {$net eq "NULL" || $net eq ""} { return "" }
        foreach it [$net getITerms] {
            if {[$it isOutputSignal]} { return [$it getInst] }
        }
        return ""
    }

    proc input_loads {net} {
        set n 0
        foreach it [$net getITerms] {
            if {[$it isInputSignal]} { incr n }
        }
        return $n
    }

    proc is_delaybuf {inst} {
        return [string match "delaybuf*" [$inst getName]]
    }

    # Delay buffer chain feeding an SRAM clock pin, root side first. A plain
    # clock buffer between the chain and the pin is skipped.
    proc chain_of {block sram_name} {
        set sram [$block findInst $sram_name]
        if {$sram eq "NULL" || $sram eq ""} { return {} }
        set clk [$sram findITerm A_CLK]
        if {$clk eq "NULL" || $clk eq ""} { return {} }
        set d [driver [$clk getNet]]
        while {$d ne "" && ![is_delaybuf $d]} {
            if {![string match "*buf*" [[$d getMaster] getName]]} { return {} }
            set in [signal_iterms $d in]
            if {[llength $in] != 1} { return {} }
            set d [driver [[lindex $in 0] getNet]]
        }
        set chain {}
        while {$d ne "" && [is_delaybuf $d]} {
            set chain [linsert $chain 0 $d]
            set in [signal_iterms $d in]
            if {[llength $in] != 1} { break }
            set d [driver [[lindex $in 0] getNet]]
        }
        return $chain
    }

    proc bypass {keep} {
        variable prop
        set block [ord::get_db_block]
        if {[odb::dbIntProperty_find $block $prop] ne "NULL"} {
            puts "\[INFO\] ferisc: SRAM clock bypass already applied, nothing to do."
            return
        }
        set chains [dict create]
        for {set n 0} {$n < 4} {incr n} {
            set chain [chain_of $block "ferisc_core_0.imem_$n.ferisc_imem_0.sram"]
            if {[llength $chain] == 0} { continue }
            dict set chains [[lindex $chain 0] getName] $chain
        }
        if {[dict size $chains] == 0} {
            puts "\[WARNING\] ferisc: no delay buffer chain on the SRAM clocks, clock bypass skipped."
            return
        }
        # Check every chain before changing anything.
        dict for {head chain} $chains {
            set k [expr {[llength $chain] - $keep}]
            if {$k <= 0} { continue }
            foreach inst [lrange $chain 0 [expr {$k - 1}]] {
                set out [signal_iterms $inst out]
                if {[llength $out] != 1 || [input_loads [[lindex $out 0] getNet]] != 1} {
                    puts "\[WARNING\] ferisc: [$inst getName] is not a plain chain stage, clock bypass skipped."
                    return
                }
            }
        }
        dict for {head chain} $chains {
            set k [expr {[llength $chain] - $keep}]
            if {$k <= 0} {
                puts "\[INFO\] ferisc: SRAM clock chain $head: [llength $chain] delay buffers (<= $keep), left as is."
                continue
            }
            set feed [[lindex [signal_iterms [lindex $chain 0] in] 0] getNet]
            set keep_in [lindex [signal_iterms [lindex $chain $k] in] 0]
            $keep_in disconnect
            $keep_in connect $feed
            foreach inst [lrange $chain 0 [expr {$k - 1}]] {
                set net [[lindex [signal_iterms $inst out] 0] getNet]
                odb::dbInst_destroy $inst
                if {[llength [$net getITerms]] == 0 && [llength [$net getBTerms]] == 0} {
                    odb::dbNet_destroy $net
                }
            }
            puts "\[INFO\] ferisc: SRAM clock chain $head: [llength $chain] -> [expr {[llength $chain] - $k}] delay buffers (fed by [$feed getName])."
        }
        odb::dbIntProperty_create $block $prop $keep
    }
}

namespace eval ferisc_cts {
    proc driven {net} {
        if {$net eq "NULL"} { return 0 }
        if {[llength [$net getBTerms]] > 0} { return 1 }
        foreach it [$net getITerms] {
            if {[$it isOutputSignal]} { return 1 }
        }
        return 0
    }

    proc cts_cell {inst} {
        set name [$inst getName]
        return [expr {[string match "clkbuf_*" $name] || [string match "clkload*" $name] || [string match "delaybuf_*" $name]}]
    }

    # The and2 cells whose output clocks latches (GATE pins), directly or,
    # after CTS, through the tree CTS built on that output: the FIFO word
    # clock gates.
    proc clock_gates {} {
        set gates {}
        foreach inst [[ord::get_db_block] getInsts] {
            if {[[$inst getMaster] getName] ne "sg13cmos5l_and2_1"} { continue }
            set x [$inst findITerm X]
            if {$x eq "NULL" || [$x getNet] eq "NULL"} { continue }
            foreach it [[$x getNet] getITerms] {
                if {[[$it getMTerm] getName] eq "GATE" || ([$it isInputSignal] && [cts_cell [$it getInst]])} {
                    lappend gates $inst
                    break
                }
            }
        }
        return $gates
    }

    # A net that the clock tree drives: the clock port itself or the output
    # of a cell CTS added.
    proc on_tree {net} {
        if {[llength [$net getBTerms]] > 0} { return 1 }
        foreach it [$net getITerms] {
            if {[$it isOutputSignal] && [cts_cell [$it getInst]]} { return 1 }
        }
        return 0
    }

    proc reconnect {} {
        set fed {}
        set dropped {}
        foreach inst [clock_gates] {
            set net [[$inst findITerm A] getNet]
            if {![driven $net]} {
                lappend dropped $inst
            } elseif {[on_tree $net]} {
                lappend fed $inst
            }
        }
        if {[llength $dropped] == 0} {
            puts "\[INFO\] ferisc: [llength $fed] FIFO clock gates on the clock tree, none left undriven."
            return
        }
        if {[llength $fed] == 0} {
            puts "\[WARNING\] ferisc: no FIFO clock gate on the clock tree, nothing to reconnect to."
            return
        }
        foreach inst $dropped {
            lassign [$inst getLocation] x y
            set best ""
            set best_d 0
            foreach other $fed {
                lassign [$other getLocation] ox oy
                set d [expr {abs($ox - $x) + abs($oy - $y)}]
                if {$best eq "" || $d < $best_d} { set best $other; set best_d $d }
            }
            set net [[$best findITerm A] getNet]
            set a [$inst findITerm A]
            set old [$a getNet]
            if {$old ne "NULL"} { $a disconnect }
            $a connect $net
            if {$old ne "NULL" && [llength [$old getITerms]] == 0 && [llength [$old getBTerms]] == 0} {
                odb::dbNet_destroy $old
            }
            puts "\[WARNING\] ferisc: CTS left [$inst getName]/A undriven; connected to [$net getName] (clock of [$best getName], [expr {$best_d / 1000.0}] um away)."
        }
    }
}

if {[info exists ::env(STEP_ID)] && $::env(STEP_ID) eq "OpenROAD.ResizerTimingPostCTS"} {
    if {[catch {ferisc_cts::reconnect} ferisc_err]} {
        puts "\[WARNING\] ferisc: FIFO clock gate check failed, design left as is: $ferisc_err"
    }
}

if {[info exists ::env(STEP_ID)] && $::env(STEP_ID) eq "OpenROAD.ResizerTimingPostCTS"} {
    set ferisc_keep 22
    if {[info exists ::env(FERISC_SRAM_CLK_KEEP)]} { set ferisc_keep $::env(FERISC_SRAM_CLK_KEEP) }
    if {[catch {ferisc_eco::bypass $ferisc_keep} ferisc_err]} {
        puts "\[WARNING\] ferisc: SRAM clock bypass failed, design left as is: $ferisc_err"
    }
}

if {[info exists ::env(STEP_ID)] && [string match "OpenROAD.ResizerTiming*" $::env(STEP_ID)]} {
    if {[catch {
        set ferisc_locked 0
        foreach ferisc_inst [[ord::get_db_block] getInsts] {
            set ferisc_name [$ferisc_inst getName]
            if {![string match "clkbuf_*" $ferisc_name] && ![string match "delaybuf_*" $ferisc_name] && ![string match "clkload*" $ferisc_name]} { continue }
            if {[$ferisc_inst getPlacementStatus] eq "PLACED"} { $ferisc_inst setPlacementStatus FIRM }
            if {[$ferisc_inst getPlacementStatus] eq "FIRM"} { incr ferisc_locked }
        }
        puts "\[INFO\] ferisc: $ferisc_locked clock tree cells kept in place for timing repair."
    } ferisc_err]} {
        puts "\[WARNING\] ferisc: clock tree cells not kept in place: $ferisc_err"
    }
}

if {[info exists ::env(STEP_ID)] && [string match "OpenROAD.ResizerTiming*" $::env(STEP_ID)]} {
    set ferisc_sram_clk [get_pins -quiet {*imem_*sram/A_CLK}]
    if {[llength $ferisc_sram_clk] > 0} {
        set ferisc_hold 0.25
        if {[info exists ::env(CLOCK_UNCERTAINTY_CONSTRAINT)]} { set ferisc_hold $::env(CLOCK_UNCERTAINTY_CONSTRAINT) }
        set ferisc_extra 0.25
        if {[info exists ::env(FERISC_SRAM_HOLD_EXTRA)]} { set ferisc_extra $::env(FERISC_SRAM_HOLD_EXTRA) }
        set ferisc_hold [expr {$ferisc_hold + $ferisc_extra}]
        set_clock_uncertainty -hold $ferisc_hold $ferisc_sram_clk
        puts "\[INFO\] ferisc: hold uncertainty $ferisc_hold ns at [llength $ferisc_sram_clk] SRAM clock pins for timing repair."
    } else {
        puts "\[WARNING\] ferisc: SRAM clock pins not found, no extra hold margin on the SRAM inputs."
    }
    set ferisc_bank_gate {}
    if {[catch {
        foreach ferisc_net [get_nets -quiet {*held_even* *held_odd*}] {
            foreach ferisc_pin [get_pins -quiet -of_objects $ferisc_net] {
                if {[get_property $ferisc_pin direction] ne "output"} { continue }
                set ferisc_cell [get_full_name [get_cells -of_objects $ferisc_pin]]
                set ferisc_gate [get_pins -quiet "$ferisc_cell/GATE"]
                if {[llength $ferisc_gate] > 0} { lappend ferisc_bank_gate $ferisc_gate }
            }
        }
    } ferisc_err]} {
        puts "\[WARNING\] ferisc: FIFO master latch clock pins not looked up: $ferisc_err"
        set ferisc_bank_gate {}
    }
    if {[llength $ferisc_bank_gate] > 0} {
        set ferisc_hold 0.25
        if {[info exists ::env(CLOCK_UNCERTAINTY_CONSTRAINT)]} { set ferisc_hold $::env(CLOCK_UNCERTAINTY_CONSTRAINT) }
        set ferisc_extra 0.10
        if {[info exists ::env(FERISC_FIFO_HOLD_EXTRA)]} { set ferisc_extra $::env(FERISC_FIFO_HOLD_EXTRA) }
        set ferisc_hold [expr {$ferisc_hold + $ferisc_extra}]
        foreach ferisc_gate $ferisc_bank_gate {
            set_clock_uncertainty -hold $ferisc_hold $ferisc_gate
        }
        puts "\[INFO\] ferisc: hold uncertainty $ferisc_hold ns at [llength $ferisc_bank_gate] FIFO master latch clock pins for timing repair."
    } else {
        puts "\[WARNING\] ferisc: FIFO master latch clock pins not found, no extra hold margin on the FIFO writes."
    }
    set ferisc_read_clk {}
    if {[catch {
        set ferisc_word_q {}
        foreach ferisc_cell [get_cells -quiet -hierarchical -filter "ref_name == sg13cmos5l_dlhq_1"] {
            set ferisc_q [get_pins -quiet "[get_full_name $ferisc_cell]/Q"]
            if {[llength $ferisc_q] == 0} { continue }
            set ferisc_qnet [get_full_name [get_nets -of_objects $ferisc_q]]
            if {[string match "*held_even*" $ferisc_qnet] || [string match "*held_odd*" $ferisc_qnet]} { continue }
            lappend ferisc_word_q $ferisc_q
        }
        if {[llength $ferisc_word_q] > 0} {
            foreach ferisc_end [get_fanout -from $ferisc_word_q -endpoints_only -flat] {
                set ferisc_cell [get_full_name [get_cells -of_objects $ferisc_end]]
                set ferisc_clk_pin [get_pins -quiet "$ferisc_cell/CLK"]
                if {[llength $ferisc_clk_pin] > 0} { lappend ferisc_read_clk $ferisc_clk_pin }
            }
        }
    } ferisc_err]} {
        puts "\[WARNING\] ferisc: FIFO read flops not looked up: $ferisc_err"
        set ferisc_read_clk {}
    }
    if {[llength $ferisc_read_clk] > 0} {
        set ferisc_hold 0.25
        if {[info exists ::env(CLOCK_UNCERTAINTY_CONSTRAINT)]} { set ferisc_hold $::env(CLOCK_UNCERTAINTY_CONSTRAINT) }
        set ferisc_extra 0.12
        if {[info exists ::env(FERISC_FIFO_READ_HOLD_EXTRA)]} { set ferisc_extra $::env(FERISC_FIFO_READ_HOLD_EXTRA) }
        set ferisc_hold [expr {$ferisc_hold + $ferisc_extra}]
        set ferisc_read_clk [lsort -unique $ferisc_read_clk]
        foreach ferisc_clk_pin $ferisc_read_clk {
            set_clock_uncertainty -hold $ferisc_hold $ferisc_clk_pin
        }
        puts "\[INFO\] ferisc: hold uncertainty $ferisc_hold ns at [llength $ferisc_read_clk] flops that read the FIFO word latches, for timing repair."
    } else {
        puts "\[WARNING\] ferisc: flops that read the FIFO word latches not found, no extra hold margin on the FIFO reads."
    }
}
