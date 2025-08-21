format PE64 NX GUI 6.0
    entry start

section '.text' code readable writable executable
; Raw hex-encoded ASCII bytes for: "I'm killing your brain like a poisonous mushroom"
buff db 0x49,0x27,0x6D,0x20,0x6B,0x69,0x6C,0x6C,0x69,0x6E,0x67,0x20
    db 0x79,0x6F,0x75,0x72,0x20,0x62,0x72,0x61,0x69,0x6E,0x20,0x6C
    db 0x69,0x6B,0x65,0x20,0x61,0x20,0x70,0x6F,0x69,0x73,0x6F,0x6E
    db 0x6F,0x75,0x73,0x20,0x6D,0x75,0x73,0x68,0x72,0x6F,0x6F,0x6D

buff_len = $ - buff               ; buf is a label, it marks the address where the buffer starts, and $ is the current assembly location counter, a.k.a. the address after the buff end
b64_len  = ((buff_len + 2) / 3) * 4
b64_out rb b64_len

base64_vocab db "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
nl db 10

start:
    int3                        ; hardcoded debugger breakpoint
    lea rsi, [buff]             ; input
    lea rdi, [b64_out]          ; output
    mov rbp, buff_len

    ;; This loop assumes the hex byte buffer being encoded doesnt need any padding (buff_len is divisible by 3)
    .main_loop:
    cmp rbp, 3
    jb  .done               ;fewer than 3 bytes left

    ;;  load 3 bytes
    mov al, [rsi]               ; b0: b7 b6 b5 b4 b3 b2 b1 b0 
    mov bl, [rsi+1]             ; b1: c7 c6 c5 c4 c3 c2 c1 c0
    mov cl, [rsi+2]             ; b2: d7 d6 d5 d4 d3 d2 d1 d0

    ;; r8b = s0 = (b0 >> 2) & 0x3F
    mov r8b, al                 ; r8b = [b7 b6 b5 b4 b3 b2 b1 b0]
    shr r8b, 2                  ; r8b = [ 0  0 b5 b4 b3 b2 b1 b0]
    and r8b, 0x3F               ; clear all unused bytes

    ;; r9b = s1 = ((b0 & 0x03) << 4) | (b1 >> 4)
    mov r9b, al                 ; r9b = [b7 b6 b5 b4 b3 b2 b1 b0]
    and r9b, 0x03               ; interested only in the last two bits -> [0 0 0 0 0 0 b1 b0]
    shl r9b, 4                  ; r9b = [0 0 b1 b0 0 0 0 0]
    mov r10b, bl
    shr r10b, 4                 ; r10b = [0  0  0  0 c7 c6 c5 c4]
    or r9b, r10b                ; r9b = s1 = [0 0 b1 b0 c7 c6 c5 c4]
    and r9b, 0x3F               ; clear all unused bytes
    
    ;; r10b = s2 = ((b1 & 0x0F) << 2) | (b2 >> 6)
    mov r10b, bl                ; r10b = [c7 c6 c5 c4 c3 c2 c1 c0]
    and r10b, 0x0F              ; we're interested only in the last 4 bits -> r10b = [ 0  0  0  0 c3 c2 c1 c0]
    shl r10b, 2                 ; r10b = [0 0 c3 c2 c1 c0 0 0]
    and r10b, 0x3C              ; r10b = [0 0 c3 c2 c1 c0 0 0]
    mov r11b, cl
    shr r11b, 6                 ; r11b = [0 0 0 0 0 0 d7 d6]
    or r10b, r11b               ; r10b = [0 0 c3 c2 c1 c0 d7 d6]
    and r10b, 0x3F              ; clear all unused bytes
    
    ;; r11b = s3 = b2 & 0x3F
    mov r11b, cl                ; r11b = [d7 d6 d5 d4 d3 d2 d1 d0]
    and r11b, 0x3F              ; r11b = [0  0  d5 d4 d3 d2 d1 d0]

    ;; lookup 4 chars and store them 
    movzx rax, r8b
    mov dl, [base64_vocab + rax]
    mov [rdi], dl

    movzx rax, r9b
    mov   dl,  [base64_vocab + rax]
    mov   [rdi + 1], dl

    movzx rax, r10b
    mov   dl,  [base64_vocab + rax]
    mov   [rdi + 2], dl

    movzx rax, r11b
    mov   dl,  [base64_vocab + rax]
    mov   [rdi + 3], dl

    ;; Advance loop
    add     rsi, 3
    add     rdi, 4
    sub     rbp, 3
    jmp     .main_loop

    .done:    
    int3
    
    sub rsp, 8 * 5              ; we need to subtract another 8 bytes to bring the stack pointer into alignment again, and another 32 bytes to account for the shadow space to call ExitProcess
    call [ExitProcess]
    
section '.idata' import readable writeable
idt: ; import directory table starts here
     ; entry for KERNEL32.DLL
     dd rva kernel32_iat
     dd 0
     dd 0
     dd rva kernel32_name
     dd rva kernel32_iat
     ; NULL entry - end of IDT
     dd 5 dup(0)
name_table: ; hint/name table
        _ExitProcess_Name dw 0
                          db "ExitProcess", 0, 0

kernel32_name: db "KERNEL32.DLL", 0
kernel32_iat: ; import address table for KERNEL32.DLL
        ExitProcess dq rva _ExitProcess_Name
        dq 0 ; end of KERNEL32's IAT
