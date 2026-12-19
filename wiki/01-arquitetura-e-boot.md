[← Voltar ao Índice](./README.md) | [Próximo: 02. Roadmap e Mapa de Chamadas →](./02-roadmap-e-mapa-de-chamadas.md)

# 01. Arquitetura, Privilégios e Fluxo de Boot

## Níveis de Privilégio no RISC-V

A CPU RISC-V possui 3 modos de operação. **Todos executam instruções na mesma velocidade** — a diferença entre eles é isolamento e controle de hardware, não desempenho:

| Modo | Sigla | Papel no `nunix` |
| :--- | :--- | :--- |
| **Machine Mode** | M-mode | Onde a CPU acorda no reset. Usado apenas por ~20–30 instruções iniciais para configurar o básico e descer para S-mode (e delegar traps/interrupções). |
| **Supervisor Mode** | S-mode | Onde o **Kernel** vive 99,99% do tempo. Aqui a MMU (paginação Sv39) funciona e todo o controle de memória, processos, drivers e sistema de arquivos acontece. |
| **User Mode** | U-mode | Onde os **programas comuns** (`init`, `sh`, `ls`, etc.) rodam, totalmente isolados em seu próprio espaço de memória virtual. |

## O que acontece ao ligar a máquina?

Em um computador físico, a CPU inicia em um endereço fixo (**Reset Vector**) que aponta para a **BootROM** de fábrica, que carrega firmware/bootloader (ex: OpenSBI + U-Boot) até colocar o kernel na RAM.

No QEMU com `-machine virt -bios none`, o emulador faz o papel mínimo da BootROM: carrega o binário ELF do `nunix` diretamente no início da RAM (`0x80000000`) e inicia a CPU nesse endereço em **M-mode**.

## Mapa de Memória da Placa Virtual (`qemu-virt`)

Os periféricos no RISC-V são acessados via **MMIO** (*Memory-Mapped I/O*): ler ou escrever em endereços específicos conversa diretamente com o hardware.

| Endereço Físico | Tamanho / Região | Componente |
| :--- | :--- | :--- |
| `0x0200_0000` | 64 KiB | **CLINT** (Timer local e interrupções de software) |
| `0x0C00_0000` | 4 MiB | **PLIC** (Controlador de interrupções externas) |
| `0x1000_0000` | 4 KiB | **UART 16550** (Porta serial — entrada/saída de texto) |
| `0x1000_1000` | 4 KiB | **VirtIO MMIO** (Disco virtual `virtio-blk` e outros dispositivos) |
| `0x8000_0000` | 128 MiB (padrão) | **RAM** (onde o código do `nunix`, `.bss`, stack e páginas livres vivem) |

## Mapa de Chamadas da Inicialização (Fase 1)

Fluxo comportamental desde o primeiro ciclo da CPU até o primeiro texto impresso no terminal (sem detalhes de implementação):

```mermaid
flowchart TD
    A["Reset da CPU em 0x80000000 (M-mode)"] --> B["_start (Assembly)"]
    B -->|"Seleciona core 0, configura sp (stack) e zera .bss"| C["m_mode_init() -> ! (Rust, M-mode)"]
    C -->|"Configura PMP, delega traps/interrupções para S-mode, define mepc = kernel_main e executa mret"| D["kernel_main() -> ! (Rust, S-mode)"]
    D --> E["uart_init() -> ()"]
    E --> F["uart_write_str(s: &str) -> ()"]
    F --> G["loop infinito / próximo subsistema"]
```

### Contratos das Funções da Fase 1

| Função | Camada | Parâmetros | Retorno | Comportamento esperado |
| :--- | :--- | :--- | :--- | :--- |
| `_start` | `arch/boot` (Asm) | Nenhum | Nunca retorna | Estaciona núcleos secundários, aponta `sp` para o topo da stack inicial, zera `.bss` e salta para `m_mode_init`. |
| `m_mode_init` | `arch/boot` (Rust) | Nenhum | `!` (nunca retorna) | Prepara a transição de privilégio (M-mode → S-mode), libera acesso à RAM via PMP, delega exceções/interrupções e executa `mret` saltando para `kernel_main`. |
| `kernel_main` | `main.rs` (Rust) | Nenhum | `!` (nunca retorna) | Ponto de entrada principal do kernel em S-mode. Inicializa os subsistemas em ordem (UART, traps, memória, processos, FS). |
| `uart_init` | `drivers/uart` | Nenhum | `()` | Configura o controlador serial UART 16550 em `0x1000_0000` (tamanho de palavra, FIFO e interrupções). |
| `uart_putc` | `drivers/uart` | `byte: u8` | `()` | Aguarda o transmissor ficar pronto e escreve 1 byte no registrador de dados da UART. |
| `uart_write_str` | `drivers/uart` | `s: &str` | `()` | Envia cada byte de uma string UTF-8 via `uart_putc`. |

---

[← Voltar ao Índice](./README.md) | [Próximo: 02. Roadmap e Mapa de Chamadas →](./02-roadmap-e-mapa-de-chamadas.md)
