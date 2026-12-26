# 🦀 crust

Ferramenta de linha de comando (CLI) desenvolvida em **Rust** para arquivar e comprimir arquivos no formato `.cst`, utilizando blocos fixos de **512 bytes** e compressão **zstd**.

---

## 📋 Sumário

- [Visão Geral](#-visão-geral)
- [Arquitetura do Projeto](#-arquitetura-do-projeto)
- [Formato do Arquivo `.cst`](#-formato-do-arquivo-cst)
- [Como Funciona a Compressão (`zstd`)](#-como-funciona-a-compressão-zstd)
- [Compilação e Instalação](#-compilação-e-instalação)
- [Uso (CLI)](#-uso-cli)

---

## 📖 Visão Geral

O **crust** reúne um ou mais arquivos em um único pacote `.cst` e permite extrair o conteúdo de volta posteriormente. Diferente de um simples empacotamento bruto, os dados de cada entrada são comprimidos individualmente com **zstd** antes de serem divididos em blocos de 512 bytes, otimizando o espaço ocupado em disco.

---

## 🏗️ Arquitetura do Projeto

O projeto é estruturado como um **Cargo workspace** dividido em dois crates principais:

* **`core` (biblioteca):** concentra as regras do formato `.cst`, a estrutura do cabeçalho (`Header`), a escrita de entradas e blocos (`archive.rs`), a extração (`unarchive.rs`) e a integração com o `zstd`.
* **`cli` (binário):** realiza o *parsing* dos argumentos de linha de comando, coordena as operações de arquivamento/extração e gerencia a interface de uso do executável `crust`.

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

* Os bytes comprimidos são fatiados sequencialmente em blocos de **512 bytes**.
* Caso o último bloco tenha menos de 512 bytes, os bytes restantes são preenchidos com zeros (`fill(0)`).

---

## ⚙️ Como Funciona a Compressão (`zstd`)

### Processo de Escrita (`write_entry`)
1. **Compressão prévia:** O fluxo de entrada (`reader`) é comprimido em memória via `zstd::encode_all(reader, level)` antes do fatiamento.
2. **Atualização do cabeçalho:** O tamanho do conteúdo comprimido (`compressed.len() as u64`) é registrado no `Header` através de `set_size` antes da gravação.
3. **Fatiamento e gravação:** Os bytes comprimidos são divididos em blocos de 512 bytes (com *zero-padding* no último bloco, se necessário) e gravados no arquivo de destino.

### Processo de Extração
Na leitura, o processo ocorre de forma inversa: o sistema lê os 512 bytes do cabeçalho, identifica o tamanho exato dos dados comprimidos, lê a quantidade correspondente de blocos de *payload* e descomprime o conteúdo original usando `zstd`.

---

## 🛠️ Compilação e Instalação

### Compilar o projeto
Na raiz do workspace, execute:

```bash
cargo build --release
```

### Instalar localmente no `$PATH`
Para instalar o binário `crust` globalmente no seu sistema:

```bash
cargo install --path cli
```
> **Nota:** Ajuste o caminho `--path` caso o crate do binário esteja em outro subdiretório.

---

## 💻 Uso (CLI)

Para visualizar todos os comandos, opções e *flags* disponíveis:

```bash
crust --help
```

### Fluxos Comuns

* **Arquivar e comprimir arquivos em um pacote `.cst`:**
  ```bash
  crust pack arquivo1.txt arquivo2.txt -o pacote.cst
  # ou
  crust archive arquivo1.txt arquivo2.txt -o pacote.cst
  ```

* **Extrair e descomprimir um pacote `.cst`:**
  ```bash
  crust unpack pacote.cst
  # ou
  crust -u pacote.cst
  ```
