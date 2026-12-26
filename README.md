# 🦀 crust

Ferramenta de linha de comando (CLI) desenvolvida em **Rust** para arquivar, listar e comprimir arquivos no formato `.cst`, utilizando blocos fixos de **512 bytes** e compressão **zstd**.

---

## 📋 Sumário

- [Visão Geral](#-visão-geral)
- [Arquitetura do Projeto](#-arquitetura-do-projeto)
- [Formato do Arquivo `.cst`](#-formato-do-arquivo-cst)
- [Como Funciona a Compressão e Leitura (`zstd`)](#-como-funciona-a-compressão-e-leitura-zstd)
- [Compilação e Instalação](#-compilação-e-instalação)
- [Uso (CLI)](#-uso-cli)

---

## 📖 Visão Geral

O **crust** reúne um ou mais arquivos em um único pacote `.cst`, permite inspecionar seu conteúdo em formato de árvore no terminal e extrai os arquivos de volta sem alterar o pacote `.cst` original. Diferente de um simples empacotamento bruto, os dados de cada entrada são comprimidos individualmente com **zstd** antes de serem divididos em blocos de 512 bytes, otimizando o espaço ocupado em disco.

---

## 🏗️ Arquitetura do Projeto

O projeto é estruturado como um **Cargo workspace** dividido em dois crates principais:

- **`core` (biblioteca):** concentra as regras do formato `.cst`, a estrutura do cabeçalho (`Header`), a escrita de entradas e blocos (`archive.rs`), a extração (`unarchive_all`) e a listagem de entradas (`list_entries`), além da integração com o `zstd`.
- **`cli` (binário):** mantém o `main.rs` enxuto delegando para `commands::run()`, organiza a exibição em árvore em `tree.rs` (com `termtree`) e separa o logo/ajuda em `ui.rs`.

---

## 📦 Formato do Arquivo `.cst`

Cada entrada dentro de um arquivo `.cst` segue uma estrutura estritamente alinhada em **512 bytes**, composta por um bloco de cabeçalho seguido pelos blocos de dados (*payload*):

### 1. Bloco de Cabeçalho (512 bytes)

| Intervalo de Bytes | Tamanho | Tipo / Formato | Descrição |
| :--- | :--- | :--- | :--- |
| `0..100` | 100 bytes | `UTF-8` / Bytes | Nome ou caminho do arquivo (preenchido com `0x00` nos bytes restantes). |
| `100..108` | 8 bytes | `u64` (Little-Endian) | Tamanho em bytes dos dados **comprimidos** da entrada (`to_le_bytes()`). |
| `108..512` | 404 bytes | Padding (`0u8`) | Preenchimento com zeros para completar o bloco de 512 bytes. |

### 2. Blocos de Payload (múltiplos de 512 bytes)

- Os bytes comprimidos são fatiados sequencialmente em blocos de **512 bytes**.
- Caso o último bloco tenha menos de 512 bytes, os bytes restantes são preenchidos com zeros (`fill(0)`).

---

## ⚙️ Como Funciona a Compressão e Leitura (`zstd`)

### Processo de Escrita (`write_entry`)
1. **Compressão prévia:** O fluxo de entrada (`reader`) é comprimido em memória via `zstd::encode_all(reader, level)` antes do fatiamento.
2. **Atualização do cabeçalho:** O tamanho do conteúdo comprimido (`compressed.len() as u64`) é registrado no `Header` através de `set_size` antes da gravação.
3. **Fatiamento e gravação:** Os bytes comprimidos são divididos em blocos de 512 bytes (com *zero-padding* no último bloco, se necessário) e gravados no arquivo de destino.

### Processo de Extração e Listagem
- **Extração (`unarchive_all`):** Lê os 512 bytes do cabeçalho, identifica o tamanho exato dos dados comprimidos, lê a quantidade correspondente de blocos de *payload*, descomprime o conteúdo original com `zstd` e mantém o arquivo `.cst` intacto.
- **Listagem (`list_entries`):** Lê os cabeçalhos, calcula o tamanho alinhado em blocos de 512 bytes (`div_ceil(512) * 512`), descarta o *payload* validando o fim do arquivo (`UnexpectedEof`), valida o nome em `UTF-8` e retorna as informações (`EntryInfo`) para renderização em árvore no `cli`.

---

## 🛠️ Compilação e Instalação

### Compilar o projeto (Release)
Na raiz do workspace, execute:

```bash
cargo build --release --workspace
```

### Instalar localmente no `$PATH`
Para instalar o binário `cli` e atualizar o executável `crust` no seu sistema:

```bash
cargo install --path cli --root ~/.local --force --locked
cp target/release/cli ~/.local/bin/crust
```

> **Nota:** Garanta que `~/.local/bin` esteja presente no seu `$PATH` e ajuste o caminho caso o crate do binário esteja em outro subdiretório.

---

## 💻 Uso (CLI)

Para visualizar todos os comandos, opções e flags disponíveis:

```bash
crust --help
```

### Fluxos Comuns

- **Arquivar e comprimir arquivos em um pacote `.cst`:**
  ```bash
  crust pack arquivo1.txt arquivo2.txt pacote.cst
  # ou
  crust archive arquivo1.txt arquivo2.txt pacote.cst
  ```

- **Listar o conteúdo de um pacote `.cst` em árvore:**
  ```bash
  crust list pacote.cst
  # ou
  crust ls pacote.cst
  ```

- **Extrair e descomprimir um pacote `.cst`:**
  ```bash
  crust unpack pacote.cst [destino]
  # ou
  crust -u pacote.cst [destino]
  ```
