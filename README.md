# RustOS Beta v0.2 mai7

Bem-vindo ao projeto **RustOS Beta v0.2 mai7**.

Nesta etapa o projeto tem três espaços, todos em Rust:

1. **Bootloader (primeiro espaço)** — `EFI/BOOT/BOOTX64.EFI` (UEFI), mostra a mensagem inicial, aguarda 3 segundos e carrega o `kerma.r`.
2. **Kerma (segundo espaço / microkernel)** — `kerma.r` (100% Rust), inicializa memória, configura a ponte IPC (mensagens, portas, PID, permissões), abre o **GOP** (dono exclusivo do GOP), publica o **handoff de framebuffer** para o userspace, aguarda 3 segundos e transfere o controle para `usr.esp`.
3. **USR (terceiro espaço / espaço de usuário)** — `usr/usr.esp` (100% Rust), monta o RustFS em RAM, troca mensagens IPC com o Kerma (silencioso), **carrega a biblioteca gráfica RGE separada** `rge.bib` (`/usr/bibliotecas/rge.bib`), **carrega a biblioteca Display Manager DM separada** `dm.bib` (`/usr/bibliotecas/dm.bib`), **carrega a biblioteca Window Manager WM separada** `wm.bib` (`/usr/bibliotecas/wm.bib`) e **carrega/inicia os drivers separados** `ps_teclado.dr`, `ps_mouse.dr` e `video.dr` (`/usr/drivers/`) (binários próprios — **não embutidos no `usr.esp`**). O driver de vídeo usa o handoff do Kerma (**sem GOP no userspace**) para desenhar a versão.

## Fluxo de boot

```text
UEFI -> EFI/BOOT/BOOTX64.EFI  (espera 3s)
     -> kerma.r               (memória + IPC + GOP/handoff de vídeo, espera 3s)
     -> usr/usr.esp           (MAESTRO: monta RustFS + IPC + carrega RGE + carrega DM + carrega WM + carrega drivers PS/2 + carrega/usa driver de vídeo)
     -> rge.bib               (biblioteca gráfica separada: inicializa RGE e retorna ao usr.esp)
     -> dm.bib                (Display Manager separado: inicializa por debaixo dos panos e retorna ao usr.esp)
     -> wm.bib                (Window Manager separado: gerencia janelas por debaixo dos panos e retorna ao usr.esp)
     -> ps_teclado.dr         (driver PS/2 teclado separado: inicializa por debaixo dos panos e retorna ao usr.esp)
     -> ps_mouse.dr           (driver PS/2 mouse separado: inicializa por debaixo dos panos e retorna ao usr.esp)
     -> video.dr              (driver separado: desenha via framebuffer/handoff e permanece ativo)
     -> usr/usr.esp           (retoma controle e permanece em execução)
     -> tela: "RustOS Beta v0.2 mai7" (desenhado pelo driver de vídeo no userspace)
```

Mensagem inicial do bootloader:

```text
Iniciar Rust mai7
```

## Vídeo: GOP no Kerma + driver no userspace

- O **GOP fica no microkernel (Kerma)**. Só o Kerma abre o protocolo GOP.
- O Kerma publica um **handoff de vídeo** (framebuffer base/tamanho, resolução, stride, formato de pixel) em um mailbox fixo.
- O userspace **não usa GOP**. Ele consome o handoff e desenha pelo driver `video.dr`.

Driver de vídeo do userspace (binário separado): `usr/drivers/video.dr` (na ISO: `/usr/drivers/video.dr`). O `usr.esp` apenas carrega e inicia esse binário; o código do driver **não fica embutido no `usr.esp`**.

## Biblioteca gráfica RGE (rge.bib) — SEPARADA

Primeira biblioteca do sistema: **Graphics Engine (RGE)**.

- Arquivo próprio/separado: `bibliotecas/rge/` (crate/bin próprio).
- Artefato na ISO: `/usr/bibliotecas/rge.bib` (**não embutido no `usr.esp`**).
- O `usr.esp` carrega e inicializa a RGE em runtime (ela publica estado em mailbox e retorna).

Responsabilidades da RGE:
1. Desenho de pixels.
2. Desenho de linhas.
3. Desenho de retângulos.
4. Desenho de círculos.
5. Renderização de fontes.
6. Renderização de imagens.
7. Gerenciamento de cores.
8. Recorte de regiões (clipping).
9. Composição de imagens.
10. Gerenciamento de superfícies.
11. Atualização parcial da tela.
12. Gerenciamento de buffers gráficos.

## Biblioteca Display Manager (DM) (dm.bib) — SEPARADA

Segunda biblioteca do sistema: **Display Manager (DM)**.

- Arquivo próprio/separado: `bibliotecas/dm/` (crate/bin próprio).
- Artefato na ISO: `/usr/bibliotecas/dm.bib` (**não embutido no `usr.esp`**).
- O `usr.esp` carrega e inicializa o DM em runtime (por debaixo dos panos; o desenho da tela continua igual).

Responsabilidades do DM:
1. Detecção de monitores.
2. Identificação dos monitores conectados.
3. Gerenciamento de múltiplos monitores.
4. Gerenciamento de resoluções.
5. Gerenciamento de taxas de atualização.
6. Gerenciamento de conexões HDMI, DisplayPort e VGA.
7. Seleção da saída de vídeo.
8. Configuração do monitor principal.
9. Detecção de conexão e desconexão.
10. Gerenciamento de modos de vídeo.
11. Configuração de orientação da tela.
12. Comunicação com o driver de vídeo.
13. Comunicação com o Graphics Engine.
14. Notificação de eventos de vídeo.

## Drivers PS/2 (separados) — ps_teclado.dr / ps_mouse.dr

Drivers de entrada PS/2, separados (não embutidos no `usr.esp`), inicializados por debaixo dos panos:

- `usr/drivers/ps_teclado.dr` (código em `usr/drivers/ps_teclado/`): inicializa controlador/teclado PS/2, detecta dispositivo, lê scancode (sonda) e publica estado em mailbox.
- `usr/drivers/ps_mouse.dr` (código em `usr/drivers/ps_mouse/`): inicializa porta auxiliar PS/2, detecta mouse, habilita streaming (sonda) e publica estado em mailbox.
- Ambos retornam ao `usr.esp` após inicialização (sem loop e sem desenhar na tela).

## Biblioteca Window Manager (WM) (wm.bib) — SEPARADA

Terceira biblioteca do sistema: **Window Manager (WM)**.

- Arquivo próprio/separado: `usr/bibliotecas/wm/` (crate/bin próprio).
- Artefato na ISO: `/usr/bibliotecas/wm.bib` (**não embutido no `usr.esp`**).
- O `usr.esp` carrega e inicializa a WM em runtime (por debaixo dos panos; **sem desenhar na tela**).

Responsabilidades da WM:
1. Criação de janelas.
2. Remoção de janelas.
3. Movimentação de janelas.
4. Redimensionamento.
5. Minimização.
6. Maximização.
7. Fechamento.
8. Controle de foco.
9. Gerenciamento de janelas sobrepostas.
10. Gerenciamento de áreas de trabalho.
11. Controle de visibilidade.
12. Gerenciamento de bordas e títulos.
13. Comunicação com o RGE.
14. Comunicação com o DM.
15. Composição de janelas (por debaixo dos panos, sem redesenhar na tela).

Capacidades do driver (`video.dr`):
1. Detecção de dispositivos gráficos (PCI)
2. Identificação do fabricante e modelo da GPU
3. Inicialização da GPU
4. Comunicação com o hardware gráfico
5. Gerenciamento de memória de vídeo (VRAM)
6. Mapeamento de memória gráfica
7. Acesso direto ao framebuffer
8. Gerenciamento de formatos de pixel
9. Gerenciamento de resolução e modos de vídeo
10. Gerenciamento de monitores
11. Configuração de saída de vídeo
12. Gerenciamento de buffers gráficos
13. Double buffering
14. Triple buffering
15. Sincronização vertical (VSync)
16. Gerenciamento de interrupções da GPU
17. Gerenciamento de DMA
18. Aceleração gráfica por hardware
19. Gerenciamento de comandos da GPU
20. Gerenciamento de filas de execução gráfica
21. Gerenciamento de contextos gráficos
22. Gerenciamento de energia da GPU
23. Gerenciamento de erros e recuperação da GPU
24. Detecção de remoção e conexão de dispositivos gráficos
25. Comunicação com o subsistema gráfico do sistema operacional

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

O `usr.esp` carrega os arquivos do sistema localizados separadamente na ISO (em `/usr/drivers` e `/usr/bibliotecas`), inicializa e monta o RustFS na RAM. O código do RustFS fica em `usr/rustfs/`.

## Estrutura da ISO

```text
RustOS-Beta.iso
├── rust.img                  # imagem FAT visível (contém apenas o bootloader)
│   └── EFI/BOOT/BOOTX64.EFI
├── kerma.r                   # microkernel (segundo estágio)
└── usr/
    ├── usr.esp               # terceiro estágio (espaço de usuário)
    ├── bibliotecas/
    │   ├── rge.bib           # biblioteca gráfica RGE (separada, não embutida no usr.esp)
    │   ├── dm.bib            # Display Manager DM (separado, não embutido no usr.esp)
    │   └── wm.bib            # Window Manager WM (separado, não embutido no usr.esp)
    └── drivers/
        ├── ps_teclado.dr     # driver PS/2 teclado (separado)
        ├── ps_mouse.dr       # driver PS/2 mouse (separado)
        └── video.dr          # driver de vídeo (userspace, separado)
```

## Código-fonte (totalmente separado por estágio)

- `bootloader/` — estágio 1 (bootloader UEFI)
  - `iniciar_bootloader.rs`, `tela.rs`, `carregador.rs`
- `kerma/` — estágio 2 (microkernel Kerma) — **dono do GOP**
  - `iniciar_kerma.rs`, `memoria.rs`, `ponte.rs`, `carregador.rs`, `tela.rs` (GOP + publicação do handoff)
- `usr/` — estágio 3 (espaço de usuário) — **sem GOP; carrega bibliotecas/drivers separados**
  - `iniciar_usr.rs` (monta RustFS + IPC + carrega RGE + carrega DM + carrega WM + carrega/inicia `video.dr`)
  - `rustfs_montagem.rs`, `ponte.rs`, `tela.rs` (fallback via handoff)
- `usr/bibliotecas/rge/` — **biblioteca gráfica RGE separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_rge.rs` (+ módulos da RGE)
  - artefato gerado: `usr/bibliotecas/rge.bib`
- `usr/bibliotecas/dm/` — **biblioteca Display Manager (DM) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_dm.rs` (+ módulos do DM)
  - artefato gerado: `usr/bibliotecas/dm.bib`
- `usr/bibliotecas/wm/` — **biblioteca Window Manager (WM) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_wm.rs` (+ módulos da WM)
  - artefato gerado: `usr/bibliotecas/wm.bib`
- `usr/drivers/ps_teclado/` — **driver PS/2 teclado separado** (crate/bin próprio, **não embutido no usr.esp**)
  - `entrada_ps_teclado.rs` (+ módulos do driver)
  - artefato gerado: `usr/drivers/ps_teclado.dr`
- `usr/drivers/ps_mouse/` — **driver PS/2 mouse separado** (crate/bin próprio, **não embutido no usr.esp**)
  - `entrada_ps_mouse.rs` (+ módulos do driver)
  - artefato gerado: `usr/drivers/ps_mouse.dr`
- `usr/drivers/video/` — **driver de vídeo separado** (crate/bin próprio, **não embutido no usr.esp**)
  - `entrada_video.rs` (+ módulos do driver)
  - artefato gerado: `usr/drivers/video.dr`
- `compile.sh` — compila e gera a ISO (raiz do projeto)

> `kerma` e `usr` são binários/crates separados. O handoff é feito em runtime: Kerma publica framebuffer+IPC; usr consome via driver de vídeo e IPC.

## Como compilar e gerar a ISO

```bash
./compile.sh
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

## Licença

Este projeto usa uma licença **source-available (somente visualização)**. Você pode ver e estudar o código, mas **não pode modificar** nem criar obras derivadas. Veja o arquivo [`LICENSE`](LICENSE) para os termos completos.
