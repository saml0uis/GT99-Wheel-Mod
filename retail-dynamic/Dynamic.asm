; The old native callers use the exact same ZF convention as the lookup.
; Clear ZF = unsupported. The callback stores no game pointers.
padTo 704
permits:
 push rax
 mov eax,1
 call enterRim
 pop rax
 ret

; Only a non-stock draw actually reaches this point. Both decoded records
; are owned by the current load_car frame. On failure drop the hub normally.
canPay:
 push rax
 mov eax,4
 call enterRim
 pop rax
 ret
padTo 800
push rax
mov r10,[rsp+188h]
mov r11,[rsp+190h]
mov eax,2
call enterRim
pop rax
jz fitted
lock dec qword ptr [r15]
go 01fd64deh
fitted:
go 01fd64f3h

; gt2_wheels has two callers. A hub lookup wants only one texture.
; A menu requests all designs once for the original native browser.
padTo 896
lea r10,[rsp+68h]
xor r11d,r11d
db 048h,08dh,005h
dd 01ffc66ch - (wheelBase + ($ - beginWheel) + 4)
cmp [rsp+0e8h],rax
jne isMenu
mov r11d,edi
isMenu:
mov eax,3
call enterRim
jnz nativeShop
mov rax,08000000000000004h
mov [rsp+60h],rax
go 01ffc378h
nativeShop:
mov dword ptr [rsp+28h],0
go 01ffc359h

padTo 1024
oldPurchase:
mov r10,rcx
mov r11,rax
call canPay
jnz short forbid
; Stock CarId::from_code and fitted-wheel, price, debit and setup paths.
add rcx,4
sub rax,4
mov r13,rdx
mov rdx,rax
mov [rsp+48h],r9
mov rbp,r8
db 0e8h
dd 015c0760h - (wheelBase + ($ - beginWheel) + 4)
test al,1
jz short forbid
mov edi,edx
go 012d524ah
forbid:
go 012d51d0h

; KEEP_SETUP

padTo 1408
; mode in eax, input pair in r10/r11, frame only for draw mode.
enterRim:
 push rbp
 mov rbp,rsp
 and rsp,-16
 sub rsp,100h
 mov [rsp+20h],rcx
 mov [rsp+28h],rdx
 mov [rsp+30h],r8
 mov [rsp+38h],r9
 mov [rsp+40h],r10
 mov [rsp+48h],r11
 mov [rsp+50h],eax
 movaps [rsp+60h],xmm0
 movaps [rsp+70h],xmm1
 movaps [rsp+80h],xmm2
 movaps [rsp+90h],xmm3
 movaps [rsp+0a0h],xmm4
 movaps [rsp+0b0h],xmm5
 db 048h,08bh,005h
 dd stateBase+16 - (wheelBase + ($ - beginWheel) + 4)
 test rax,rax
 jnz readyRim
 call linkRim
 test rax,rax
 jz linkMissing
 db 048h,089h,005h
 dd stateBase+16 - (wheelBase + ($ - beginWheel) + 4)
readyRim:
 mov ecx,[rsp+50h]
 mov rdx,[rsp+40h]
 mov r8,[rsp+48h]
 lea r9,[rbp+18h]
 cmp ecx,4
 jne doRim
 mov r9d,[rbp+340h]
doRim:
 call rax
linkMissing:
 cmp eax,1
 mov rcx,[rsp+20h]
 mov rdx,[rsp+28h]
 mov r8,[rsp+30h]
 mov r9,[rsp+38h]
 mov r10,[rsp+40h]
 mov r11,[rsp+48h]
 movaps xmm0,[rsp+60h]
 movaps xmm1,[rsp+70h]
 movaps xmm2,[rsp+80h]
 movaps xmm3,[rsp+90h]
 movaps xmm4,[rsp+0a0h]
 movaps xmm5,[rsp+0b0h]
 mov rsp,rbp
 pop rbp
 ret

; Resolve only the manager's file under the absolute game folder.
; LOAD_LIBRARY_SEARCH_SYSTEM32 for dependencies, never a cwd/PATH search.
linkRim:
 sub rsp,528h
 xor ecx,ecx
 lea rdx,[rsp+20h]
 mov r8d,512
 db 0ffh,015h
 dd 03647818h - (wheelBase + ($ - beginWheel) + 4)
 cmp eax,512
 jae linkBad
findDir:
 test eax,eax
 jz linkBad
 dec eax
 cmp word ptr [rsp+rax*2+20h],92
 jne findDir
 lea rdx,[rsp+rax*2+20h]
 db 04ch,08dh,005h
 dd rimPath - ($+4)
copySuffix:
 movzx ecx,byte ptr [r8]
 mov [rdx],cx
 inc r8
 add rdx,2
 test ecx,ecx
 jne copySuffix
 lea rcx,[rsp+20h]
 xor edx,edx
 mov r8d,800h
 db 0ffh,015h
 dd 03647830h - (wheelBase + ($ - beginWheel) + 4)
 test rax,rax
 jz linkBad
 mov rcx,rax
 db 048h,08dh,015h
 dd rimSymbol - ($+4)
 db 0ffh,015h
 dd 03647828h - (wheelBase + ($ - beginWheel) + 4)
 jmp linkDone
linkBad:
 xor eax,eax
linkDone:
 add rsp,528h
 ret
rimSymbol db "rim_v3",0
rimPath db "\RIMS\renderer\rims03.dll",0

; Display only. Do not change the saved word, charge or the GT2 path.
; On entering both sites the car ID comparison flags are live.
padTo 2304
je tileClassic
mov r10,rcx
mov r11,r8
call permits
jnz tileOriginal
mov rsi,rdx
mov rdi,rax
go 0113e025h
tileClassic:
go 0113dffeh
tileOriginal:
go 0113e168h

padTo 2432
je garageClassic
; This is a loop over the entire garage. Only decode when fitted.
cmp byte ptr [r15+42h],0
je garageDefault
cmp dword ptr [r15+43h],0
je garageDefault
mov r10,rcx
mov r11,rdx
call permits
jnz garageDefault
go 012f2dd7h
garageClassic:
go 012f2dc2h
garageDefault:
go 012f2cd2h
