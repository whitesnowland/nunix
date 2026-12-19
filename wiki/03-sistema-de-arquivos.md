[← Anterior: 02. Roadmap e Mapa de Chamadas](./02-roadmap-e-mapa-de-chamadas.md) | [Índice](./README.md) | [Próximo: 04. Ambiente em Container →](./04-ambiente-container.md)

# 03. Sistema de Arquivos (`nunixfs`)

O `nunixfs` segue o modelo clássico do Unix (inspirado no Unix v6 / ext2): um disco visto como uma sequência linear de blocos de tamanho fixo (ex: 1 KiB ou 4 KiB), organizado em 4 regiões.

## Layout no Disco (`fs.img`)

```text
+------------+------------------+--------------------+---------------------+
| Superbloco | Tabela de Inodes | Bitmap de Livres   |   Blocos de Dados   |
+------------+------------------+--------------------+---------------------+
```

- **Superbloco:** Metadados globais do volume (assinatura/magic number, total de blocos, quantidade de inodes e bloco inicial de cada seção).
- **Tabela de Inodes:** Cada arquivo ou diretório é descrito por um **inode** (tipo, tamanho em bytes, contagem de links e ponteiros para blocos de dados). O nome do arquivo não fica no inode.
- **Bitmap de Blocos Livres:** Um bit por bloco de dados (`0` = livre, `1` = ocupado).
- **Blocos de Dados:** Conteúdo bruto dos arquivos e tabelas de entradas de diretórios (`[nome -> inode_id]`).

## Camadas de Acesso ao Disco

```mermaid
flowchart TD
    Sys["Syscalls: sys_open / sys_read / sys_write / sys_close"] --> FD["Tabela de Descritores (File / Pipe / Console)"]
    FD --> Path["Resolução de Caminhos: path_lookup(path: &str) -> Result<InodeId, FsError>"]
    Path --> Inode["Camada de Inodes: inode_read / inode_write / inode_alloc"]
    Inode --> Cache["Buffer Cache: bread(block: u32) -> &mut Block / bwrite(block: &Block)"]
    Cache --> Driver["Driver virtio-blk: blk_read / blk_write"]
    Driver --> HW["Disco virtual fs.img (VirtIO MMIO)"]
```

## Contratos Principais da Camada de Arquivos

| Função | Parâmetros | Retorno | Comportamento esperado |
| :--- | :--- | :--- | :--- |
| `blk_read` | `sector: u64, buf: &mut [u8]` | `Result<(), IoError>` | Envia requisição de leitura ao dispositivo `virtio-blk` e aguarda conclusão. |
| `blk_write` | `sector: u64, buf: &[u8]` | `Result<(), IoError>` | Envia requisição de escrita ao dispositivo `virtio-blk` e aguarda conclusão. |
| `bread` | `block_no: u32` | `BlockGuard` | Retorna o bloco da RAM se estiver em cache, ou lê do disco via `blk_read`. |
| `inode_read` | `ino: InodeId, offset: usize, buf: &mut [u8]` | `Result<usize, FsError>` | Lê até `buf.len()` bytes do arquivo a partir de `offset`, traduzindo para os blocos correspondentes. |
| `inode_write` | `ino: InodeId, offset: usize, data: &[u8]` | `Result<usize, FsError>` | Aloca novos blocos se necessário, grava os dados e atualiza o tamanho no inode. |
| `path_lookup` | `path: &str` | `Result<InodeId, FsError>` | Percorre os diretórios a partir da raiz `/` até encontrar o inode correspondente ao caminho. |

## Utilitário `mkfs`

Uma pequena ferramenta em Rust (em `tools/`) que roda no ambiente do container para formatar `fs.img` no formato `nunixfs` e copiar os binários iniciais de `user/` (`/init`, `/sh`, `/ls`, `/cat`) para dentro da imagem antes de ligar o QEMU.

---

[← Anterior: 02. Roadmap e Mapa de Chamadas](./02-roadmap-e-mapa-de-chamadas.md) | [Índice](./README.md) | [Próximo: 04. Ambiente em Container →](./04-ambiente-container.md)
