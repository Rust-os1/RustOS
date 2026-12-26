# RustOS Beta v0.2 mai9

Bem-vindo ao projeto **RustOS Beta v0.2 mai9**.

Nesta etapa o projeto tem três espaços, todos em Rust:

1. **Bootloader (primeiro espaço)** — `EFI/BOOT/BOOTX64.EFI` (UEFI), mostra a mensagem inicial, aguarda 3 segundos e carrega o `kerma.r`.
2. **Kerma (segundo espaço / microkernel)** — `kerma.r` (100% Rust), inicializa memória, configura a ponte IPC (mensagens, portas, PID, permissões), abre o **GOP** (dono exclusivo do GOP), publica o **handoff de framebuffer** para o userspace, aguarda 3 segundos e transfere o controle para `usr.esp`.
3. **USR (terceiro espaço / espaço de usuário)** — `usr/usr.esp` (100% Rust), monta o RustFS em RAM, troca mensagens IPC com o Kerma (silencioso), **carrega a biblioteca gráfica RGE separada** `rge.bib` (`/usr/bibliotecas/rge.bib`), **carrega a Image Library IL separada** `il.bib` (`/usr/bibliotecas/il.bib`) para exibir `usr/imagens/logo.png`, aguarda 3 segundos, e então carrega **FL/DM/WM/PS2/IM/EM/UI** (bibliotecas/drivers separados) e inicia o **Desktop Environment (DE)** embutido no próprio `usr.esp` (mesmo binário). O DE integra as bibliotecas e mostra a interface completa (papel de parede, barra de tarefas, menu iniciar, bandeja, relógio/calendário, notificações, mouse). O driver de vídeo usa o handoff do Kerma (**sem GOP no userspace**).

## Fluxo de boot

```text
UEFI -> EFI/BOOT/BOOTX64.EFI  (espera 3s)
     -> kerma.r               (memória + IPC + GOP/handoff de vídeo, espera 3s)
     -> usr/usr.esp           (MAESTRO: monta RustFS + IPC + carrega RGE + exibe logo via IL + espera 3s)
     -> rge.bib               (biblioteca gráfica separada: inicializa RGE por debaixo dos panos e retorna ao usr.esp)
     -> il.bib                (Image Library separada: decodifica e exibe usr/imagens/logo.png e retorna ao usr.esp)
     -> (espera 3 segundos)
     -> fl.bib                (Font Library separada: carrega/integra fontes)
     -> dm.bib                (Display Manager separado: inicializa por debaixo dos panos e retorna ao usr.esp)
     -> wm.bib                (Window Manager separado: gerencia janelas por debaixo dos panos e retorna ao usr.esp)
     -> ps_teclado.dr         (driver PS/2 teclado separado: inicializa por debaixo dos panos e retorna ao usr.esp)
     -> ps_mouse.dr           (driver PS/2 mouse separado: inicializa por debaixo dos panos e retorna ao usr.esp)
     -> im.bib                (Input Manager separado: gerencia entrada por debaixo dos panos e retorna ao usr.esp)
     -> em.bib                (Event Manager separado: gerencia eventos por debaixo dos panos e retorna ao usr.esp)
     -> ui.bib                (UI Framework separado: inicializa componentes/UI por debaixo dos panos e retorna ao usr.esp)
     -> DE (Desktop Environment) (embutido no usr.esp: papel de parede, barra de tarefas, menu iniciar, bandeja, relógio, notificações, mouse)
     -> tela: Desktop do RustOS (interface completa)
```

Mensagem inicial do bootloader:

```text
Iniciar Rust mai9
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

## Biblioteca Font Library (FL) (fl.bib) — SEPARADA

Biblioteca de fontes do sistema: **Font Library (FL)**.

- Arquivo próprio/separado: `usr/bibliotecas/fl/` (crate/bin próprio).
- Artefato na ISO: `/usr/bibliotecas/fl.bib` (**não embutido no `usr.esp`**).
- O `usr.esp` carrega e inicializa a FL em runtime; a FL renderiza a frase `RustOS Beta v0.2 mai9` em buffer offscreen (usr.esp maestro blita).

Responsabilidades da FL:
1. Carregamento de arquivos de fontes.
2. Suporte a fontes TrueType (.ttf).
3. Suporte a fontes OpenType (.otf).
4. Suporte a fontes bitmap.
5. Interpretação de tabelas tipográficas.
6. Renderização de caracteres.
7. Gerenciamento de glifos.
8. Gerenciamento de tamanhos de fontes.
9. Gerenciamento de estilos tipográficos.
10. Gerenciamento de famílias de fontes.
11. Gerenciamento de negrito e itálico.
12. Suporte a caracteres Unicode.
13. Suporte a acentuação.
14. Suporte a diferentes alfabetos.
15. Kerning (espaçamento entre pares de caracteres).
16. Controle de espaçamento entre letras.
17. Controle de altura das linhas.
18. Gerenciamento de métricas tipográficas.
19. Cache de glifos.
20. Antialiasing de fontes.
21. Escalonamento de fontes.
22. Fallback entre fontes.
23. Gerenciamento de fontes do sistema.
24. Disponibilização de fontes para o UI Framework.

## Biblioteca Image Library (IL) (il.bib) — SEPARADA

Biblioteca de imagens do sistema: **Image Library (IL)**.

- Arquivo próprio/separado: `usr/bibliotecas/il/` (crate/bin próprio).
- Artefato na ISO: `/usr/bibliotecas/il.bib` (**não embutido no `usr.esp`**).
- Imagem na ISO: `/usr/imagens/logo.png` (copiada do projeto).
- O `usr.esp` carrega e inicializa a IL em runtime; a IL decodifica `usr/imagens/logo.png` e disponibiliza ao usr.esp no framebuffer. Depois o `usr.esp` aguarda 3 segundos e segue para a tela com a frase (renderizada pela FL).

Responsabilidades da IL:
1. Carregamento de arquivos de imagem.
2. Suporte a PNG.
7. Decodificação de imagens.
8. Codificação de imagens.
9. Redimensionamento de imagens.
10. Recorte de imagens.
11. Rotação de imagens.
12. Espelhamento de imagens.
13. Conversão de formatos.
14. Gerenciamento de canais de cores.
15. Gerenciamento de transparência (Alpha).
16. Gerenciamento de imagens RGBA.
17. Gerenciamento de imagens RGB.
18. Gerenciamento de imagens indexadas.
19. Processamento de imagens.
20. Gerenciamento de metadados.
21. Gerenciamento de imagens animadas.
22. Gerenciamento de quadros de animação.
23. Cache de imagens.
24. Gerenciamento de memória de imagens.
25. Disponibilização de imagens para o RGE e UI Framework.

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

## Biblioteca Input Manager (IM) (im.bib) — SEPARADA

Quarta biblioteca do sistema: **Input Manager (IM)**.

- Arquivo próprio/separado: `usr/bibliotecas/im/` (crate/bin próprio).
- Artefato na ISO: `/usr/bibliotecas/im.bib` (**não embutido no `usr.esp`**).
- O `usr.esp` carrega e inicializa a IM em runtime (por debaixo dos panos; **sem desenhar na tela**).

Responsabilidades da IM:
1. Detecção de dispositivos de entrada.
2. Gerenciamento de teclado.
3. Gerenciamento de mouse.
5. Leitura de teclas.
6. Identificação de teclas pressionadas.
7. Identificação de teclas liberadas.
8. Gerenciamento de movimentos do mouse.
9. Gerenciamento de botões do mouse.
10. Gerenciamento de rolagem.
11. Gerenciamento de eventos de entrada.
12. Distribuição de eventos aos componentes do sistema.
13. Gerenciamento de múltiplos dispositivos.

## Biblioteca Event Manager (EM) (em.bib) — SEPARADA

Quinta biblioteca do sistema: **Event Manager (EM)**.

- Arquivo próprio/separado: `usr/bibliotecas/em/` (crate/bin próprio).
- Artefato na ISO: `/usr/bibliotecas/em.bib` (**não embutido no `usr.esp`**).
- O `usr.esp` carrega e inicializa a EM em runtime (por debaixo dos panos; **sem desenhar na tela**).

Responsabilidades da EM:
1. Recebimento de eventos.
2. Distribuição de eventos.
3. Gerenciamento de filas de eventos.
4. Priorização de eventos.
5. Gerenciamento de tipos de eventos.
6. Encaminhamento de eventos entre processos.
7. Notificação de eventos.
8. Gerenciamento de assinaturas de eventos.
9. Gerenciamento de eventos de teclado.
10. Gerenciamento de eventos de mouse.
11. Gerenciamento de eventos gráficos.
12. Gerenciamento de eventos de janelas.
13. Gerenciamento de eventos do sistema.
14. Sincronização de eventos.
15. Gerenciamento de eventos assíncronos.
16. Controle de eventos pendentes.
17. Cancelamento de eventos.
18. Tratamento de eventos inválidos.

## Biblioteca UI Framework (UI) (ui.bib) — SEPARADA

Sexta biblioteca do sistema: **UI Framework (UI)**.

- Arquivo próprio/separado: `usr/bibliotecas/ui/` (crate/bin próprio).
- Artefato na ISO: `/usr/bibliotecas/ui.bib` (**não embutido no `usr.esp`**).
- O `usr.esp` carrega e inicializa a UI em runtime (por debaixo dos panos; **sem desenhar na tela**).

Responsabilidades da UI:
1. Criação de botões.
2. Criação de menus.
3. Criação de barras de ferramentas.
4. Criação de painéis.
5. Criação de campos de texto.
6. Criação de caixas de seleção.
7. Criação de botões de opção.
8. Criação de listas.
9. Criação de tabelas.
10. Criação de abas.
11. Criação de caixas de diálogo.
12. Criação de barras de rolagem.
13. Criação de indicadores de progresso.
14. Criação de componentes interativos.
15. Gerenciamento de layouts.
16. Gerenciamento de margens e espaçamentos.
17. Gerenciamento de alinhamento.
18. Gerenciamento de tamanhos dos componentes.
21. Gerenciamento de estados dos componentes.
22. Gerenciamento de animações de interface.
23. Gerenciamento de eventos dos componentes.
25. Gerenciamento de hierarquia de componentes.

## Desktop Environment (DE) — embutido no `usr.esp`

O **Desktop Environment (DE)** roda dentro do próprio `usr.esp` (mesmo binário), após a exibição da logo (3 segundos). Ele usa as bibliotecas/drivers carregados e monta a interface completa do sistema.

Responsabilidades do DE:
1. Inicialização do ambiente de trabalho.
2. Gerenciamento da área de trabalho.
3. Exibição do papel de parede (`logo.png`).
4. Gerenciamento de ícones da área de trabalho (nenhum por enquanto).
5. Gerenciamento de atalhos.
6. Gerenciamento da barra de tarefas.
7. Gerenciamento do menu iniciar.
8. Gerenciamento da bandeja do sistema.
9. Exibição de relógio e calendário.
10. Gerenciamento de notificações visuais.
13. Gerenciamento de sessões gráficas.
14. Gerenciamento de aparência do ambiente.
15. Integração com o Window Manager (WM).
16. Integração com o Input Manager (IM).
17. Integração com o Event Manager (EM).
18. Integração com o UI Framework (UI).
19. Gerenciamento de atalhos globais.
20. Inicialização dos componentes visuais do desktop.

Estado atual: primeiro aplicativo do sistema (**Configurações**, `.app` separado) com ícone na área de trabalho.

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

## Sistema de Janelas/Apps (padrão do sistema)

- Módulo de sistema: `usr/sistema/janela_padrao.rs` (padrão reutilizável para futuros apps).
- Padrão: minimizar/maximizar/fechar, arrastar, redimensionar, slots na barra por janela, múltiplas janelas (`MAX_JANELAS_APP = 4`) e aviso `NO MAXIMO 4 JANELAS`. Conteúdo se adapta ao redimensionamento (helpers no padrão do sistema).

## Aplicativos (.app) — separados do `usr.esp`

Padrão de aplicativos do RustOS: arquivos **`.app`** (binários UEFI separados), sempre **fora do `usr.esp`**.

- Local na ISO: `/usr/aplicativos/`
- Primeiro app: **Configurações** (`usr/aplicativos/configuracoes.app`)
- O DE mostra o ícone na área de trabalho e inicia o app ao clicar (carrega e executa o binário separado).
- O app Configurações abre uma janela simples com opções básicas (tema/info) e fecha com `ESC` ou no botão `X`.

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
    │   ├── fl.bib            # Font Library FL (separada, renderiza a frase do sistema)
    │   ├── dm.bib            # Display Manager DM (separado, não embutido no usr.esp)
    │   ├── wm.bib            # Window Manager WM (separado, não embutido no usr.esp)
    │   ├── im.bib            # Input Manager IM (separado, não embutido no usr.esp)
    │   ├── em.bib            # Event Manager EM (separado, não embutido no usr.esp)
    │   └── ui.bib            # UI Framework UI (separado, não embutido no usr.esp)
    ├── imagens/
    │   └── logo.png          # imagem exibida pela IL
    ├── aplicativos/
    │   └── configuracoes.app # aplicativo Configurações (separado, padrão .app)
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
  - `iniciar_usr.rs` (monta RustFS + IPC + carrega RGE + carrega IL + espera 3s + carrega FL + carrega DM + carrega WM + carrega PS/2 + carrega IM + carrega EM + carrega UI + carrega/inicia `video.dr`)
  - `rustfs_montagem.rs`, `ponte.rs`, `tela.rs` (fallback via handoff)
- `usr/bibliotecas/rge/` — **biblioteca gráfica RGE separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_rge.rs` (+ módulos da RGE)
  - artefato gerado: `usr/bibliotecas/rge.bib`
- `usr/bibliotecas/fl/` — **biblioteca Font Library (FL) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_fl.rs` (+ módulos da FL)
  - artefato gerado: `usr/bibliotecas/fl.bib`
- `usr/bibliotecas/il/` — **biblioteca Image Library (IL) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_il.rs` (+ módulos da IL)
  - artefato gerado: `usr/bibliotecas/il.bib`
- `usr/bibliotecas/dm/` — **biblioteca Display Manager (DM) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_dm.rs` (+ módulos do DM)
  - artefato gerado: `usr/bibliotecas/dm.bib`
- `usr/bibliotecas/wm/` — **biblioteca Window Manager (WM) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_wm.rs` (+ módulos da WM)
  - artefato gerado: `usr/bibliotecas/wm.bib`
- `usr/bibliotecas/im/` — **biblioteca Input Manager (IM) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_im.rs` (+ módulos da IM)
  - artefato gerado: `usr/bibliotecas/im.bib`
- `usr/bibliotecas/em/` — **biblioteca Event Manager (EM) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_em.rs` (+ módulos da EM)
  - artefato gerado: `usr/bibliotecas/em.bib`
- `usr/bibliotecas/ui/` — **biblioteca UI Framework (UI) separada** (crate/bin próprio, **não embutida no usr.esp**)
  - `entrada_ui.rs` (+ módulos da UI)
  - artefato gerado: `usr/bibliotecas/ui.bib`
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
