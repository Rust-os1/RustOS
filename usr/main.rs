//! Terceiro estágio do RustOS (espaço de usuário): usr.esp
//!
//! - Monta o RustFS em RAM (carregando /usr/rustfs da ISO).
//! - Faz a conversa IPC com o Kerma (silencioso).
//! - Localiza e inicia o driver de vídeo SEPARADO (/usr/rustfs/drivers/video.dr).
//!   O driver NÃO está embutido no usr.esp: é um binário próprio carregado em runtime.
//! - O GOP pertence ao Kerma; o desenho é feito pelo driver de vídeo.

#![no_main]
#![no_std]

extern crate alloc;

mod ponte;
mod rustfs_montagem;
mod tela;

use uefi::prelude::*;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    // 1) Monta RustFS em RAM (inclui /usr/rustfs/drivers/video.dr).
    let volume = rustfs_montagem::carregar_e_montar();

    // 2) Conversa IPC com o kerma (silencioso, sem novas mensagens na tela).
    ponte::conversar_com_kerma();

    // 3) Carrega e inicia o driver de vídeo separado (video.dr) a partir do RustFS.
    //    O driver é um binário independente, não embutido no usr.esp.
    if let Some(arq) = volume.buscar(b"DRIVERS/VIDEO.DR") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
            // se o driver retornar, cai no fallback abaixo
        }
    }

    // Fallback mínimo (sem driver): usa handoff do Kerma apenas para não ficar em tela preta.
    if let Some(mut c) = tela::abrir_conso_do_handoff() {
        c.limpar();
        let _ = c.escrever("RustOS Beta v0.1 mai5", 10, 10);
    }

    loop { core::hint::spin_loop(); }
}
