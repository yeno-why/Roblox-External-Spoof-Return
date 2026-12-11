BITS 64

struc shared_memory
    .enabled: resb 1
    .pad:     resb 7
    .set:     resq 1
    .get:     resq 1
    .real:    resq 1
    .spoof:   resq 1
endstruc

data:
    push rbx

    movabs rbx, 0x1151721933

    test byte [rbx + shared_memory.enabled], 1
    jz .return

    mov r10, [rbx + shared_memory.real]
    test r10, r10
    jz .return

    mov eax, [r10]
    mov [rdx], eax     ; r

    mov eax, [r10 + 4]
    mov [rdx + 4], eax ; g

    mov eax, [r10 + 8]
    mov [rdx + 8], eax ; b

    mov rax, rdx
    pop rbx
    ret

.return:
    mov r11, [rbx + shared_memory.get]
    pop rbx
    jmp r11