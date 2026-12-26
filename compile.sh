#!/bin/bash
# Compila o RustOS e gera a ISO final.
#
# Layout da ISO:
#   - rust.img (visível na ISO): contém apenas EFI/BOOT/BOOTX64.EFI (bootloader)
#   - kerma.r (visível na ISO): microkernel, carregado pelo bootloader
#   - usr/usr.esp (visível na ISO): terceiro estágio (espaço de usuário)
#   - usr/drivers/video.dr (visível na ISO): driver de vídeo separado
#   - usr/drivers/ps_teclado.dr (visível na ISO): driver PS/2 teclado separado
#   - usr/drivers/ps_mouse.dr (visível na ISO): driver PS/2 mouse separado
#   - usr/bibliotecas/*.bib (visível na ISO): bibliotecas separadas (rge.bib, fl.bib, dm.bib, wm.bib, im.bib, em.bib, ui.bib, il.bib)
#   - usr/imagens/logo.png (visível na ISO): imagem exibida pela IL
set -e

# Sempre trabalhar no diretório raiz do projeto.
cd "$(dirname "$0")"

# Limpa rastros antigos de build locais (target/) dentro dos componentes.
find bootloader kerma usr -type d -name target -prune -exec rm -rf {} + 2>/dev/null || true

# Garante que o cargo (rustup) esteja disponível.
if ! command -v cargo >/dev/null 2>&1; then
    if [ -f "$HOME/.cargo/env" ]; then
        . "$HOME/.cargo/env"
    fi
fi

TMP_TARGET="$(mktemp -d)"
TMP_DIR=""
cleanup() { rm -rf "$TMP_TARGET" "$TMP_DIR"; }
trap cleanup EXIT

# 1. Compilar os aplicativos UEFI (build temporário; em cada pasta ficam só os restos daquela pasta).
(cd bootloader && CARGO_TARGET_DIR="$TMP_TARGET/bootloader" cargo build --target x86_64-unknown-uefi)
(cd kerma && CARGO_TARGET_DIR="$TMP_TARGET/kerma" cargo build --target x86_64-unknown-uefi)
(cd usr && CARGO_TARGET_DIR="$TMP_TARGET/usr" cargo build --target x86_64-unknown-uefi)
(cd usr/drivers/video && CARGO_TARGET_DIR="$TMP_TARGET/video" cargo build --target x86_64-unknown-uefi)
(cd usr/bibliotecas/rge && CARGO_TARGET_DIR="$TMP_TARGET/rge" cargo build --target x86_64-unknown-uefi)
(cd usr/bibliotecas/fl && CARGO_TARGET_DIR="$TMP_TARGET/fl" cargo build --target x86_64-unknown-uefi)
(cd usr/bibliotecas/il && CARGO_TARGET_DIR="$TMP_TARGET/il" cargo build --target x86_64-unknown-uefi)
(cd usr/bibliotecas/dm && CARGO_TARGET_DIR="$TMP_TARGET/dm" cargo build --target x86_64-unknown-uefi)
(cd usr/bibliotecas/wm && CARGO_TARGET_DIR="$TMP_TARGET/wm" cargo build --target x86_64-unknown-uefi)
(cd usr/bibliotecas/im && CARGO_TARGET_DIR="$TMP_TARGET/im" cargo build --target x86_64-unknown-uefi)
(cd usr/bibliotecas/em && CARGO_TARGET_DIR="$TMP_TARGET/em" cargo build --target x86_64-unknown-uefi)
(cd usr/bibliotecas/ui && CARGO_TARGET_DIR="$TMP_TARGET/ui" cargo build --target x86_64-unknown-uefi)

(cd usr/drivers/ps_teclado && CARGO_TARGET_DIR="$TMP_TARGET/ps_teclado" cargo build --target x86_64-unknown-uefi)
(cd usr/drivers/ps_mouse && CARGO_TARGET_DIR="$TMP_TARGET/ps_mouse" cargo build --target x86_64-unknown-uefi)

# Aplicativos (.app) - separados do usr.esp
(cd usr/aplicativos/configuracoes && CARGO_TARGET_DIR="$TMP_TARGET/configuracoes" cargo build --target x86_64-unknown-uefi)

# 2. Guardar apenas o binário gerado de cada componente na sua pasta restos/.
mkdir -p bootloader/restos kerma/restos usr/restos usr/drivers/video/restos usr/drivers/ps_teclado/restos usr/drivers/ps_mouse/restos usr/bibliotecas/rge/restos usr/bibliotecas/fl/restos usr/bibliotecas/dm/restos usr/bibliotecas/wm/restos usr/bibliotecas/im/restos usr/bibliotecas/em/restos usr/bibliotecas/ui/restos usr/bibliotecas/il/restos usr/aplicativos/configuracoes/restos
rm -f bootloader/restos/* kerma/restos/* usr/restos/* usr/drivers/video/restos/* usr/drivers/ps_teclado/restos/* usr/drivers/ps_mouse/restos/* usr/bibliotecas/rge/restos/* usr/bibliotecas/fl/restos/* usr/bibliotecas/dm/restos/* usr/bibliotecas/wm/restos/* usr/bibliotecas/im/restos/* usr/bibliotecas/em/restos/* usr/bibliotecas/ui/restos/* usr/bibliotecas/il/restos/* usr/aplicativos/configuracoes/restos/*
cp "$TMP_TARGET/bootloader/x86_64-unknown-uefi/debug/rustos.efi" bootloader/restos/rustos.efi
cp "$TMP_TARGET/kerma/x86_64-unknown-uefi/debug/kerma.efi" kerma/restos/kerma.efi
cp "$TMP_TARGET/usr/x86_64-unknown-uefi/debug/usr.efi" usr/restos/usr.efi
cp "$TMP_TARGET/video/x86_64-unknown-uefi/debug/video_driver.efi" usr/drivers/video/restos/video_driver.efi
cp "$TMP_TARGET/ps_teclado/x86_64-unknown-uefi/debug/ps_teclado.efi" usr/drivers/ps_teclado/restos/ps_teclado.efi
cp "$TMP_TARGET/ps_mouse/x86_64-unknown-uefi/debug/ps_mouse.efi" usr/drivers/ps_mouse/restos/ps_mouse.efi
cp "$TMP_TARGET/rge/x86_64-unknown-uefi/debug/rge.efi" usr/bibliotecas/rge/restos/rge.efi
cp "$TMP_TARGET/fl/x86_64-unknown-uefi/debug/fl.efi" usr/bibliotecas/fl/restos/fl.efi
cp "$TMP_TARGET/il/x86_64-unknown-uefi/debug/il.efi" usr/bibliotecas/il/restos/il.efi
cp "$TMP_TARGET/dm/x86_64-unknown-uefi/debug/dm.efi" usr/bibliotecas/dm/restos/dm.efi
cp "$TMP_TARGET/wm/x86_64-unknown-uefi/debug/wm.efi" usr/bibliotecas/wm/restos/wm.efi
cp "$TMP_TARGET/im/x86_64-unknown-uefi/debug/im.efi" usr/bibliotecas/im/restos/im.efi
cp "$TMP_TARGET/em/x86_64-unknown-uefi/debug/em.efi" usr/bibliotecas/em/restos/em.efi
cp "$TMP_TARGET/ui/x86_64-unknown-uefi/debug/ui.efi" usr/bibliotecas/ui/restos/ui.efi
cp "$TMP_TARGET/configuracoes/x86_64-unknown-uefi/debug/configuracoes.efi" usr/aplicativos/configuracoes/restos/configuracoes.efi

# 3. Caminhos dos binários finais (origem).
BOOT_EFI="bootloader/restos/rustos.efi"
KERMA_EFI="kerma/restos/kerma.efi"
USR_EFI="usr/restos/usr.efi"
VIDEO_EFI="usr/drivers/video/restos/video_driver.efi"
PS_TECLADO_EFI="usr/drivers/ps_teclado/restos/ps_teclado.efi"
PS_MOUSE_EFI="usr/drivers/ps_mouse/restos/ps_mouse.efi"
RGE_EFI="usr/bibliotecas/rge/restos/rge.efi"
FL_EFI="usr/bibliotecas/fl/restos/fl.efi"
IL_EFI="usr/bibliotecas/il/restos/il.efi"
DM_EFI="usr/bibliotecas/dm/restos/dm.efi"
WM_EFI="usr/bibliotecas/wm/restos/wm.efi"
IM_EFI="usr/bibliotecas/im/restos/im.efi"
EM_EFI="usr/bibliotecas/em/restos/em.efi"
UI_EFI="usr/bibliotecas/ui/restos/ui.efi"
CONFIGURACOES_EFI="usr/aplicativos/configuracoes/restos/configuracoes.efi"

# 4. Artefatos gerados em suas pastas de origem.
mkdir -p usr/drivers usr/bibliotecas usr/aplicativos
# Limpa artefatos antigos gerados (rastros de renomeações/versões antigas)
rm -f bootloader/BOOTX64.EFI kerma/kerma.r usr/usr.esp
rm -f usr/drivers/*.dr usr/bibliotecas/*.bib usr/aplicativos/*.app
cp "$BOOT_EFI" bootloader/BOOTX64.EFI
cp "$KERMA_EFI" kerma/kerma.r
cp "$USR_EFI" usr/usr.esp
cp "$VIDEO_EFI" usr/drivers/video.dr
cp "$PS_TECLADO_EFI" usr/drivers/ps_teclado.dr
cp "$PS_MOUSE_EFI" usr/drivers/ps_mouse.dr
cp "$RGE_EFI" usr/bibliotecas/rge.bib
cp "$FL_EFI" usr/bibliotecas/fl.bib
cp "$IL_EFI" usr/bibliotecas/il.bib
cp "$DM_EFI" usr/bibliotecas/dm.bib
cp "$WM_EFI" usr/bibliotecas/wm.bib
cp "$IM_EFI" usr/bibliotecas/im.bib
cp "$EM_EFI" usr/bibliotecas/em.bib
cp "$UI_EFI" usr/bibliotecas/ui.bib
cp "$CONFIGURACOES_EFI" usr/aplicativos/configuracoes.app

# 5. Preparar o diretório da ISO (conteúdo real/visível).
TMP_DIR="$(mktemp -d)"
ISO_DIR="$TMP_DIR/iso_root"
mkdir -p "$ISO_DIR/usr/drivers" "$ISO_DIR/usr/bibliotecas" "$ISO_DIR/usr/imagens" "$ISO_DIR/usr/aplicativos"

# 6. Criar rust.img (visível) com apenas o bootloader (tamanho mínimo).
ESP="$ISO_DIR/rust.img"
BOOT_SIZE=$(stat -c%s "$BOOT_EFI")
IMG_SIZE=$((BOOT_SIZE + 524288))
MIN_SIZE=$((1024*1024))
if [ "$IMG_SIZE" -lt "$MIN_SIZE" ]; then IMG_SIZE=$MIN_SIZE; fi
IMG_SIZE=$(( (IMG_SIZE + 1048575) / 1048576 * 1048576 ))
truncate -s "$IMG_SIZE" "$ESP"
mkfs.vfat -n "RUSTOS" "$ESP"
mmd -i "$ESP" ::/EFI ::/EFI/BOOT
mcopy -i "$ESP" "$BOOT_EFI" ::/EFI/BOOT/BOOTX64.EFI

# 7. Colocar o kerma.r na ISO (fora do rust.img).
cp "$KERMA_EFI" "$ISO_DIR/kerma.r"

# 8. Colocar o terceiro estágio usr.esp na pasta /usr da ISO.
cp "$USR_EFI" "$ISO_DIR/usr/usr.esp"

# 9. Copiar driver separado para /usr/drivers na ISO.
cp "$VIDEO_EFI" "$ISO_DIR/usr/drivers/video.dr"
cp "$PS_TECLADO_EFI" "$ISO_DIR/usr/drivers/ps_teclado.dr"
cp "$PS_MOUSE_EFI" "$ISO_DIR/usr/drivers/ps_mouse.dr"

# 10. Copiar bibliotecas (separadas) para /usr/bibliotecas na ISO.
cp "$RGE_EFI" "$ISO_DIR/usr/bibliotecas/rge.bib"
cp "$FL_EFI" "$ISO_DIR/usr/bibliotecas/fl.bib"
cp "$IL_EFI" "$ISO_DIR/usr/bibliotecas/il.bib"
cp "$DM_EFI" "$ISO_DIR/usr/bibliotecas/dm.bib"
cp "$WM_EFI" "$ISO_DIR/usr/bibliotecas/wm.bib"
cp "$IM_EFI" "$ISO_DIR/usr/bibliotecas/im.bib"
cp "$EM_EFI" "$ISO_DIR/usr/bibliotecas/em.bib"
cp "$UI_EFI" "$ISO_DIR/usr/bibliotecas/ui.bib"

# 11. Copiar imagens para /usr/imagens na ISO.
cp "usr/imagens/logo.png" "$ISO_DIR/usr/imagens/logo.png"

# 12. Copiar aplicativos (.app) para /usr/aplicativos na ISO.
cp "$CONFIGURACOES_EFI" "$ISO_DIR/usr/aplicativos/configuracoes.app"

# 13. Criar a ISO final.
xorriso -as mkisofs \
  -R -J -V RUSTOS -iso-level 3 \
  -e /rust.img -no-emul-boot \
  -o RustOS-Beta.iso "$ISO_DIR"
