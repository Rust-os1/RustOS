//! Kerma - microkernel 100% Rust (RustOS Beta v0.2 mai7).
//!
//! Responsabilidades (microkernel):
//! - Gerenciar memoria.
//! - Agendar processos/threads.
//! - Mediar a comunicacao entre componentes (IPC).
//!
//! Neste estágio de boot, o Kerma inicializa o básico, configura a ponte IPC
//! com o usr.esp, aguarda 3 segundos e transfere o controle para /usr/usr.esp.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod console;
mod ipc;
mod iso;
mod video;
mod carregador;
mod memoria;
mod ponte;
mod tela;

use memoria::{GerenciadorMemoria, MEM_POOL_BYTES};
use uefi::prelude::*;

const VERSAO: &str = "Kerma Microkernel v0.2 (RustOS Beta v0.2 mai7)";
static mut MEM_POOL: [u8; MEM_POOL_BYTES] = [0; MEM_POOL_BYTES];

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    let mut console = tela::abrir_conso().expect("falha ao abrir GOP");
    let _ = console.escrever(VERSAO, 10, 10);
    let _ = console.escrever("[KRN] Kerma ativo. Inicializando memoria...", 10, 30);

    let mut mem = GerenciadorMemoria::novo();
    let base = core::ptr::addr_of!(MEM_POOL) as usize;
    mem.iniciar(base, MEM_POOL_BYTES);
    let _ = mem.alocar(1024, 8);
    let _ = console.escrever("[KRN] Memoria OK. IPC/ escalonador prontos (microkernel).", 10, 50);
    let _ = console.escrever("[KRN] Preparando terceiro estagio: /usr/usr.esp", 10, 70);

    // Inicializa ponte IPC (sem mensagens novas na tela).
    ponte::inicializar_e_publicar();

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
    match carregador::carregar_usr_da_iso() {
        Ok(buf) => {
            let _ = console.escrever("[KRN] usr.esp encontrado. Transferindo controle...", 10, 130);
            match carregador::iniciar_imagem(&buf) {
                Ok(()) => {
                    ponte::receber_resposta();
                    let _ = console.escrever("[KRN] usr.esp retornou ao kerma.", 10, 150);
                }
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
