[← Anterior: 03. Sistema de Arquivos](./03-sistema-de-arquivos.md) | [Voltar ao Índice](./README.md)

# 04. Ambiente de Desenvolvimento em Container (Colima + QEMU)

Para manter o macOS limpo e garantir um ambiente 100% reproduzível (independente de versão do sistema operacional host), toda a compilação e emulação do `nunix` roda dentro de um **container Linux** gerenciado via **Colima**.

## Arquitetura do Ambiente

```mermaid
flowchart LR
    Host["macOS (Editor + Git + pasta nunix/)"] -->|"Volume montado (/workspace)"| Colima["Colima (VM Linux)"]
    Colima --> Container["Container nunix-dev"]
    Container --> Rust["cargo / rustc (target: riscv64gc-unknown-none-elf)"]
    Container --> Tools["llvm-tools (objdump, readelf) + gdb-multiarch"]
    Container --> QEMU["qemu-system-riscv64 (-machine virt -bios none -nographic)"]
```

## O que a imagem do container precisa conter

1. **Base Linux enxuta** (ex: `debian:bookworm-slim` ou `ubuntu:24.04`)
2. **Rust (`rustup`)** com:
   - Target bare-metal: `riscv64gc-unknown-none-elf`
   - Componente `llvm-tools-preview` (para inspecionar o binário ELF gerado)
3. **QEMU para RISC-V:** pacote `qemu-system-misc` (fornece `qemu-system-riscv64`)
4. **Ferramentas opcionais de debug:** `gdb-multiarch`, `binutils-riscv64-linux-gnu`

## Fluxo de Uso no Dia a Dia

1. Garantir que o Colima está ativo no macOS (`colima status` / `colima start`).
2. Construir a imagem do container (`docker build`) uma única vez.
3. Montar a pasta do projeto `nunix/` dentro do container (`/workspace`), de modo que você edita os arquivos normalmente no macOS e compila/roda no container:
   - Compilar o kernel (`cargo build --target riscv64gc-unknown-none-elf`)
   - Executar no emulador (`qemu-system-riscv64 -machine virt -bios none -nographic -kernel ...`)
   - Sair do QEMU no terminal: `Ctrl-A` seguido de `X`

---

[← Anterior: 03. Sistema de Arquivos](./03-sistema-de-arquivos.md) | [Voltar ao Índice](./README.md)
