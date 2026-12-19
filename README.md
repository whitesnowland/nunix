# nunix

Um sistema operacional **Unix-like desenvolvido do zero em Rust**, direcionado à arquitetura **RISC-V 64-bit (`riscv64`)** com boot *bare-metal* puro (sem firmware intermediário, rodando em `qemu-system-riscv64 -machine virt -bios none`).

> Projeto educacional focado em entender profundamente como um sistema operacional Unix funciona por dentro — desde o primeiro ciclo da CPU em *Machine Mode* até memória virtual, processos isolados, sistema de arquivos baseado em inodes e um shell interativo em *User Mode*.

## Características Planejadas

- **Arquitetura:** RISC-V 64-bit (`riscv64gc-unknown-none-elf`), `#![no_std]` / `#![no_main]`
- **Boot do zero:** ponto de entrada em Assembly em `0x80000000` (M-mode) com transição manual para Supervisor Mode (S-mode)
- **Driver serial:** UART 16550 via MMIO
- **Traps e multitarefa:** tratamento de exceções, interrupções de timer e escalonador preemptivo
- **Memória virtual:** alocador de páginas físicas (4 KiB) e paginação **Sv39** (3 níveis)
- **Processos e Syscalls Unix:** isolamento em U-mode e interface `ecall` (`fork`, `exec`, `wait`, `exit`, `open`, `read`, `write`, `close`, `pipe`, `dup`)
- **Sistema de arquivos (`nunixfs`):** layout Unix clássico (Superbloco, Inodes, Bitmap e Blocos de Dados) sobre `virtio-blk`
- **Userland:** programas isolados (`init`, `sh`, `ls`, `cat`, `echo`, `wc`)

## Roadmap

- [x] **Fase 0** — Ambiente isolado em container (Colima + Rust `riscv64` + QEMU)
- [ ] **Fase 1** — Boot bare-metal em Assembly, transição M-mode → S-mode e UART
- [ ] **Fase 2** — Traps, exceções e interrupções de timer
- [ ] **Fase 3** — Alocador de memória física e paginação Sv39 (MMU)
- [ ] **Fase 4** — Processos, *context switch*, User Mode e escalonador
- [ ] **Fase 5** — Syscalls Unix (`ecall`)
- [ ] **Fase 6** — Driver `virtio-blk`, Buffer Cache e sistema de arquivos `nunixfs`
- [ ] **Fase 7** — Userland e shell interativo (`sh`)

## Documentação

Toda a arquitetura, diagramas de fluxo e contratos de funções estão documentados na [**Wiki do projeto**](./wiki/README.md):

1. [Arquitetura, Privilégios e Fluxo de Boot](./wiki/01-arquitetura-e-boot.md)
2. [Roadmap e Mapa Geral de Chamadas](./wiki/02-roadmap-e-mapa-de-chamadas.md)
3. [Sistema de Arquivos (`nunixfs`)](./wiki/03-sistema-de-arquivos.md)
4. [Ambiente de Desenvolvimento em Container (Colima + QEMU)](./wiki/04-ambiente-container.md)

## Ambiente de Desenvolvimento (Container)

Todo o build e emulação rodam em um container Linux (via Docker / Colima):

```bash
# Construir a imagem de desenvolvimento
docker build -t nunix-dev -f docker/Dockerfile .

# Entrar no container com o repositório montado em /workspace
docker run --rm -it -v "$(pwd):/workspace" nunix-dev bash
```

## Estrutura do Projeto

```text
nunix/
├── wiki/       # Documentação de arquitetura e mapas de chamadas
├── docker/     # Ambiente containerizado (Rust riscv64 + QEMU)
├── kernel/     # Núcleo do sistema operacional (em desenvolvimento)
├── user/       # Programas de espaço de usuário (planejado)
└── tools/      # Ferramentas auxiliares como mkfs (planejado)
```
