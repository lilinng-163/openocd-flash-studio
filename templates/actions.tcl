# Runtime arguments are literal data. Only custom --command / --script executes user Tcl.
set usage {flash [flash|verify|read|erase|probe|reset|halt|resume|server|custom]
  --firmware PATH          External ELF/AXF, Intel HEX, S-record or BIN
  --address NUMBER         BIN base or memory range start
  --length BYTES           Range length, decimal or 0x hex
  --output PATH            New binary file for read
  --verify / --no-verify   Verify after flash
  --reset / --no-reset     Reset and run after flash
  --command TCL            Tcl for custom action (repeatable)
  --script PATH            Source a custom Tcl file
  --help                   Show this message}
set count [env OFS_ARGC 0]
set custom_override 0
for {set i 1} {$i <= $count} {incr i} {
    set arg [env OFS_ARG_$i]
    set opt [string tolower [string trimleft $arg -]]
    if {$arg eq "--help" || $arg eq "-h" || $arg eq "-Help"} {
        echo $usage
        shutdown
        return
    }
    if {$i == 1 && ![string match "-*" $arg]} {
        set job(action) $arg
        continue
    }
    if {![string match "-*" $arg]} {error "Expected an option, got: $arg"}
    switch -- $opt {
        verify - reset {set job($opt) 1}
        no-verify {set job(verify) 0}
        no-reset {set job(reset) 0}
        action - firmware - address - length - output - command - script {
            incr i
            if {$i > $count} {error "Missing value for $arg"}
            set value [env OFS_ARG_$i]
            if {$opt eq "command" || $opt eq "script"} {
                if {!$custom_override} {set job(command) ""; set custom_override 1}
                if {$opt eq "script"} {set value [list source $value]}
                append job(command) $value "\n"
            } else {set job($opt) $value}
        }
        default {error "Unknown option: $arg. Use --help"}
    }
}

proc studio_number {name value} {
    if {![regexp {^(0[xX][0-9a-fA-F]+|0|[1-9][0-9]*)$} $value]} {
        error "$name requires decimal or 0x hexadecimal"
    }
    return $value
}

set offset {}
switch -- $job(action) {
    flash - verify {
        if {![file isfile $job(firmware)] || [file size $job(firmware)] == 0} {
            error "Supply an existing non-empty --firmware PATH"
        }
        switch -- [string tolower [file extension $job(firmware)]] {
            .bin {lappend offset [studio_number --address $job(address)]}
            .elf - .axf - .hex - .ihex - .s19 - .srec - .mot {}
            default {error "Unsupported firmware format: $job(firmware)"}
        }
    }
    erase - read {
        studio_number --address $job(address)
        studio_number --length $job(length)
        if {$job(length) == 0} {error "Range length must be positive"}
        if {$job(action) eq "read" && ($job(output) eq "" || [file exists $job(output)])} {
            error "Supply a new output file with --output"
        }
    }
    custom {if {[string trim $job(command)] eq ""} {error "Supply --command or --script"}}
    halt - resume - reset - probe - server {}
    default {error "Unknown action: $job(action). Use --help"}
}
source [file join $studio_dir flash.cfg]
if {[env OFS_RESET_OVERRIDE ""] ne ""} {
    eval [env OFS_RESET_OVERRIDE]
}

proc studio_init {} {
    global job
    set need_retry 0
    set err ""
    if {[catch {init} err]} {
        set need_retry 1
    } elseif {[catch {target names} tnames] == 0} {
        foreach t $tnames {
            if {[catch {$t was_examined} examined] == 0 && !$examined} {
                set need_retry 1
                set err "Target $t examination failed"
                break
            }
        }
    }
    if {$need_retry} {
        set retry_file [env OFS_RETRY_FILE ""]
        if {$retry_file ne "" && [info exists job(auto_reset)] && $job(auto_reset) eq "1" && [env OFS_RESET_OVERRIDE ""] eq ""} {
            catch {
                set f [open $retry_file w]
                puts $f "connect_assert_srst"
                close $f
            }
        }
        error $err
    }
}

switch -- $job(action) {
    flash {
        studio_init
        reset init
        echo "** Programming Started **"
        set res [flash write_image erase $job(firmware) {*}$offset]
        if {$res ne ""} {echo $res}
        echo "** Programming Finished **"
        if {$job(verify)} {
            echo "** Verify Started **"
            set res [verify_image $job(firmware) {*}$offset]
            if {$res ne ""} {echo $res}
            echo "** Verified OK **"
        }
        if {$job(reset)} {
            echo "** Resetting Target **"
            catch {poll off}
            reset run
        }
    }
    verify {
        studio_init
        reset halt
        echo "** Verify Started **"
        set res [verify_image $job(firmware) {*}$offset]
        if {$res ne ""} {echo $res}
        echo "** Verified OK **"
    }
    erase {
        studio_init
        reset init
        echo "** Erasing Range **"
        set res [flash erase_address $job(address) $job(length)]
        if {$res ne ""} {echo $res}
        echo "** Erase Finished **"
    }
    read {
        studio_init
        halt
        echo "** Reading Memory **"
        set res [dump_image $job(output) $job(address) $job(length)]
        if {$res ne ""} {echo $res}
        echo "** Read Finished: $job(output) **"
    }
    reset {studio_init; echo "** Resetting Target **"; catch {poll off}; reset run}
    halt {studio_init; halt; echo "** Target Halted **"}
    resume {studio_init; echo "** Resuming Target **"; catch {poll off}; resume}
    probe {
        studio_init
        set res [targets]
        if {$res ne ""} {echo $res}
        set res [flash banks]
        if {$res ne ""} {echo $res}
    }
    server {
        studio_init
        catch {reset halt}
        echo "** GDB Server Ready (port 3333) **"
        return
    }
    custom {eval $job(command)}
}
shutdown
