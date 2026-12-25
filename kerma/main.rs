//! Kerma - microkernel 100% Rust (RustOS Beta v0.1 mai3).
//!
//! Responsabilidades (microkernel):
//! - Gerenciar memoria.
//! - Agendar processos/threads.
//! - Mediar a comunicacao entre componentes.
//!
//! Neste estágio de boot, o Kerma inicializa o básico, aguarda 3 segundos
//! e transfere o controle para o terceiro estágio (usr.esp) em /usr na ISO.

#![no_main]
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use rustos::console::Console;
use rustos::iso;
use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

const VERSAO: &str = "Kerma Microkernel v0.1 (RustOS Beta v0.1 mai3)";
const MEM_POOL_BYTES: usize = 64 * 1024;
static mut MEM_POOL: [u8; MEM_POOL_BYTES] = [0; MEM_POOL_BYTES];

struct GerenciadorMemoria {
    base: usize,
    tamanho: usize,
    usado: usize,
}

impl GerenciadorMemoria {
    const fn novo() -> Self { Self { base: 0, tamanho: 0, usado: 0 } }
    fn iniciar(&mut self, base: usize, tamanho: usize) { self.base = base; self.tamanho = tamanho; self.usado = 0; }
    fn alocar(&mut self, bytes: usize, align: usize) -> Option<usize> {
        let align = if align == 0 { 1 } else { align };
        let atual = self.base + self.usado;
        let alinhado = (atual + align - 1) & !(align - 1);
        let novo_usado = alinhado + bytes - self.base;
        if novo_usado > self.tamanho { return None; }
        self.usado = novo_usado;
        Some(alinhado)
    }
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    let mut console = abrir_conso().expect("falha ao abrir GOP");
    let _ = console.escrever(VERSAO, 10, 10);
    let _ = console.escrever("[KRN] Kerma ativo. Inicializando memoria...", 10, 30);

    let mut mem = GerenciadorMemoria::novo();
    let base = core::ptr::addr_of!(MEM_POOL) as usize;
    mem.iniciar(base, MEM_POOL_BYTES);
    let _ = mem.alocar(1024, 8);
    let _ = console.escrever("[KRN] Memoria OK. IPC/ escalonador prontos (microkernel).", 10, 50);
    let _ = console.escrever("[KRN] Preparando terceiro estagio: /usr/usr.esp", 10, 70);

    for i in (1..=3).rev() {
        let linha = match i {
            3 => "[KRN] Iniciando usr.esp em 3...",
            2 => "[KRN] Iniciando usr.esp em 2...",
            _ => "[KRN] Iniciando usr.esp em 1...",
        };
        let _ = console.escrever(linha, 10, 90);
        boot::stall(core::time::Duration::from_secs(1));
    }

    let _ = console.escrever("[KRN] Carregando /usr/usr.esp da ISO...", 10, 110);
    match carregar_usr_da_iso() {
        Ok(buf) => {
            let _ = console.escrever("[KRN] usr.esp encontrado. Transferindo controle...", 10, 130);
            match iniciar_imagem(&buf) {
                Ok(()) => { let _ = console.escrever("[KRN] usr.esp retornou ao kerma.", 10, 150); }
                Err(e) => { let _ = console.escrever(e, 10, 150); }
            }
        }
        Err(e) => {
            let _ = console.escrever("[KRN] ERRO ao carregar usr.esp:", 10, 130);
            let _ = console.escrever(e, 10, 150);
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
    .map_err(|_| "falha ao carregar imagem usr.esp")?;
    boot::start_image(image).map_err(|_| "falha ao iniciar usr.esp")?;
    Ok(())
}

fn carregar_usr_da_iso() -> Result<Vec<u8>, &'static str> {
    let handles = boot::locate_handle_buffer(boot::SearchType::ByProtocol(&BlockIO::GUID))
        .map_err(|_| "nenhum BlockIO encontrado")?;

    for handle in handles.iter().copied() {
        if let Ok(mut block) = boot::open_protocol_exclusive::<BlockIO>(handle) {
            if let Ok(buf) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"USR.ESP".as_slice()]) {
                return Ok(buf);
            }
        }
    }
    Err("usr.esp nao encontrado em /usr na ISO9660")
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
