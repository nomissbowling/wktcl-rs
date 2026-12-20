# must exec as .tcl script

wm geometry . 800x600+800+200
console eval { wm geometry . 160x80+0+0 } ;# columns x rows

puts $tcl_platform(pointerSize) ;# => 8
puts [info nameofexecutable]

# set mod_p {/prj/_Pkgs/Rust/hoge_tcl.dll}
# set mod_t {Hogetcl}
set mod_p {/prj/Rust/wktcl-rs/target/release/wk_tcl.dll}
set mod_t {Wktcl}

puts [clock format [file mtime $mod_p] -format {%Y-%m-%d %H:%M:%S}]

button .b0 -text {loaded} -command {tk_messageBox -message [info loaded]}
pack .b0

# .b0 configure -command { tk_messageBox -message [load $mod_p $mod_t] }
button .b1 -text {load} -command {tk_messageBox -message [load $mod_p $mod_t]}
pack .b1

# .b0 configure -command { tk_messageBox -message [unload $mod_p] }
button .b2 -text {unload} -command {tk_messageBox -message [unload $mod_p]}
pack .b2

# (test on tcltk-8.6.14)
# \tcltk86\bin\wish (wish)
# \tcltk86\bin\tkcon.tkapp (console)
# \tcltk86\bin\tclsh (sh)

# console eval {

# consoleinterp eval [...]

puts [interp aliases]
puts [interp aliases {}]

puts [info loaded]
puts [info loaded {}]
puts [load $mod_p $mod_t]
puts [info loaded]
puts [info loaded {}]

puts [info commands hello]
puts [info commands iadd]
puts [info commands oadd]

puts [hello] ;# => Hello Rust
puts [iadd]  ;# => Hello, default iadd: 2 !
puts [iadd 3]  ;# => Hello, default iadd: 4 !
puts [iadd 3 5]  ;# => Hello, default iadd: 8 !
puts [iadd 3 5 abc]  ;# => Hello, abc: 8 !

puts [iadd 2 3 "\u3042"] ;# => Hello, あ: 5 !
puts [iadd 2 3 [format %c 0x3042]] ;# => Hello, あ: 5 !
puts [iadd 2 3 [encoding convertfrom utf-8 "\xe3\x81\x82"]] ;# => Hello, あ: 5 !
puts [iadd 2 3 [encoding convertfrom utf-8 [binary format ccc 0xe3 0x81 0x82]]] ;# => Hello, あ: 5 !
puts [iadd 2 3 [encoding convertfrom utf-8 [binary format ccc {*}[list 0xe3 0x81 0x82]]]] ;# => Hello, あ: 5 !

puts [iadd 2 3 [encoding convertfrom utf-8 [binary format cccc {*}[list 0xc0 0xc1 0xf5 0xff]]]] ;# => illegal utf-8
puts [iadd 2 3 [encoding convertfrom utf-8 [binary format cccc {*}[list 0x80 0x80 0x80 0x80]]]] ;# => illegal utf-8
puts [iadd 2 3 [encoding convertfrom utf-8 [binary format cc {*}[list 0xe3 0x81]]]] ;# => illegal utf-8 short
puts [iadd 2 3 [encoding convertto utf-8 [encoding convertfrom utf-8 "\xe3\x81\x82"]]] ;# => illegal utf-8 short

# puts [iadd [expr {-65536*65536}] 3 {  }] ;# => wrong # args: should be "iadd expect i32: i32 i64 s"
# puts [iadd [expr {-65536*65536+1}] 3 {  }] ;# => Hello,   : 4 ! #
# puts [iadd [expr {65536*65536-1}] 3 {  }] ;# => Hello,   : 2 ! #
# puts [iadd [expr {-65536*32768+1}] 3 {  }] ;# => Hello,   : -2147483644 ! #
# puts [iadd [expr {-65536*32768}] 3 {  }] ;# => Hello,   : -2147483645 ! #
# puts [iadd [expr {-65536*32768-1}] 3 {  }] ;# => Hello,   : 2147483650 ! #

puts [oadd]  ;# => Hello, default oadd: 0 !
puts [oadd 3]  ;# => Hello, default oadd: 3 !
puts [oadd 3 5]  ;# => Hello, default oadd: 8 !
puts [oadd 3 5 def]  ;# => Hello, def: 8 !

puts [addl 3 {7 8 9} xyz] ;# => xyz {7 8 9} 3
puts [addl 3 {4 5 6}] ;# => default addl {4 5 6} 3
puts [addl 3] ;# => default addl {1 {2 3} 0} 3
puts [addl 3 [list 1 {2 3} 0]] ;# => default addl {1 {2 3} 0} 3
puts [addl 3 [list 1 [list 2 3] 0]] ;# => default addl {1 {2 3} 0} 3
puts [addl 3 [list 1 [list 2] 0]] ;# => default addl {1 2 0} 3
puts [addl 3 [list 1 [list] 0]] ;# => default addl {1 {} 0} 3
puts [addl 3 [list 1 {} 0]] ;# => default addl {1 {} 0} 3
puts [addl 3 [list 1 "" 0]] ;# => default addl {1 {} 0} 3
puts [addl 3 [list 1  0]] ;# => default addl {1 0} 3
puts [addl 3 [list 1 [list 2 [list 4 5] 3] 0]] ;# => default addl {1 {2 {4 5} 3} 0} 3
puts [addl 3 [list 1 [list 2 [list 4 [list 6 7] 5] 3] 0]] ;# => default addl {1 {2 {4 {6 7} 5} 3} 0} 3

puts [addd [dict create xx 33 yy ww zz 22] {7 8 9} [dict create abc def]] ;# => 33:ww:22\n{7 8 9}\n{abc def}
puts [addd {xx 33 yy ww zz 22} {7 8 9} [dict create abc def]] ;# => 33:ww:22\n{7 8 9}\n{abc def}
puts [addd {xx 33 yy ww zz 22} {7 8 9} {abc def}] ;# => 33:ww:22\n{7 8 9}\n{abc def}

set d [dict create name {Taro} age 25] ;# name Taro age 25
puts [dict get $d name] ;# Taro
dict set d city {Tokyo} ;# name Taro age 25 city Tokyo
dict set d age 26 ;# name Taro age 26 city Tokyo
if {[dict exists $d non]} {puts [dict get $d non]} else {puts {no entry non}} ;# no entry non
# dict remove $d city ;# name Taro age 26
# dict set d l role {admin} ;# name Taro age 26 city Tokyo l {role admin}
set d [dict remove $d city] ;# name Taro age 26
dict set d l role {admin} ;# name Taro age 26 l {role admin}
puts [dict get $d l role] ;# admin
set d [dict create name {Taro} age 25 d [dict create name {Taro} age 25]] ;# name Taro age 25 d {name Taro age 25}
puts [dict get $d d] ;# name Taro age 25
puts $d ;# name Taro age 25 d {name Taro age 25}

set l [list this is a pen] ;# this is a pen
puts [dict get $l a] ;# pen
puts [dict get $l this] ;# is
puts [lindex $l 2] ;# a

puts [info loaded]
puts [info loaded {}]
puts [unload $mod_p] ;# unload [lindex [split [lindex [info loaded] 0] { }] 0]
puts [info loaded]
puts [info loaded {}]

# }

puts "CUSTOM INFO:\n$custom_info" ;# when load and unload success
puts "TCL: $tcl_library"
puts "TK: $tk_library"

# puts [package names] ;# (long long output)
# puts [lsearch -all -inline -glob [package names] {*Tk*}] ;# Tktable Tk
# puts [lsearch -all -inline -glob [package names] {*Tcl*}] ;# TclOO Tcl TclCurl XOTcl
# puts [lsearch -all -inline -glob [package names] {*tcl*}] ;# (long long output)
# puts [join [lsearch -all -inline -glob [package names] {*Tcl*}] {-}] ;# TclOO-Tcl-TclCurl-XOTcl
# puts [join [lsearch -all -inline -regexp [package names] {(.*)Tcl(.*)}] {-}] ;# TclOO-Tcl-TclCurl-XOTcl
# puts [lsearch -all -inline -nocase -regexp [package names] {(.*)Tcl(.*)}] ;# (long long output)
# puts [lsearch -all -inline -nocase -exact -regexp [package names] {(.*)Tcl(.*)}] ;# (long long output)
# puts [lsearch -all -inline -nocase -exact -regexp [package names] {Tcl}] ;# (long long output)
# puts [lsearch -all -inline -nocase -exact [package names] {Tcl}] ;# Tcl

# package present TclCurl ;# package TclCurl is not present
# package versions TclCurl ;# 7.83.1
# package require TclCurl ;# 7.83.1
# package present TclCurl ;# 7.83.1
# package versions TclCurl ;# 7.83.1
# package forget TclCurl ;# (no output)
# package present TclCurl ;# package TclCurl is not present
# package versions TclCurl ;# 7.83.1

# package present NotExists ;# package NotExists is not present
# package versions NotExists ;# (no output)
# package require NotExists ;# can't find package NotExists
# package forget NotExists ;# (no output)

# puts $auto_path ;# (TCL_LIBRARY, TCL_LIBRARY/.., TCLLIBPATH, etc)

# (search auto_path and the first child of each path)
# (create pkgIndex.tcl and append to auto_path)
