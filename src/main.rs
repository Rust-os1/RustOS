//! Aplicativo UEFI do bootloader "Iniciar Rust".
//!
//! Mostra "Iniciar Rust mai2", aguarda 3 segundos e carrega o kerma.r.
//! O kerma.r é lido da ISO (ISO9660) via BlockIO.

#![no_main]
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

const TEXTO: &str = "Iniciar Rust mai2";

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    let mut console = abrir_conso().expect("falha ao abrir o protocolo GOP");
    let _ = console.escrever(TEXTO, 10, 10);
    let _ = console.escrever("Segundo espaco: carregando kerma.r ...", 10, 30);

    for i in (1..=3).rev() {
        let linha = match i {
            3 => "Iniciando kerma.r em 3...",
            2 => "Iniciando kerma.r em 2...",
            _ => "Iniciando kerma.r em 1...",
        };
        let _ = console.escrever(linha, 10, 50);
        boot::stall(core::time::Duration::from_secs(1));
    }
    let _ = console.escrever("Lendo kerma.r da ISO (ISO9660/BlockIO)...", 10, 70);

    match carregar_kerma_da_iso() {
        Ok(buf) => {
            let _ = console.escrever("kerma.r encontrado na ISO. Iniciando...", 10, 90);
            match iniciar_imagem(&buf) {
                Ok(()) => { let _ = console.escrever("kerma.r retornou ao bootloader.", 10, 110); }
                Err(e) => { let _ = console.escrever(e, 10, 110); }
            }
        }
        Err(e) => {
            let _ = console.escrever("ERRO ao carregar kerma.r da ISO:", 10, 90);
            let _ = console.escrever(e, 10, 110);
        }
    }

    loop {
        core::hint::spin_loop();
    }
}

fn iniciar_imagem(buf: &[u8]) -> Result<(), &'static str> {
    let image = boot::load_image(
        boot::image_handle(),
        boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
    )
    .map_err(|_| "falha ao carregar imagem kerma.r")?;
    boot::start_image(image).map_err(|_| "falha ao iniciar kerma.r")?;
    Ok(())
}

/// Procura kerma.r na ISO9660 lendo blocos via BlockIO.
fn carregar_kerma_da_iso() -> Result<Vec<u8>, &'static str> {
    let handles = boot::locate_handle_buffer(boot::SearchType::ByProtocol(&BlockIO::GUID))
        .map_err(|_| "nenhum BlockIO encontrado")?;

    for handle in handles.iter().copied() {
        if let Ok(mut block) = boot::open_protocol_exclusive::<BlockIO>(handle) {
            if let Ok(buf) = ler_kerma_iso9660(&mut block) {
                return Ok(buf);
            }
        }
    }
    Err("kerma.r nao encontrado na ISO9660")
}

fn ler_kerma_iso9660(block: &mut BlockIO) -> Result<Vec<u8>, &'static str> {
    let media = block.media();
    let block_size = media.block_size() as usize;
    let media_id = media.media_id();
    if block_size == 0 {
        return Err("block size invalido");
    }

    // ISO9660 usa blocos logicos de 2048 bytes. Lemos o PVD no LBA 16.
    let pvd = ler_iso_bloco(block, media_id, block_size, 16)?;
    if pvd.len() < 256 || &pvd[1..6] != b"CD001" || pvd[0] != 1 {
        return Err("sem PVD ISO9660");
    }

    // Root directory record fica no PVD offset 156 (34 bytes min).
    let rr = &pvd[156..156 + 34];
    let root_extent = le_u32(rr, 2) as u64;
    let root_size = le_u32(rr, 10) as usize;
    let root = ler_iso_extent(block, media_id, block_size, root_extent, root_size)?;

    // Procura entrada KERMA.R;1 na raiz.
    let (file_extent, file_size) = encontrar_arquivo_no_dir(&root, b"KERMA.R")?
        .ok_or("KERMA.R nao encontrado no diretorio raiz")?;

    ler_iso_extent(block, media_id, block_size, file_extent, file_size)
}

fn encontrar_arquivo_no_dir(dir: &[u8], nome: &[u8]) -> Result<Option<(u64, usize)>, &'static str> {
    let mut i: usize = 0;
    while i < dir.len() {
        let len = dir[i] as usize;
        if len == 0 {
            // pula para o proximo bloco lógico de 2048 dentro do buffer
            let next = ((i / 2048) + 1) * 2048;
            if next <= i { break; }
            i = next;
            continue;
        }
        if i + len > dir.len() {
            break;
        }
        let rec = &dir[i..i + len];
        let name_len = rec[32] as usize;
        if 33 + name_len <= rec.len() {
            let name = &rec[33..33 + name_len];
            // ISO9660 pode ter ";1" e pode ser maiúsculo.
            if nome_igual_iso(name, nome) {
                let extent = le_u32(rec, 2) as u64;
                let size = le_u32(rec, 10) as usize;
                return Ok(Some((extent, size)));
            }
        }
        i += len;
    }
    Ok(None)
}

fn nome_igual_iso(nome_registro: &[u8], esperado: &[u8]) -> bool {
    // compara ignorando versão ";1" e case simples (ASCII)
    let base = match nome_registro.iter().position(|&b| b == b';') {
        Some(p) => &nome_registro[..p],
        None => nome_registro,
    };
    // remove ponto final opcional
    let base = if !base.is_empty() && base[base.len() - 1] == b'.' {
        &base[..base.len() - 1]
    } else {
        base
    };
    if base.len() != esperado.len() {
        return false;
    }
    for (a, b) in base.iter().zip(esperado.iter()) {
        let aa = if *a >= b'a' && *a <= b'z' { *a - 32 } else { *a };
        let bb = if *b >= b'a' && *b <= b'z' { *b - 32 } else { *b };
        if aa != bb {
            return false;
        }
    }
    true
}

fn ler_iso_extent(block: &mut BlockIO, media_id: u32, block_size: usize, lba_iso: u64, size: usize) -> Result<Vec<u8>, &'static str> {
    let iso_block = 2048usize;
    let start_byte = (lba_iso as usize) * iso_block;
    let mut out = vec![0u8; size];
    let mut done = 0usize;
    while done < size {
        let abs = start_byte + done;
        let dev_lba = (abs / block_size) as u64;
        let off = abs % block_size;
        let mut dev_buf = vec![0u8; block_size];
        block.read_blocks(media_id, dev_lba, &mut dev_buf).map_err(|_| "erro lendo bloco")?;
        let take = core::cmp::min(size - done, block_size - off);
        out[done..done + take].copy_from_slice(&dev_buf[off..off + take]);
        done += take;
    }
    Ok(out)
}

fn ler_iso_bloco(block: &mut BlockIO, media_id: u32, block_size: usize, lba_iso: u64) -> Result<Vec<u8>, &'static str> {
    ler_iso_extent(block, media_id, block_size, lba_iso, 2048)
}

fn le_u32(rec: &[u8], off: usize) -> u32 {
    // ISO9660 directory record usa both-endian; pegamos little-endian.
    u32::from_le_bytes([rec[off], rec[off + 1], rec[off + 2], rec[off + 3]])
}

/// Abre o protocolo GOP e retorna o console baseado nele.
fn abrir_conso() -> uefi::Result<rustos::console::Console> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
    if let Some(mode) = gop
        .modes()
        .find(|m| matches!(m.info().pixel_format(), PixelFormat::Rgb | PixelFormat::Bgr))
    {
        gop.set_mode(&mode)?;
    }
    Ok(rustos::console::Console::novo_a_partir_do_gop(gop))
}
