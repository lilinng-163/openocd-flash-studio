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

switch -- $job(action) {
    flash {
        init
        reset init
        flash write_image erase $job(firmware) {*}$offset
        if {$job(verify)} {verify_image $job(firmware) {*}$offset}
        if {$job(reset)} {reset run}
    }
    verify {init; reset halt; verify_image $job(firmware) {*}$offset}
    erase {init; reset init; flash erase_address $job(address) $job(length)}
    read {init; halt; dump_image $job(output) $job(address) $job(length)}
    reset {init; reset run}
    halt {init; halt}
    resume {init; resume}
    probe {init; targets; flash banks}
    server {init; return}
    custom {eval $job(command)}
}
shutdown
