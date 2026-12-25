#!/bin/bash
# Compila o RustOS e gera a ISO final.
#
# Layout da ISO:
#   - rust.img (visível na ISO): contém apenas EFI/BOOT/BOOTX64.EFI (bootloader)
#   - kerma.r (visível na ISO): microkernel, carregado pelo bootloader
#   - usr/usr.esp (visível na ISO): terceiro estágio (espaço de usuário)
#   - usr/rustfs/* (visível na ISO): arquivos do RustFS, montado em RAM pelo usr.esp
set -e

# Sempre trabalhar no diretório raiz do projeto.
cd "$(dirname "$0")/.."

# Garante que o cargo (rustup) esteja disponível.
if ! command -v cargo >/dev/null 2>&1; then
    if [ -f "$HOME/.cargo/env" ]; then
        . "$HOME/.cargo/env"
    fi
fi

# 1. Compilar os aplicativos UEFI.
cargo build --target x86_64-unknown-uefi

# 2. Caminhos dos binários EFI gerados.
BOOT_EFI="target/x86_64-unknown-uefi/debug/rustos.efi"
KERMA_EFI="target/x86_64-unknown-uefi/debug/kerma.efi"
USR_EFI="target/x86_64-unknown-uefi/debug/usr.efi"
VIDEO_EFI="target/x86_64-unknown-uefi/debug/video_driver.efi"

# 3. Artefatos gerados em suas pastas de origem.
mkdir -p dist/EFI/BOOT dist/usr/rustfs/drivers usr/rustfs/drivers
cp "$BOOT_EFI" bootloader/BOOTX64.EFI
cp "$BOOT_EFI" dist/EFI/BOOT/BOOTX64.EFI
cp "$KERMA_EFI" kerma/kerma.r
cp "$USR_EFI" usr/usr.esp
# Driver de vídeo SEPARADO (não embutido no usr.esp)
cp "$VIDEO_EFI" usr/rustfs/drivers/video.dr
cp "$VIDEO_EFI" dist/usr/rustfs/drivers/video.dr

# 4. Preparar o diretório da ISO (conteúdo real/visível).
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
ISO_DIR="$TMP_DIR/iso_root"
mkdir -p "$ISO_DIR/usr/rustfs"

# 5. Criar rust.img (visível) com apenas o bootloader (tamanho mínimo).
ESP="$ISO_DIR/rust.img"
BOOT_SIZE=$(stat -c%s "$BOOT_EFI")
# tamanho real + margem para FAT/metadados, arredondado para cima (mín. 1MB)
IMG_SIZE=$((BOOT_SIZE + 524288))
MIN_SIZE=$((1024*1024))
if [ "$IMG_SIZE" -lt "$MIN_SIZE" ]; then IMG_SIZE=$MIN_SIZE; fi
IMG_SIZE=$(( (IMG_SIZE + 1048575) / 1048576 * 1048576 ))
truncate -s "$IMG_SIZE" "$ESP"
mkfs.vfat -n "RUSTOS" "$ESP"
mmd -i "$ESP" ::/EFI ::/EFI/BOOT
mcopy -i "$ESP" "$BOOT_EFI" ::/EFI/BOOT/BOOTX64.EFI

# 6. Colocar o kerma.r na ISO (fora do rust.img).
cp "$KERMA_EFI" "$ISO_DIR/kerma.r"

# 7. Colocar o terceiro estágio usr.esp na pasta /usr da ISO.
cp "$USR_EFI" "$ISO_DIR/usr/usr.esp"

# 8. Copiar arquivos do RustFS (separados) para /usr/rustfs na ISO.
if [ -d "usr/rustfs" ]; then
  cp -r usr/rustfs/. "$ISO_DIR/usr/rustfs/"
fi

# 9. Criar a ISO final.
xorriso -as mkisofs \
  -R -J -V RUSTOS -iso-level 3 \
  -e /rust.img -no-emul-boot \
  -o RustOS-Beta.iso "$ISO_DIR"
