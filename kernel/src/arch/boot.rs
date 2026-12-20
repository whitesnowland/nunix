use core::arch::global_asm;

global_asm!(
    r#"
    .section .text.init
    .global _start

_start:
    # 1. Só o núcleo 0 inicializa o kernel; os demais dormem
    csrr t0, mhartid
    bnez t0, .Lpark

    # 2. Aponta a pilha para o topo reservado no linker.ld
    la sp, _stack_top

    # 3. Zera toda a memória da seção .bss (byte a byte)
    la t0, _bss_start
    la t1, _bss_end
.Lbss_loop:
    bgeu t0, t1, .Lbss_done
    sb zero, 0(t0)
    addi t0, t0, 1
    j .Lbss_loop
.Lbss_done:

    # 4. Passa o bastão para a nossa função em Rust (Passo 1.4)
    call m_mode_init

    # 5. Loop seguro de espera
.Lpark:
    wfi
    j .Lpark
    "#
);
