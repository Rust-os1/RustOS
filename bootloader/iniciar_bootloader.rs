//! Aplicativo UEFI do bootloader "Iniciar Rust".
//!
//! Mostra "Iniciar Rust mai9", aguarda 3 segundos e carrega o kerma.r.
//! O kerma.r é lido da ISO (ISO9660) via BlockIO.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod console;
mod video;
mod iso;
mod carregador;
mod tela;

use uefi::prelude::*;

const TEXTO: &str = "Iniciar Rust mai9";

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    let mut console = tela::abrir_conso().expect("falha ao abrir o protocolo GOP");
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

    match carregador::carregar_kerma_da_iso() {
        Ok(buf) => {
            let _ = console.escrever("kerma.r encontrado na ISO. Iniciando...", 10, 90);
            match carregador::iniciar_imagem(&buf) {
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
