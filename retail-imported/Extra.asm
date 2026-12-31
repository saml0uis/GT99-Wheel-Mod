; Private 0.9.3 lab. This code follows the existing GT Auto module.
; The caller supplies a separate table of checked imported car ids.
; No transition is granted by the title prefix alone.
padTo macro delta
 db (4096+delta - ($-beginWheel)) dup(0cch)
endm
padTo 0
; on entry flags from comparison with gt2-
je useClassic
mov r10,rcx
mov r11,rdx
call permits
jnz useNo
xor ecx,ecx
go 0121cc69h
useClassic:
mov r10,rcx
mov r11,rdx
call permits
jnz useNo
add rcx,4
go 0121cc43h
useNo:
go 0121cc79h

padTo 96
je classicLines
mov r10,rbp
mov r11,rbx
call permits
jnz noLines
mov r15,rdx
mov r12,r8
mov r13,r9
mov rcx,r12
go 0113dc3bh
classicLines:
mov r10,rbp
mov r11,rbx
call permits
jnz noLines
lea r14,[rbp+4]
go 0113dbc3h
noLines:
go 0113dbeah

padTo 192
je oldPurchase
mov r10,rcx
mov r11,rax
call permits
jnz forbid
mov r13,rdx
mov [rsp+48h],r9
mov rbp,r8
mov rdx,rbp
mov r8,r13
mov edi,-1
mov r12d,dword ptr [rsp+320h]
xor r14d,r14d
go 012d528eh
oldPurchase:
mov r10,rcx
mov r11,rax
call permits
jnz forbid
add rcx,4
go 012d51a8h
forbid:
go 012d51d0h

padTo 320
; The normal Shop.work already validated the imported car. Keep its own
; generated setup on first fit, or the exact old setup when it exists.
cmp edi,-1
jne classicFit
mov eax,dword ptr [rsp+320h]
mov [rbx],eax
go 012d5555h
classicFit:
mov rdx,rbp
add rdx,30h
go 012d5520h

padTo 368
; Once the normal charge has succeeded only replace the wheel word
; when this owned car already had a set-up.
cmp edi,-1
jne publishNative
cmp byte ptr [rax+r15+0aah],0
je publishNative
mov ecx,dword ptr [rsp+320h]
mov dword ptr [rax+r15+0abh],ecx
go 012d55ceh
publishNative:
mov byte ptr [rax+r15+0aah],1
go 012d55b0h

padTo 480
cmp eax,[rcx]
mov r14,[rsp+108h]
; Wheel retrieval for the menu and garage.
je ordinaryTrim
mov r10,rcx
mov r11,rdx
call permits
jnz noTrim
go 0122c2c7h
ordinaryTrim:
go 0122c2b6h
noTrim:
go 0122c2f9h

padTo 544
cmp dword ptr [rcx],02d327467h
je oldGarage
mov r10,rcx
mov r11,rdx
call permits
jnz noGarage
go 01313d37h
oldGarage:
go 01313d20h
noGarage:
go 01313cafh

padTo 608
; Race. This is only the imported vehicle return. The result already
; contains the recipient car built by the stock evaluator.
xor r12d,r12d
cmp byte ptr [r13+1fch],1
jne noRoad
mov eax,[r13+1fdh]
and eax,0ffffe0ffh
jz noRoad
mov [rsp+68h],eax
inc r12d
noRoad:
xor r13d,r13d
go 011dd99bh

padTo 704
; r10 = id, r11 = length. Do not read pointers outside this call.
; Fixed stride rows are a length byte and up to 63 ASCII bytes.
permits:
push rax
push rdx
push rcx
cmp r11,63
ja rejected
db 048h,08dh,015h
dd stateBase - (wheelBase + ($ - beginWheel) + 4)
mov eax,[rdx+8]
lea rdx,[rdx+rax+4096]
mov ecx,[rdx]
nextMask:
test ecx,ecx
jz rejected
dec ecx
lea rax,[rcx*8]
lea rax,[rdx+rax*8+4]
cmp byte ptr [rax],r11b
jne nextMask
push rcx
mov ecx,r11d
nextId:
mov dl,[r10+rcx-1]
cmp dl,[rax+rcx]
jne mismatch
dec ecx
jnz nextId
pop rcx
jmp finished
mismatch:
pop rcx
db 048h,08dh,015h
dd stateBase - (wheelBase + ($ - beginWheel) + 4)
mov eax,[rdx+8]
lea rdx,[rdx+rax+4096]
jmp nextMask
rejected:
or eax,1
finished:
pop rcx
pop rdx
pop rax
ret

; Render-only sub-key. The simulation still reads the unchanged car at sub 0.
padTo 864
mov qword ptr [rsp+200h],04f566361h
mov rax,[rsp+2150h]
cmp qword ptr [rax+18h],0
je homeCar
mov r10,r13
mov r11,r15
call permits
jnz homeCar
mov dword ptr [rsp+204h],1
homeCar:
go 01fd5f65h
padTo 960
mov dword ptr [rsp+28h],0
mov rax,[rsp+2150h]
cmp qword ptr [rax+18h],0
je homeTex
mov r10,r8
mov r11,r9
call permits
jnz homeTex
mov dword ptr [rsp+28h],1
homeTex:
go 01fd6225h
padTo 1056
test dil,dil
jnz retainRim
mov r10,[rsp+180h]
mov r11,[rsp+188h]
call permits
jz retainRim
lock dec qword ptr [r15]
go 01fd64deh
retainRim:
go 01fd64f3h

; Rebuilds of the imported car's garage setup normally drop the
; wheel word. Preserve the existing cosmetic field only, after
; successful presentation and before copying the returned tune.
padTo 1216
mov rax,[rsp+0a8h]
cmp byte ptr [rax+0aah],1
jne leaveAsIs
mov eax,[rax+0abh]
mov [rsp+0b4h],eax
leaveAsIs:
lea rcx,[rdi+50h]
lea rdx,[rsp+0b4h]
go 0113669eh
