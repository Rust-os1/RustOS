//! Driver PS/2 Mouse (ps_mouse.dr) - binário separado (NÃO embutido no usr.esp).
//! Inicializa o mouse PS/2 por debaixo dos panos e publica estado.
//! Não desenha na tela.

#![no_main]
#![no_std]
#![allow(dead_code)]

mod portas;
mod controlador_ps2;
mod mouse;
mod mailbox_ps_mouse;

use uefi::prelude::*;
use crate::controlador_ps2::ControladorPs2;
use crate::mailbox_ps_mouse::{publicar, PsMouseInfo, PS_MOUSE_MAGIC, PS_MOUSE_VERSAO};
use crate::mouse::MousePs2;

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    let mut ctrl = ControladorPs2::novo();
    let mut mouse = MousePs2::novo();

    let ctrl_ok = ctrl.inicializar_mouse();
    let detectado = mouse.detectar(&mut ctrl);
    let _ = mouse.ler_pacote(&mut ctrl); // sonda por debaixo dos panos

    let info = PsMouseInfo {
        magic: PS_MOUSE_MAGIC,
        versao: PS_MOUSE_VERSAO,
        inicializado: if ctrl_ok { 1 } else { 0 },
        detectado: if detectado { 1 } else { 0 },
        porta: 0x60,
        ultimo_byte: mouse.ultimo_byte as u32,
        erros: mouse.erros,
    };
    unsafe { publicar(&info); }

    // Retorna ao usr.esp (maestro). Não faz loop e não desenha na tela.
    Status::SUCCESS
}
