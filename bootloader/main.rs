//! Aplicativo UEFI do bootloader "Iniciar Rust".
//!
//! Mostra "Iniciar Rust mai3", aguarda 3 segundos e carrega o kerma.r.
//! O kerma.r é lido da ISO (ISO9660) via BlockIO.

#![no_main]
#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

const TEXTO: &str = "Iniciar Rust mai3";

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
            if let Ok(buf) = rustos::iso::ler_arquivo(&mut block, &[b"KERMA.R".as_slice()]) {
                return Ok(buf);
            }
        }
    }
    Err("kerma.r nao encontrado na ISO9660")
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
