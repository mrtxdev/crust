# crust

Ferramenta de linha de comando em Rust para empacotar e extrair arquivos no formato `.cst`, organizada em blocos alinhados de **512 bytes**.

## Sumário

* [Estrutura do projeto](#estrutura-do-projeto)
* [Uso](#uso)
* [Instalação sem precisar de Rust](#instalação-sem-precisar-de-rust)
* [Compilando a partir do código-fonte (requer Rust/Cargo)](#compilando-a-partir-do-código-fonte-requer-rustcargo)
* [Status atual (v0.1.0)](#status-atual-v010)

## Estrutura do projeto

Workspace Cargo dividido em dois crates:

* **`core/`**: biblioteca com a lógica do formato `.cst`:
  * `header.rs`: leitura de metadados e montagem do cabeçalho de 512 bytes (100 bytes para o nome do arquivo, 8 bytes em `u64` little-endian para o tamanho real, e preenchimento com zeros).
  * `archive.rs`: gravação do cabeçalho e dos dados em blocos de 512 bytes (`write_entry`), com zero-padding no último bloco quando necessário.
  * `unarchive.rs`: leitura do cabeçalho e reconstrução do arquivo original (`unarchive`), respeitando o tamanho real em bytes para ignorar o padding.
* **`cli/`**: interface de linha de comando:
  * `main.rs`: ponto de entrada e tratamento de erros/saída.
  * `commands.rs`: parsing de argumentos e execução de `pack`/`archive` e `-u`/`unpack`.
  * `ui.rs`: logo ASCII e mensagem de ajuda (`-h` / `--help`).

## Uso

```bash
# Ver ajuda e logo
crust -h
crust --help

# Empacotar/compactar um arquivo para .cst (anexa .cst automaticamente se faltar)
crust pack <arquivo> <saida.cst>
crust archive <arquivo> <saida.cst>

# Extrair/descompactar um .cst
crust -u <entrada.cst> [destino]
crust unpack <entrada.cst> [destino]