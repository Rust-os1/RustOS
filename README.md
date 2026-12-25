# RustOS Beta v0.1 mai4

Bem-vindo ao projeto **RustOS Beta v0.1 mai4**.

Nesta etapa o projeto tem três espaços, todos em Rust:

1. **Bootloader (primeiro espaço)** — `EFI/BOOT/BOOTX64.EFI` (UEFI), mostra a mensagem inicial, aguarda 3 segundos e carrega o `kerma.r`.
2. **Kerma (segundo espaço / microkernel)** — `kerma.r` (100% Rust), inicializa memória, configura a ponte IPC (mensagens, portas, PID, permissões), aguarda 3 segundos e transfere o controle para `usr.esp`.
3. **USR (terceiro espaço / espaço de usuário)** — `usr/usr.esp` (100% Rust), monta o RustFS em RAM, troca mensagens IPC com o Kerma (sem mensagens novas na tela), exibe a versão e permanece em execução.

## Fluxo de boot

```text
UEFI -> EFI/BOOT/BOOTX64.EFI  (espera 3s)
     -> kerma.r               (inicializa memória + IPC, espera 3s)
     -> usr/usr.esp           (monta RustFS em RAM + IPC com Kerma)
     -> tela: "RustOS Beta v0.1 mai4" (sistema permanece rodando)
```

Mensagem inicial do bootloader:

```text
Iniciar Rust mai4
```

## Ponte IPC (Kerma <-> USR)

Implementada em `shared/src/ipc.rs` (compartilhada por ambos os estágios):

- **IPC por mensagens** (fila por porta, payload fixo).
- **Portas IPC** (`PORTA_KERMA`, `PORTA_USR`).
- **Identificação de processos (PID)** (`PID_KERMA`, `PID_USR`).
- **Envio e recebimento de mensagens** (`enviar` / `receber`).
- **Permissões de comunicação** (regras explícitas por PID + porta; padrão: negar).
- **Ponte Kerma/USR** publicada pelo Kerma em um mailbox fixo e consumida pelo `usr.esp`.

Conversa padrão (sem mensagens novas na tela):
- Kerma -> USR (`PORTA_USR`): `KERMA->USR:OLA`
- USR -> Kerma (`PORTA_KERMA`): `USR->KERMA:OK`

## RustFS (montado em RAM)

O `usr.esp` carrega os arquivos do RustFS localizados separadamente em `/usr/rustfs` na ISO, inicializa e monta o sistema de arquivos na RAM. Os componentes do RustFS ficam em `shared/src/rustfs/` (separados em módulos).

## Estrutura da ISO

```text
RustOS-Beta.iso
├── rust.img                  # imagem FAT visível (contém apenas o bootloader)
│   └── EFI/BOOT/BOOTX64.EFI
├── kerma.r                   # microkernel (segundo estágio)
└── usr/
    ├── usr.esp               # terceiro estágio (espaço de usuário)
    └── rustfs/               # arquivos do RustFS (separados, vazio por enquanto)
```

## Código-fonte (totalmente separado por estágio)

Workspace Cargo com crates independentes. Cada "coisa" fica em seu próprio arquivo `.rs`, e cada estágio é compilado/linkado separadamente (sem misturar código do Kerma com o USR).

- `bootloader/` — crate do estágio 1 (bootloader UEFI)
  - `Cargo.toml`
  - `main.rs` (fluxo)
  - `tela.rs` (console GOP)
  - `carregador.rs` (carregar/iniciar `kerma.r`)
  - `BOOTX64.EFI` (gerado pela compilação)
- `kerma/` — crate do estágio 2 (microkernel Kerma) — **separado do usr**
  - `Cargo.toml`
  - `main.rs` (fluxo)
  - `memoria.rs` (gerenciador de memória)
  - `ponte.rs` (ponte IPC lado Kerma)
  - `carregador.rs` (carregar/iniciar `usr.esp`)
  - `tela.rs` (console GOP)
  - `kerma.r` (gerado pela compilação)
- `usr/` — crate do estágio 3 (espaço de usuário / `usr.esp`) — **separado do kerma**
  - `Cargo.toml`
  - `main.rs` (fluxo)
  - `rustfs_montagem.rs` (montagem do RustFS)
  - `ponte.rs` (ponte IPC lado USR)
  - `tela.rs` (console GOP)
  - `usr.esp` (gerado pela compilação)
  - `rustfs/` (arquivos do RustFS copiados para a ISO)
- `shared/` — crate de biblioteca compartilhada (contratos/utilitários comuns)
  - `shared/src/lib.rs`, `shared/src/console.rs`, `shared/src/iso.rs`, `shared/src/ipc.rs`, `shared/src/rustfs/`
- `scripts/compile.sh` — compila e gera a ISO

> `kerma` e `usr` são binários/crates separados (sem dependência entre si). Cada binário é linkado pelo próprio build Rust; o handoff é feito em runtime via carregamento do `usr.esp` da ISO e a conversa via IPC (contrato em `shared/src/ipc.rs`).

## Como compilar e gerar a ISO

```bash
./scripts/compile.sh
```

## Como executar no QEMU

```bash
qemu-system-x86_64 -bios /usr/share/OVMF/OVMF_CODE.fd -cdrom RustOS-Beta.iso
```

## Como executar no VirtualBox

1. Crie uma VM do tipo **Other/Unknown (64-bit)**.
2. Habilite **EFI**.
3. Monte `RustOS-Beta.iso` como CD.
4. Inicie a VM.
