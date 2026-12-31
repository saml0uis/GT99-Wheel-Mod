; GT Auto wheel list only. Retail 0.9.3 Windows x64. Five string adapters and one state adapter.
; One transient view and cursor pair for this single-menu lab. No retained game pointers.
; RDI = native unsigned wheel ID. RCX = existing return storage.
; Keep each original call site for shadow space, lifetime and unwind semantics.
; Fixed lab table layout in the separate read-only .wlabels section.
option casemap:none
wheelBase equ 03673000h
stateBase equ wheelBase + 01000h
labelBase equ wheelBase + 02000h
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
 cmp dword ptr [r10+4+field*124],0
 je miss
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

adapter 0,upper                  ; .maker string, original for native rows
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
 ; Native state for active rows, blocked only for directory controls.
 cmp byte ptr [r10+504],1
 je unchanged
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
 cmp byte ptr [r10+505],1
 jne formatPicture
 dec dword ptr [rcx+10h]
formatPicture:
 go 015fa3a0h
; Wheels::lay. Restrict only the tagged private 48 x 49 preview layers.
; At entry, stock validated dimensions and source Arc<Vec<u8>> length 0x2400.
; Keep the engine's unmodified copy and return paths. Do not write any pixel.
db (576 - ($-beginWheel)) dup(0cch)
lea r12,[r13*4]             ; original row stride in bytes
cmp r13,64
je testCarrier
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
jmp retainBase
retainBase:
 mov esi,1
 go 01ffc560h
regular:
 go 01ffc537h
; View table: count, previous/next generation, makers, find, back, title and caption.
; Each filtered position stores {native row, optional drill-down view offset}.
; Only two indices are mutable. No pointers or ownership cross calls.
view macro
 db 04ch,08dh,015h
 dd labelBase - (wheelBase + ($ - beginWheel) + 4)
 db 04ch,08dh,01dh
 dd stateBase - (wheelBase + ($ - beginWheel) + 4)
endm
active macro
 view
 mov r11d,[r11]
 add r10,r11
endm
db (800 - ($-beginWheel)) dup(0cch)
; Reset view at open_wheels, preserving stock initial selection on the test garage.
view
mov esi,[r10+4]
mov [r11],esi
mov dword ptr [r11+4],0
mov rsi,[rax+0308h]
go 0183fff7h

db (928 - ($-beginWheel)) dup(0cch)
; MenuAction inside the open wheel sheet, no interception outside this sheet.
mov r9,[r14+0308h]
test cl,1
jnz vanilla
cmp r13b,2
je backView
cmp r13b,3
je prevTitle
cmp r13b,4
je nextTitle
cmp r13b,6
je byMaker
cmp r13b,7
je byLetter
cmp r13b,1
je drill
cmp r13b,5
je drill
test r13b,r13b
jz movement
; Ignore wheel-scroll and pointer clicks on this controller-only experiment.
stay:
go 0183b0ffh
vanilla:
go 01839699h
prevTitle:
mov eax,4
jmp switchView
nextTitle:
mov eax,8
jmp switchView
byMaker:
mov eax,12
jmp switchView
byLetter:
mov eax,16
jmp switchView
backView:
mov eax,20
switchView:
active
mov eax,[r10+rax]
test eax,eax
jnz changeView
cmp r13b,2
je vanilla
jmp stay
drill:
view
mov eax,[r11]
add r10,rax
mov eax,[r11+4]
cmp eax,[r10]
jae stay
mov eax,[r10+132+rax*8]
test eax,eax
jz vanilla
changeView:
view
mov [r11],eax
add r10,rax
xor eax,eax
mov qword ptr [rdi+0b0h],0
jmp setSelection
movement:
view
mov eax,[r11]
add r10,rax
mov eax,[r11+4]
cmp bpl,0
je moveUp
cmp bpl,1
je moveDown
xor edx,edx
mov ecx,6
div ecx
mov eax,[r11+4]
cmp bpl,2
jne moveRight
test edx,edx
jz stay
dec eax
jmp setSelection
moveRight:
cmp edx,5
je stay
inc eax
jmp setSelection
moveUp:
cmp eax,6
jb stay
sub eax,6
jmp setSelection
moveDown:
add eax,6
cmp eax,[r10]
jb setSelection
mov eax,[r10]
dec eax
setSelection:
cmp eax,[r10]
jae stay
mov edx,[r10+128+rax*8]
cmp rdx,r9
jae stay
mov [r11+4],eax
mov [rdi+0a8h],rdx
xor edx,edx
mov ecx,6
div ecx
mov ecx,[rdi+0b0h]
cmp ecx,eax
cmova ecx,eax
lea edx,[rcx+4]
cmp eax,edx
jbe saveTop
lea ecx,[rax-4]
saveTop:
mov [rdi+0b0h],rcx
jmp stay

db (1728 - ($-beginWheel)) dup(0cch)
; Title heading. The native text function receives UTF-8 and length.
active
lea rax,[r10+32]
mov [rsp+20h],rax
mov qword ptr [rsp+38h],0
mov qword ptr [rsp+30h],1
mov eax,[r10+24]
mov [rsp+28h],rax
go 01840b44h

db (1984 - ($-beginWheel)) dup(0cch)
; Existing maker banner or active filter caption.
active
cmp dword ptr [r10+28],0
je keepMaker
lea rax,[r10+64]
mov [rsp+20h],rax
mov eax,[r10+28]
mov [rsp+28h],rax
jmp banner
keepMaker:
movups xmmword ptr [rsp+20h],xmm0
banner:
lea rax,[r14+043e60000h]
go 01840c91h

db (2240 - ($-beginWheel)) dup(0cch)
view
mov ebp,[r11+4]
mov r11d,[r11]
add r10,r11
lea rax,[rbp+1]
mov [rsp+1b0h],rax
mov eax,[r10]
go 01840ce6h

db (2496 - ($-beginWheel)) dup(0cch)
; first visible grid index in r11, preserve it
mov rdi,[r15+8]
lea rdx,[rdi+rdi]
lea r11,[rdx+rdx*2]
db 04ch,08dh,015h
dd stateBase - (wheelBase + ($ - beginWheel) + 4)
mov eax,[r10]
db 04ch,08dh,015h
dd labelBase - (wheelBase + ($ - beginWheel) + 4)
mov eax,[r10+rax]
go 01840e05h

db (2752 - ($-beginWheel)) dup(0cch)
; Resolve only a checked visible cell. Retain logical index for the cursor.
active
cmp ecx,[r10]
jae emptyCell
mov eax,[r10+128+rcx*8]
cmp rax,rdx
jae emptyCell
imul rbx,rax,136
add rbx,[r13+0300h]
mov r10,[rsp+58h] ; preserve live Page reference
go 01840ffeh
emptyCell:
go 0184191ch

db (3008 - ($-beginWheel)) dup(0cch)
active
mov eax,[r10]
go 0184161ch

db (3264 - ($-beginWheel)) dup(0cch)
; Read-only index rows show their own native two-line text in place of artwork.
cmp rcx,[r13+0300h]
go 01841283h

db (3520 - ($-beginWheel)) dup(0cch)
; Actions and unrenderable rows present factory trim, no fictitious kit.
view
cmp edi,[r10+8]
jb realWheel
xor edi,edi
realWheel:
mov [rsi+80h],edi
go 0111d275h
db (3568 - ($-beginWheel)) dup(0cch)
testCarrier:
 cmp dword ptr [rcx+1ch],81
 jne regular
 cmp qword ptr [rcx+10h],20736
 jne regular
 mov rdi,[rcx+8]
 cmp dword ptr [rdi+20480],0375747h
 jne regular
 mov eax,[rdi+20484]
 cmp eax,3
 ja retainBase
 mov r11,[rdx+18h]
 cmp dword ptr [r11+9208],0355747h
 jne retainBase
 mov ecx,[r11+9212]
 db 04ch,08dh,015h
 dd labelBase - (wheelBase + ($ - beginWheel) + 4)
 cmp ecx,[r10]
 jae retainBase
 shl ecx,9
 mov ecx,[r10+rcx+524]
 test ecx,ecx
 jz retainBase
 lea rsi,[r10+rcx]
 mov esi,[rsi+rax*4]
 add rsi,r10
 mov ecx,2560
 rep movsq
 jmp retainBase
db (3728 - ($-beginWheel)) dup(0cch)
; Anchor the All grid on the game's own fitted row on opening.
db 04ch,08dh,01dh
dd stateBase - (wheelBase + ($ - beginWheel) + 4)
mov [r11+4],esi
mov [rcx+0a8h],rsi
go 018400c1h
end