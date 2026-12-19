# Wiki do `nunix`

Bem-vindo à documentação do **nunix** — um sistema operacional Unix-like desenvolvido do zero em **Rust** (com o mínimo necessário de Assembly no boot e na troca de contexto), voltado para aprendizado profundo de sistemas operacionais.

## Decisões de Projeto

- **Arquitetura alvo:** RISC-V 64-bit (`riscv64gc-unknown-none-elf`)
- **Emulação:** QEMU (`qemu-system-riscv64 -machine virt -bios none`)
- **Boot:** Bare-metal puro em Machine Mode (`0x80000000`), com transição manual para Supervisor Mode (S-mode)
- **Ambiente de desenvolvimento:** Container Linux (via **Colima**) contendo a toolchain Rust bare-metal e o QEMU
- **Filosofia:** Unix clássico (processos isolados com memória virtual, syscalls `fork`/`exec`/`wait`/`pipe`, sistema de arquivos baseado em inodes e "tudo é arquivo")

## Regras de Desenvolvimento

1. Todo código-fonte do `nunix` é digitado e montado manualmente pelo autor (sem geração automática direta nos arquivos de código).
2. Cada etapa de implementação é dividida em **uma função única e clara por vez**.
3. Antes de implementar qualquer módulo, o comportamento geral (fluxo de chamadas, parâmetros e retornos) é mapeado conceitualmente com diagramas.

## Estrutura Lógica de Pastas Planejada

```text
nunix/
├── wiki/                   # Documentação conceitual, arquitetura e mapas de chamadas
├── docker/                 # Dockerfile e scripts do container (Rust + QEMU via Colima)
├── kernel/                 # Núcleo do sistema operacional (S-mode / boot M-mode)
│   ├── src/
│   │   ├── arch/           # Código dependente da CPU (RISC-V: boot, traps, MMU, context switch)
│   │   ├── drivers/        # Drivers de hardware (UART 16550, VirtIO Block)
│   │   ├── mm/             # Gerenciamento de memória física (páginas) e virtual (Sv39)
│   │   ├── proc/           # Processos, tabela de processos e escalonador
│   │   ├── syscall/        # Despachante e implementação das syscalls Unix
│   │   ├── fs/             # Buffer cache, inodes, diretórios e descritores de arquivo
│   │   └── main.rs         # Ponto de entrada do kernel em Rust
│   └── linker.ld           # Script do linker (posiciona o kernel em 0x80000000)
├── user/                   # Programas de espaço de usuário (U-mode: init, sh, ls, cat, echo, wc)
└── tools/                  # Ferramentas auxiliares que rodam no host/container (ex: mkfs)
```

## Índice da Wiki

1. [Arquitetura, Privilégios e Fluxo de Boot](./01-arquitetura-e-boot.md)
2. [Roadmap e Mapa Geral de Chamadas](./02-roadmap-e-mapa-de-chamadas.md)
3. [Sistema de Arquivos (`nunixfs`)](./03-sistema-de-arquivos.md)
4. [Ambiente de Desenvolvimento em Container (Colima + QEMU)](./04-ambiente-container.md)
