# RustOS Beta v0.1 mai2

Bem-vindo ao projeto **RustOS Beta v0.1 mai2**.

Nesta etapa o projeto tem dois espaços:

1. **Bootloader (primeiro espaço)** — `dist/EFI/BOOT/BOOTX64.EFI`, aplicativo UEFI em Rust que usa o protocolo **GOP** para escrever na tela:

```text
Iniciar Rust mai2
```

2. **Kerma (segundo espaço)** — `kerma.r` (raiz da ISO), um **microkernel 100% em Rust** carregado pelo bootloader após 3 segundos.

## O que o Kerma faz

O Kerma mostra na tela, em tempo real, o que está fazendo e depois deixa o sistema rodando.

Responsabilidades do microkernel:
- Gerenciar memória.
- Agendar processos/threads.
- Mediar a comunicação entre componentes.

O que o Kerma **não** faz:
- Drivers de dispositivo (rede, vídeo, armazenamento).
- Sistemas de arquivos e pilhas de protocolo.
- Serviços de alto nível de criação/gerência de processos e políticas complexas.

## Fluxo de boot

1. O firmware UEFI inicia `EFI/BOOT/BOOTX64.EFI`.
2. O bootloader mostra `Iniciar Rust mai2` e aguarda 3 segundos.
3. O bootloader lê a ISO9660 via BlockIO, carrega `\kerma.r` e passa o controle total.
4. O Kerma inicializa memória, IPC e escalonador, exibe os passos em tempo real e entra no loop do kernel.

## Estrutura do projeto

```text
RustOS/
├── .github/
│   └── workflows/
│       └── deploy-site.yml      # deploy do site (GitHub Pages)
├── .vscode/
│   └── tasks.json               # task de build + QEMU
├── scripts/
│   └── compile.sh               # compila e gera a ISO
├── src/
│   ├── lib.rs                   # módulo compartilhado
│   ├── console.rs               # console GOP (framebuffer)
│   ├── main.rs                  # bootloader UEFI (1º espaço)
│   └── bin/
│       └── kerma.rs             # microkernel Kerma (2º espaço)
├── site/                        # site estático (GitHub Pages)
│   └── index.html
├── wiki/                        # documentação/wiki
│   └── *.md
├── dist/                        # artefatos gerados (ignorado no git)
│   └── EFI/BOOT/BOOTX64.EFI
├── RustOS-Beta.iso              # ISO gerada (raiz)
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## Como compilar e criar a ISO

```sh
bash scripts/compile.sh
```

O script compila o bootloader e o Kerma (`x86_64-unknown-uefi`), gera `dist/EFI/BOOT/BOOTX64.EFI` e cria `RustOS-Beta.iso` (na raiz). A ISO contém `rust.img` (visível, com `EFI/BOOT/BOOTX64.EFI`) e `kerma.r` na raiz. O bootloader sai do ESP e carrega o `kerma.r` lendo a ISO9660 via BlockIO.

## Como executar no QEMU

```sh
bash scripts/compile.sh
qemu-system-x86_64 \
  -drive if=pflash,format=raw,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,format=raw,file=/usr/share/OVMF/OVMF_VARS_4M.fd \
  -cdrom RustOS-Beta.iso \
  -serial none \
  -display gtk
```

## Documentação

- Wiki: [`wiki/`](wiki/) (publicada em https://github.com/Rust-os1/RustOS.wiki.git)
- Site: [`site/`](site/) (publicado via GitHub Pages pelo workflow em `.github/workflows/deploy-site.yml`)
