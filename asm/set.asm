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
    push rdi
    sub rsp, 0x38

    movabs rbx, 0x1151721933

    mov rdi, [rbx + shared_memory.spoof]
    test rdi, rdi
    jz .return

    mov eax, [rdx]
    mov [rdi], eax

    mov eax, [rdx + 4]
    mov [rdi + 4], eax

    mov eax, [rdx + 8]
    mov [rdi + 8], eax

    test byte [rbx + shared_memory.enabled], 1
    jz .return

    mov rdx, [rbx + shared_memory.why]

.return:
    mov r11, [rbx + shared_memory.set]

    add rsp, 0x38
    pop rdi
    pop rbx
    jmp r11