BITS 64

struc shared_memory
    .enabled: resb 1
    .pad:     resb 7
    .set:     resq 1
    .get:     resq 1
    .spoof:   resq 1
    .why:     resq 1
endstruc

data:
    push rbx

    movabs rbx, 0x1151721933

    test byte [rbx + shared_memory.enabled], 1
    jz .original

    mov r10, [rbx + shared_memory.spoof]
    test r10, r10
    jz .original

    mov eax, [r10]
    mov [rdx], eax

    mov eax, [r10 + 4]
    mov [rdx + 4], eax

    mov eax, [r10 + 8]
    mov [rdx + 8], eax

    mov rax, rdx
    pop rbx
    ret

.original:
    mov r11, [rbx + shared_memory.get]
    pop rbx
    jmp r11