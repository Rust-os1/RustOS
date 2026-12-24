# RustOS Beta v0.1 mai1

Bem-vindo ao projeto **RustOS Beta v0.1 mai1**. Nesta primeira etapa criamos o bootloader **"Iniciar Rust"**, um aplicativo UEFI exclusivamente em Rust, que escreve na tela (usando o protocolo **GOP** — Graphics Output Protocol) o texto:

```text
Iniciar Rust mai1
```

## Estrutura do Projeto

```
RustOS/
├── Cargo.toml          # dependências: uefi 0.42 e embedded-graphics 0.8
├── Cargo.lock
├── compile.sh         # compila tudo e gera a ISO final
├── .vscode/
│   └── tasks.json     # task "Compilar e executar no QEMU" (Ctrl+Shift+B)
├── src/
│   ├── main.rs        # ponto de entrada do aplicativo UEFI
│   └── console.rs     # console baseado no framebuffer do GOP
├── EFI/
│   └── BOOT/
│       └── BOOTX64.EFI   # arquivo EFI gerado
├── RustOS-Beta.iso    # ISO final
└── wiki/              # páginas da wiki (em português)
```

## Como Compilar e Criar a ISO

Execute:

```sh
bash compile.sh
```

O script compila o aplicativo UEFI (alvo `x86_64-unknown-uefi`), gera `EFI/BOOT/BOOTX64.EFI` e cria a ISO final `RustOS-Beta.iso`, que contém o arquivo `EFI/BOOT/BOOTX64.EFI` (dentro de uma imagem FAT/ESP).

## Como Executar no QEMU

A forma recomendada é usar a task do VS Code:

1. Abra a pasta do projeto no VS Code.
2. Abra a paleta de comandos (`Ctrl+Shift+P`).
3. Selecione **Terminal: Run Task...** e escolha a task **Compilar e executar no QEMU**.

A task executa o `compile.sh` e, em seguida, lança o QEMU com a ISO gerada, abrindo a janela do QEMU (`-display gtk`). Nada é impresso no terminal.

Alternativa manual:

```sh
bash compile.sh
qemu-system-x86_64 \
  -drive if=pflash,format=raw,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,format=raw,file=/usr/share/OVMF/OVMF_VARS_4M.fd \
  -cdrom RustOS-Beta.iso \
  -serial none \
  -display gtk
```

## Wiki

A pasta [`wiki/`](wiki/) contém as páginas da wiki, em português. A wiki está publicada em: https://github.com/Rust-os1/RustOS.wiki.git

## Site

A pasta [`site/`](site/) contém a página estática (`index.html`). O workflow [`.github/workflows/deploy-site.yml`](.github/workflows/deploy-site.yml) publica o site no GitHub Pages.

