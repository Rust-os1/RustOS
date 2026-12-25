//! Terceiro estágio do RustOS (espaço de usuário): usr.esp
//!
//! Responsável por inicializar e montar o RustFS (sistema de arquivos do RustOS)
//! em RAM, carregando os arquivos do RustFS localizados em /usr/rustfs na ISO.
//! Após montar, exibe apenas a versão do sistema e permanece em execução.

#![no_main]
#![no_std]

extern crate alloc;

use rustos::console::Console;
use rustos::iso;
use rustos::rustfs::{self, Arquivo};
use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

const VERSAO: &str = "RustOS Beta v0.1 mai3";

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    let mut console = abrir_conso().expect("falha ao abrir GOP");

    // Carrega arquivos do RustFS a partir da ISO (/usr/rustfs) e monta em RAM.
    let _volume = carregar_e_montar_rustfs();

    // Exibe somente a versão solicitada.
    console.limpar();
    let _ = console.escrever(VERSAO, 10, 10);

    loop {
        core::hint::spin_loop();
    }
}

fn carregar_e_montar_rustfs() -> rustfs::Volume {
    let mut volume = rustfs::inicializar_em_ram();

    let handles = match boot::locate_handle_buffer(boot::SearchType::ByProtocol(&BlockIO::GUID)) {
        Ok(h) => h,
        Err(_) => return volume,
    };

    for handle in handles.iter().copied() {
        if let Ok(mut block) = boot::open_protocol_exclusive::<BlockIO>(handle) {
            // Lista arquivos separados do RustFS em /usr/rustfs na ISO.
            if let Ok(entries) = iso::listar_arquivos(&mut block, &[b"USR".as_slice(), b"RUSTFS".as_slice()]) {
                for e in entries.iter() {
                    if e.eh_dir() {
                        continue;
                    }
                    let (nome_upper, nome_len) = e.nome_ascii_upper();
                    let nome = &nome_upper[..nome_len];
                    // Lê o arquivo pelo caminho /usr/rustfs/<nome>
                    if let Ok(dados) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"RUSTFS".as_slice(), nome]) {
                        volume.adicionar(Arquivo::novo(nome, dados));
                    }
                }
                // Se conseguiu ler o diretório (mesmo vazio), considera montado.
                return volume;
            }
        }
    }

    volume
}

fn abrir_conso() -> uefi::Result<Console> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
    if let Some(mode) = gop
        .modes()
        .find(|m| matches!(m.info().pixel_format(), PixelFormat::Rgb | PixelFormat::Bgr))
    {
        gop.set_mode(&mode)?;
    }
    Ok(Console::novo_a_partir_do_gop(gop))
}
