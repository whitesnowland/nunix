FROM rust:slim-bookworm

# Emulador QEMU para RISC-V e debugger multi-arquitetura
RUN apt-get update && apt-get install -y --no-install-recommends \
    qemu-system-misc \
    gdb-multiarch \
    && rm -rf /var/lib/apt/lists/*

# Target bare-metal e ferramentas LLVM (objdump, readelf)
RUN rustup target add riscv64gc-unknown-none-elf \
    && rustup component add llvm-tools

WORKDIR /workspace