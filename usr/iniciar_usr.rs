//! Terceiro estágio do RustOS (espaço de usuário): usr.esp
//!
//! - Carrega arquivos do sistema em RAM (drivers e bibliotecas da ISO).
//! - Faz a conversa IPC com o Kerma (silencioso).
//! - Carrega a biblioteca gráfica RGE SEPARADA (/usr/bibliotecas/rge.bib) e a inicializa.
//! - Carrega a biblioteca Display Manager DM SEPARADA (/usr/bibliotecas/dm.bib) e a inicializa.
//! - Carrega a biblioteca Window Manager WM SEPARADA (/usr/bibliotecas/wm.bib) e a inicializa.
//! - Carrega o driver PS/2 teclado SEPARADO (/usr/drivers/ps_teclado.dr) e o inicializa.
//! - Carrega o driver PS/2 mouse SEPARADO (/usr/drivers/ps_mouse.dr) e o inicializa.
//! - Localiza e inicia o driver de vídeo SEPARADO (/usr/drivers/video.dr).
//!   Os drivers NÃO estão embutidos no usr.esp: são binários próprios carregados em runtime.
//! - O GOP pertence ao Kerma; o desenho é feito pelo driver de vídeo.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod console;
mod ipc;
mod iso;
mod video;
mod rustfs;
mod ponte;
mod rustfs_montagem;
mod tela;

use uefi::prelude::*;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    // 1) Carrega arquivos do sistema em RAM (drivers e bibliotecas).
    let volume = rustfs_montagem::carregar_e_montar();

    // 2) Conversa IPC com o kerma (silencioso, sem novas mensagens na tela).
    ponte::conversar_com_kerma();

    // 3) Carrega e inicializa a biblioteca RGE separada (rge.bib) a partir de /usr/bibliotecas.
    //    A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //    Ela inicializa e retorna, publicando seu estado no mailbox da RGE.
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/RGE.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 4) Carrega e inicializa a biblioteca Display Manager (dm.bib) separada.
    //    A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //    Ela inicializa por debaixo dos panos e retorna (desenho da tela continua igual).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/DM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 5) Carrega e inicializa a biblioteca Window Manager (wm.bib) separada.
    //    A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //    Ela gerencia janelas por debaixo dos panos e retorna (sem desenhar na tela).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/WM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 6) Carrega e inicializa o driver PS/2 teclado separado (ps_teclado.dr).
    //    Driver próprio, não embutido no usr.esp. Inicializa por debaixo dos panos e retorna.
    if let Some(arq) = volume.buscar(b"DRIVERS/PS_TECLADO.DR") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 7) Carrega e inicializa o driver PS/2 mouse separado (ps_mouse.dr).
    //    Driver próprio, não embutido no usr.esp. Inicializa por debaixo dos panos e retorna.
    if let Some(arq) = volume.buscar(b"DRIVERS/PS_MOUSE.DR") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 8) Carrega e inicia o driver de vídeo separado (video.dr) a partir de /usr/drivers.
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
        let _ = c.escrever("RustOS Beta v0.2 mai7", 10, 10);
    }

    loop { core::hint::spin_loop(); }
}
