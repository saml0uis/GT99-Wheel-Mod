; GT Auto wheel list only. Retail 0.9.3 Windows x64. Five string adapters and one state adapter.
; No stack use, imports, globals, new heap ownership or off-thread activity.
; RDI = native unsigned wheel ID. RCX = existing return storage.
; Keep each original call site for shadow space, lifetime and unwind semantics.
; Fixed lab table layout in the separate read-only .wlabels section.
option casemap:none
wheelBase equ 03673000h
labelBase equ wheelBase + 01000h
upper equ 02b2b7d0h
rowBytes equ 512
.code
beginWheel label byte

go macro target
 db 0e9h
 dd target - (wheelBase + ($ - beginWheel) + 4)
endm

; Every item is a u32 address and four checked UTF-8 fields.
; Unmatched IDs retain their original native function and arguments.
adapter macro field, fallback
 local scan,next,miss
 db 04ch,08dh,015h
 dd labelBase - (wheelBase + ($ - beginWheel) + 4) ; lea r10, [table]
 mov r11d, [r10]
 add r10, 16
scan:
 test r11d,r11d
 jz miss
 cmp edi,[r10]
 jne next
 mov r8d,[r10+4+field*124]
 lea rdx,[r10+8+field*124]
 go upper
next:
 add r10,rowBytes
 dec r11d
 jmp scan
miss:
 go fallback
endm

adapter 0,upper                  ; .maker string, drives Q/E grouping
db (96 - ($-beginWheel)) dup(0cch)
adapter 1,0113d810h              ; .name
db (192 - ($-beginWheel)) dup(0cch)
adapter 2,0113d6e0h              ; .sub
db (288 - ($-beginWheel)) dup(0cch)
adapter 3,02b2eea0h              ; .Blocked(String), otherwise the native clone
db (384 - ($-beginWheel)) dup(0cch)
; Only new IDs go to native Blocked construction. No custom enum writes.
mov rax,08000000000000000h
db 04ch,08dh,015h
dd labelBase - (wheelBase + ($ - beginWheel) + 4)
mov r11d,[r10]
add r10,16
checkRow:
 test r11d,r11d
 jz unchanged
 cmp edi,[r10]
 je preview
 add r10,rowBytes
 dec r11d
 jmp checkRow
preview:
 go 0111d1dch
unchanged:
 go 0111d1a5h
; Key::fmt receives a private temporary Key; change its display-only finish.
; This selects the full-size thumbnail. The id, shop word and fit never change.
db (480 - ($-beginWheel)) dup(0cch)
db 04ch,08dh,015h
dd labelBase - (wheelBase + ($ - beginWheel) + 4)
mov r11d,[r10]
add r10,16
checkPicture:
 test r11d,r11d
 jz formatPicture
 cmp edi,[r10]
 je picture
 add r10,rowBytes
 dec r11d
 jmp checkPicture
picture:
 cmp dword ptr [rcx+10h],078h
 jne formatPicture
 mov dword ptr [rcx+10h],070h
formatPicture:
 go 015fa3a0h
; Wheels::lay. Restrict only the tagged private 48 x 49 preview layers.
; At entry, stock validated dimensions and source Arc<Vec<u8>> length 0x2400.
; Keep the engine's unmodified copy and return paths. Do not write any pixel.
db (576 - ($-beginWheel)) dup(0cch)
lea r12,[r13*4]             ; original row stride in bytes
cmp r13,48
jne regular
cmp dword ptr [rcx+1ch],49
jne regular
cmp qword ptr [rcx+10h],9408
jne regular
mov r10,[rcx+8]
cmp dword ptr [r10+9216],0355747h  ; GW5 marker outside sampled picture
jne regular
mov r11,[rdx+18h]
cmp dword ptr [r11+9208],0355747h
jne retainBase
mov r10d,[r10+9220]
test r10d,r10d              ; zero = lining, hidden on any custom selection
jz regular
cmp r10d,[r11+9212]
je regular
retainBase:
 mov esi,1
 go 01ffc560h
regular:
 go 01ffc537h
end
