//! Driver de vídeo do RustOS (video.dr) - binário separado (NÃO embutido no usr.esp).
//!
//! O GOP pertence ao Kerma (microkernel). O Kerma publica o handoff de framebuffer.
//! Este driver é carregado pelo usr.esp a partir de /usr/drivers/video.dr e
//! executado como binário separado para manter o driver ativo.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod console;
mod ipc;
mod video;
mod portas_pci;
mod vram;
mod formato_pixel;
mod modo_video;
mod monitor_saida;
mod buffers_graficos;
mod vsync;
mod interrupcoes_gpu;
mod dma;
mod comandos_gpu;
mod contextos_graficos;
mod energia_gpu;
mod erros_gpu;
mod hotplug;
mod canal_so;
mod driver_video;

use uefi::prelude::*;
use crate::driver_video::DriverVideo;

const VERSAO: &str = "RustOS Beta v0.2 mai6";

// Mailbox da RGE (para saber se a frase já foi desenhada pela biblioteca RGE)
const RGE_MAILBOX_ADDR: usize = 0x0020_3000;
const RGE_MAGIC: u32 = 0x5247_4521; // "RGE!"

#[repr(C)]
#[derive(Clone, Copy)]
struct RgeInfoMin {
    magic: u32,
    versao: u32,
    inicializada: u32,
}

fn rge_desenhou() -> bool {
    let slot = RGE_MAILBOX_ADDR as *const RgeInfoMin;
    let h = unsafe { core::ptr::read_volatile(slot) };
    h.magic == RGE_MAGIC && h.versao == 1 && h.inicializada == 1
}

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    // O driver usa apenas o handoff de framebuffer + I/O de portas.

    let mut video = match DriverVideo::inicializar_do_handoff() {
        Ok(v) => v,
        Err(_) => { loop { core::hint::spin_loop(); } }
    };

    // Se a RGE (biblioteca separada) já desenhou a tela, não sobrescreve.
    // Caso contrário, o driver faz o desenho de fallback.
    if !rge_desenhou() {
        video.limpar_tela();
        video.escrever(VERSAO, 10, 10);
    }

    loop {
        video.processar_fila();
        core::hint::spin_loop();
    }
}
