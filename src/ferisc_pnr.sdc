# ferisc constraints: LibreLane's default SDC, plus an exception for the
# write data of the FIFO latches and an earlier clock for the four program
# memory SRAMs.
#
# Used as PNR_SDC_FILE and SIGNOFF_SDC_FILE (src/config.json). Every OpenROAD
# PnR step and every STA step reads it right after loading the design, so
# apart from what follows the constraints are LibreLane's scripts/base.sdc.
#
# FIFO write data
# ---------------
# A FIFO word latch closes on the falling clock edge, and takes its data from
# one of two banks of master latches (even and odd words, held_even and
# held_odd in src/ferisc_ram.sv) that open on that same edge. STA therefore
# checks that the bank output holds after the edge. But the bank a closing
# word reads is never the one that opens then: the write pointer has moved to
# a word of the other parity, and it selects the bank through a register and
# a glitch-free gate. The data the word reads stays for at least one more
# whole cycle, so these hold checks cannot fail on silicon, and padding them
# with delay cells would only cost area and routing. Setup on the same paths
# stays checked. test/lockstep and the whole-chip tests stop on two writes in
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

source $::env(SCRIPTS_DIR)/base.sdc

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

if {[info exists ::env(STEP_ID)] && $::env(STEP_ID) eq "OpenROAD.ResizerTimingPostCTS"} {
    set ferisc_keep 22
    if {[info exists ::env(FERISC_SRAM_CLK_KEEP)]} { set ferisc_keep $::env(FERISC_SRAM_CLK_KEEP) }
    if {[catch {ferisc_eco::bypass $ferisc_keep} ferisc_err]} {
        puts "\[WARNING\] ferisc: SRAM clock bypass failed, design left as is: $ferisc_err"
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
}
