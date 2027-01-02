; GT Auto uses the same prepared wheel template for all four titles.
; Keep the native GT2 setup ID on purchase. The title's old shop range
; is not a geometry test. No wheel can be sold without canPay.
padTo 0
mov r10,rcx
mov r11,rdx
call permits
jnz short useNo
xor ecx,ecx
go 0121cc69h
useNo:
go 0121cc79h

padTo 96
mov r10,rbp
mov r11,rbx
call permits
jnz noLines
mov r15,rdx
mov r12,r8
mov r13,r9
mov rcx,r12
go 0113dc3bh
noLines:
go 0113dbeah

padTo 192
je oldPurchase
mov r10,rcx
mov r11,rax
call canPay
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
