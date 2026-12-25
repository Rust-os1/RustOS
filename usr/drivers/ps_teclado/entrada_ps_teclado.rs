//! Driver PS/2 Teclado (ps_teclado.dr) - binário separado (NÃO embutido no usr.esp).
//! Inicializa/monitora o teclado PS/2 por debaixo dos panos e publica estado.
//! Não desenha na tela.

#![no_main]
#![no_std]
#![allow(dead_code)]

mod portas;
mod controlador_ps2;
mod teclado;
mod mailbox_ps_teclado;

use uefi::prelude::*;
use crate::controlador_ps2::ControladorPs2;
use crate::mailbox_ps_teclado::{publicar, PsTecladoInfo, PS_TECLADO_MAGIC, PS_TECLADO_VERSAO};
use crate::teclado::TecladoPs2;

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    let mut ctrl = ControladorPs2::novo();
    let mut teclado = TecladoPs2::novo();

    let ctrl_ok = ctrl.inicializar_teclado();
    let detectado = teclado.detectar(&mut ctrl);
    let _ = teclado.ler_scancode(&mut ctrl); // drena/sonda por debaixo dos panos

    let info = PsTecladoInfo {
        magic: PS_TECLADO_MAGIC,
        versao: PS_TECLADO_VERSAO,
        inicializado: if ctrl_ok { 1 } else { 0 },
        detectado: if detectado { 1 } else { 0 },
        porta: 0x60,
        ultimo_scancode: teclado.ultimo_scancode as u32,
        erros: teclado.erros,
    };
    unsafe { publicar(&info); }

    // Retorna ao usr.esp (maestro). Não faz loop e não desenha na tela.
    Status::SUCCESS
}
