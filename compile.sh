#!/bin/bash
# Compila o bootloader RustOS e gera a ISO final.
#
# Etapas:
#   1. Compila o aplicativo UEFI (alvo x86_64-unknown-uefi).
#   2. Gera o arquivo EFI/BOOT/BOOTX64.EFI.
#   3. Cria uma ISO final (RustOS-Beta.iso) que contém o arquivo
#      na estrutura EFI/BOOT/BOOTX64.EFI (dentro de uma imagem FAT).
set -e

# Sempre trabalhar no diretório do projeto.
cd "$(dirname "$0")"

# Garante que o cargo (rustup) esteja disponível.
if ! command -v cargo >/dev/null 2>&1; then
    if [ -f "$HOME/.cargo/env" ]; then
        . "$HOME/.cargo/env"
    fi
fi

# 1. Compilar o aplicativo UEFI.
cargo build --target x86_64-unknown-uefi

# 2. Caminho do binário EFI gerado.
EFI_BIN="target/x86_64-unknown-uefi/debug/rustos.efi"

# 3. Criar a estrutura EFI/BOOT e copiar o binário como BOOTX64.EFI.
mkdir -p EFI/BOOT
cp "$EFI_BIN" EFI/BOOT/BOOTX64.EFI

# 4. Preparar o diretório da ISO em um diretório temporário.
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
ISO_DIR="$TMP_DIR/iso_root"
mkdir -p "$ISO_DIR"
cp -r EFI "$ISO_DIR"/

# 5. Criar uma imagem FAT (ESP) que também contém EFI/BOOT/BOOTX64.EFI.
ESP="$TMP_DIR/esp.img"
truncate -s 4M "$ESP"
mkfs.vfat -n "RustOS" "$ESP"
mmd -i "$ESP" ::/EFI ::/EFI/BOOT
mcopy -i "$ESP" EFI/BOOT/BOOTX64.EFI ::/EFI/BOOT/BOOTX64.EFI

# 6. Copiar a imagem FAT para dentro do diretório da ISO.
#    O xorriso vai usar /esp.img como imagem de boot UEFI.
cp "$ESP" "$ISO_DIR/esp.img"

# 7. Criar a ISO final.
xorriso -as mkisofs -o RustOS-Beta.iso -iso-level 3 -V "RUSTOS" "$ISO_DIR" -e /esp.img -no-emul-boot
