use core::arch::{asm, global_asm};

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

unsafe extern "C" {
    fn kernel_main() -> !;
}

#[unsafe(no_mangle)]
pub extern "C" fn m_mode_init() -> ! {
    unsafe {
        // 1. Selecionar Supervisor Mode (0b01 nos bits 11..12) em mstatus.MPP
        let mut mstatus: usize;
        asm!("csrr {}, mstatus", out(reg) mstatus);
        mstatus &= !(0b11 << 11);
        mstatus |= 0b01 << 11;
        asm!("csrw mstatus, {}", in(reg) mstatus);

        // 2. Definir kernel_main como destino do mret (mepc)
        asm!("csrw mepc, {}", in(reg) kernel_main as *const () as usize);

        // 3. Garantir MMU desligada por enquanto (satp = 0)
        asm!("csrw satp, zero");

        // 4. Delegar exceções e interrupções para o S-mode
        asm!("csrw medeleg, {}", in(reg) 0xffffusize);
        asm!("csrw mideleg, {}", in(reg) 0xffffusize);

        // 5. Liberar acesso à memória física para o S-mode (PMP)
        asm!("csrw pmpaddr0, {}", in(reg) 0x3f_ffff_ffff_ffffusize);
        asm!("csrw pmpcfg0, {}", in(reg) 0xfusize);

        // 6. Descer de M-mode para S-mode e saltar para kernel_main!
        asm!("mret", options(noreturn));
    }
}