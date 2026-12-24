//! Aplicativo UEFI do bootloader "Iniciar Rust".
//!
//! Este código é um aplicativo UEFI (x86_64) que usa o protocolo GOP
//! (Graphics Output Protocol) para escrever na tela o texto
//! "Iniciar Rust mai1".

#![no_main]
#![no_std]

use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};

mod console;

/// Texto que deve ser escrito na tela.
const TEXTO: &str = "Iniciar Rust mai1";

/// Função principal do aplicativo UEFI.
#[entry]
fn main() -> Status {
    // Inicializa o crate uefi (log, handler de panic, etc.).
    uefi::helpers::init().unwrap();

    // Abre o protocolo GOP e cria o console a partir dele.
    let mut console = abrir_conso().expect("falha ao abrir o protocolo GOP");

    // Escreve o texto na tela.
    console
        .escrever(TEXTO, 10, 10)
        .expect("falha ao escrever o texto");

    // Aguarda indefinidamente para o usuário ver a tela.
    // O aplicativo não retorna, para que o bootloader fique ativado
    // e o PC não desligue.
    loop {
        core::hint::spin_loop();
    }
}

/// Abre o protocolo GOP e retorna o console baseado nele.
fn abrir_conso() -> uefi::Result<console::Console> {
    // Obtém um handle para o protocolo GOP.
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    // Abre o protocolo em modo exclusivo.
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;

    // Seleciona o primeiro modo com suporte a framebuffer (RGB ou BGR).
    if let Some(mode) = gop
        .modes()
        .find(|m| matches!(m.info().pixel_format(), PixelFormat::Rgb | PixelFormat::Bgr))
    {
        gop.set_mode(&mode)?;
    }

    // Cria o console a partir do protocolo GOP aberto.
    Ok(console::Console::novo_a_partir_do_gop(gop))
}
