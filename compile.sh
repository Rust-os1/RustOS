#!/bin/bash
# Compila o RustOS e gera a ISO final.
#
# Layout da ISO:
#   - rust.img (visível na ISO): contém apenas EFI/BOOT/BOOTX64.EFI (bootloader)
#   - kerma.r (visível na ISO): microkernel, carregado pelo bootloader
#   - usr/usr.esp (visível na ISO): terceiro estágio (espaço de usuário)
#   - usr/drivers/video.dr (visível na ISO): driver de vídeo separado
#   - usr/bibliotecas/*.bib (visível na ISO): bibliotecas separadas
set -e

# Sempre trabalhar no diretório raiz do projeto.
cd "$(dirname "$0")"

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
(cd usr/bibliotecas/dm && CARGO_TARGET_DIR="$TMP_TARGET/dm" cargo build --target x86_64-unknown-uefi)

# 2. Guardar apenas o binário gerado de cada componente na sua pasta restos/.
mkdir -p bootloader/restos kerma/restos usr/restos usr/drivers/video/restos usr/bibliotecas/rge/restos usr/bibliotecas/dm/restos
cp "$TMP_TARGET/bootloader/x86_64-unknown-uefi/debug/rustos.efi" bootloader/restos/rustos.efi
cp "$TMP_TARGET/kerma/x86_64-unknown-uefi/debug/kerma.efi" kerma/restos/kerma.efi
cp "$TMP_TARGET/usr/x86_64-unknown-uefi/debug/usr.efi" usr/restos/usr.efi
cp "$TMP_TARGET/video/x86_64-unknown-uefi/debug/video_driver.efi" usr/drivers/video/restos/video_driver.efi
cp "$TMP_TARGET/rge/x86_64-unknown-uefi/debug/rge.efi" usr/bibliotecas/rge/restos/rge.efi
cp "$TMP_TARGET/dm/x86_64-unknown-uefi/debug/dm.efi" usr/bibliotecas/dm/restos/dm.efi

# 3. Caminhos dos binários finais (origem).
BOOT_EFI="bootloader/restos/rustos.efi"
KERMA_EFI="kerma/restos/kerma.efi"
USR_EFI="usr/restos/usr.efi"
VIDEO_EFI="usr/drivers/video/restos/video_driver.efi"
RGE_EFI="usr/bibliotecas/rge/restos/rge.efi"
DM_EFI="usr/bibliotecas/dm/restos/dm.efi"

# 4. Artefatos gerados em suas pastas de origem.
mkdir -p usr/drivers usr/bibliotecas
cp "$BOOT_EFI" bootloader/BOOTX64.EFI
cp "$KERMA_EFI" kerma/kerma.r
cp "$USR_EFI" usr/usr.esp
cp "$VIDEO_EFI" usr/drivers/video.dr
cp "$RGE_EFI" usr/bibliotecas/rge.bib
cp "$DM_EFI" usr/bibliotecas/dm.bib

# 5. Preparar o diretório da ISO (conteúdo real/visível).
TMP_DIR="$(mktemp -d)"
ISO_DIR="$TMP_DIR/iso_root"
mkdir -p "$ISO_DIR/usr/drivers" "$ISO_DIR/usr/bibliotecas"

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

# 10. Copiar bibliotecas (separadas) para /usr/bibliotecas na ISO.
cp "$RGE_EFI" "$ISO_DIR/usr/bibliotecas/rge.bib"
cp "$DM_EFI" "$ISO_DIR/usr/bibliotecas/dm.bib"

# 11. Criar a ISO final.
xorriso -as mkisofs \
  -R -J -V RUSTOS -iso-level 3 \
  -e /rust.img -no-emul-boot \
  -o RustOS-Beta.iso "$ISO_DIR"
