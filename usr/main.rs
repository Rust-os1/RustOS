//! Terceiro estágio do RustOS (espaço de usuário): usr.esp
//!
//! Responsável por inicializar e montar o RustFS (sistema de arquivos do RustOS)
//! em RAM, carregando os arquivos do RustFS localizados em /usr/rustfs na ISO.
//! Também faz a conversa IPC com o Kerma (sem mensagens novas na tela).
//! Após montar, exibe apenas a versão do sistema e permanece em execução.

#![no_main]
#![no_std]

extern crate alloc;

mod ponte;
mod rustfs_montagem;
mod tela;

use uefi::prelude::*;

const VERSAO: &str = "RustOS Beta v0.1 mai4";

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    let mut console = tela::abrir_conso().expect("falha ao abrir GOP");

    // Carrega arquivos do RustFS a partir da ISO (/usr/rustfs) e monta em RAM.
    let _volume = rustfs_montagem::carregar_e_montar();

    // Conversa IPC com o kerma (silencioso, sem novas mensagens na tela).
    ponte::conversar_com_kerma();

    // Exibe somente a versão solicitada.
    console.limpar();
    let _ = console.escrever(VERSAO, 10, 10);

    loop {
        core::hint::spin_loop();
    }
}
