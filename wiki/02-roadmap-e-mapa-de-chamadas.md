[← Anterior: 01. Arquitetura e Boot](./01-arquitetura-e-boot.md) | [Índice](./README.md) | [Próximo: 03. Sistema de Arquivos →](./03-sistema-de-arquivos.md)

# 02. Roadmap e Mapa Geral de Chamadas

Este documento descreve a evolução do `nunix` por fases e o mapa comportamental de chamadas entre os subsistemas.

## Fases do Projeto

| Fase | Nome | Objetivo |
| :--- | :--- | :--- |
| **Fase 0** | Ambiente em Container | Subir container via Colima com Rust (`riscv64gc-unknown-none-elf`) e `qemu-system-riscv64`. |
| **Fase 1** | Boot & UART | Boot bare-metal em `0x80000000`, transição M-mode → S-mode e saída de texto via UART (`println!`). |
| **Fase 2** | Traps & Timer | Vetor de traps (`stvec`), salvar/restaurar registradores e interrupções periódicas de timer. |
| **Fase 3** | Memória (Física & Sv39) | Alocador de páginas físicas (4 KiB), paginação de 3 níveis (Sv39), ativação da MMU (`satp`) e heap do kernel. |
| **Fase 4** | Processos & User Mode | Estrutura `Process`, troca de contexto (*context switch*), entrada em U-mode e escalonador preemptivo. |
| **Fase 5** | Syscalls Unix | Despachante `ecall` com `write`, `read`, `exit`, `fork`, `exec`, `wait`, `pipe`, `dup`. |
| **Fase 6** | Disco & `nunixfs` | Driver `virtio-blk`, buffer cache, inodes, diretórios, tabela de arquivos abertos e utilitário `mkfs`. |
| **Fase 7** | Userland & Shell | Compilar programas isolados em U-mode (`init`, `sh`, `ls`, `cat`, `echo`, `wc`) carregados do disco. |

---

## Mapa Geral do Ciclo de Vida do Sistema

```mermaid
flowchart LR
    Boot["Fase 1: Boot + UART"] --> Traps["Fase 2: Traps + Timer"]
    Traps --> MM["Fase 3: Alocador + MMU Sv39"]
    MM --> Proc["Fase 4: Processos + Scheduler"]
    Proc --> Syscall["Fase 5: Syscalls Unix (ecall)"]
    Syscall --> FS["Fase 6: VirtIO-Blk + nunixfs"]
    FS --> Shell["Fase 7: init -> sh (User Mode)"]
```

---

## Mapas de Chamadas por Subsistema (Contratos)

### Fase 2 — Traps e Interrupções

```mermaid
flowchart TD
    HW["Exceção ou Interrupção da CPU"] --> TV["trap_vector (Asm)"]
    TV -->|"Salva registradores em TrapFrame"| TH["trap_handler(tf: &mut TrapFrame) -> ()"]
    TH -->|"scause = Timer"| TTick["timer_tick() -> ()"]
    TH -->|"scause = Syscall (ecall de U-mode)"| Sys["syscall_dispatch(tf: &mut TrapFrame) -> ()"]
    TH -->|"scause = Exceção fatal"| Panic["kernel_panic / kill_process"]
    TTick --> Ret["Restaura registradores e executa sret"]
    Sys --> Ret
```

### Fase 3 — Gerenciamento de Memória

| Função | Parâmetros | Retorno | Comportamento esperado |
| :--- | :--- | :--- | :--- |
| `frame_init` | `start: PhysAddr, end: PhysAddr` | `()` | Registra todas as páginas físicas livres (4 KiB) disponíveis após o binário do kernel. |
| `frame_alloc` | Nenhum | `Option<PhysAddr>` | Reserva e devolve o endereço físico de uma página livre de 4 KiB (zerada). |
| `frame_free` | `addr: PhysAddr` | `()` | Devolve uma página física de 4 KiB para a lista de páginas livres. |
| `mmu_map` | `root: &mut PageTable, va: VirtAddr, pa: PhysAddr, flags: PteFlags` | `Result<(), MmError>` | Mapeia um endereço virtual para um endereço físico na árvore Sv39 (3 níveis). |
| `mmu_activate` | `root: PhysAddr` | `()` | Escreve o endereço da tabela raiz no registrador `satp` e limpa o TLB (`sfence.vma`). |

### Fase 4 e 5 — Processos e Syscalls

```mermaid
flowchart TD
    U["Programa em U-mode (ex: sh)"] -->|"Instrução ecall (a7 = nº syscall, a0..a5 = args)"| TV["trap_vector"]
    TV --> SD["syscall_dispatch(tf: &mut TrapFrame)"]
    SD --> S1["sys_read(fd, buf, len) -> isize"]
    SD --> S2["sys_write(fd, buf, len) -> isize"]
    SD --> S3["sys_fork() -> isize"]
    SD --> S4["sys_exec(path, argv) -> isize"]
    SD --> S5["sys_wait(status_ptr) -> isize"]
    SD --> S6["sys_exit(code) -> !"]
    SD --> S7["sys_pipe(fds_ptr) -> isize"]
    S1 & S2 & S3 & S4 & S5 & S7 -->|"Grava retorno em tf.a0"| Ret["sret (volta para U-mode)"]
```

| Função | Parâmetros | Retorno | Comportamento esperado |
| :--- | :--- | :--- | :--- |
| `proc_spawn` | `elf_bytes: &[u8]` | `Result<Pid, ProcError>` | Cria novo processo com tabela de páginas própria, carrega segmentos ELF e coloca na fila `Runnable`. |
| `schedule` | Nenhum | `!` | Loop principal do escalonador: escolhe o próximo processo `Runnable` e chama `context_switch`. |
| `context_switch` | `old: *mut Context, new: *const Context` | `()` | Em Assembly: salva registradores *callee-saved* do contexto atual e carrega os do próximo. |

---

[← Anterior: 01. Arquitetura e Boot](./01-arquitetura-e-boot.md) | [Índice](./README.md) | [Próximo: 03. Sistema de Arquivos →](./03-sistema-de-arquivos.md)
