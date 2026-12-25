//! IM - Input Manager (im.bib)
//! Biblioteca separada do usr.esp (gerenciador de entrada).
//!
//! Responsabilidades:
//! 1. Detecção de dispositivos de entrada.
//! 2. Gerenciamento de teclado.
//! 3. Gerenciamento de mouse.
//! 5. Leitura de teclas.
//! 6. Identificação de teclas pressionadas.
//! 7. Identificação de teclas liberadas.
//! 8. Gerenciamento de movimentos do mouse.
//! 9. Gerenciamento de botões do mouse.
//! 10. Gerenciamento de rolagem.
//! 11. Gerenciamento de eventos de entrada.
//! 12. Distribuição de eventos aos componentes do sistema.
//! 13. Gerenciamento de múltiplos dispositivos.
//!
//! Atua por debaixo dos panos: não desenha nada na tela.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod dispositivos;
mod teclado;
mod mouse;
mod eventos;
mod mailbox_im;
mod gerenciador_entrada;

use uefi::prelude::*;
use crate::gerenciador_entrada::InputManager;
use crate::mailbox_im::{publicar, ImInfo, IM_MAGIC, IM_VERSAO};
use crate::teclado::EstadoTecla;

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    // Inicializa o Input Manager por debaixo dos panos e retorna.

    let mut im = InputManager::novo();

    // 1/2/3/13. detectar dispositivos e gerenciar teclado/mouse
    im.detectar_dispositivos();

    // 5/6/7/11. leitura de teclas e identificação pressionada/liberada (+ eventos)
    im.atualizar_teclado();

    // 8/9/10/11. movimento, botões e rolagem do mouse (+ eventos)
    im.atualizar_mouse();

    // 12. distribuição de eventos aos componentes do sistema
    let distribuidos = im.distribuir_eventos();

    im.inicializado = true;

    let (pressionada, liberada) = match im.teclado.estado {
        EstadoTecla::Pressionada => (1u32, 0u32),
        EstadoTecla::Liberada => (0u32, 1u32),
        EstadoTecla::Nenhuma => (0u32, 0u32),
    };

    let info = ImInfo {
        magic: IM_MAGIC,
        versao: IM_VERSAO,
        inicializado: 1,
        dispositivos_detectados: im.dispositivos.presentes(),
        teclados_gerenciados: im.teclados(),
        mouses_gerenciados: im.mouses(),
        ultima_tecla: im.teclado.ultima_tecla as u32,
        tecla_pressionada: pressionada,
        tecla_liberada: liberada,
        mouse_x: im.mouse.estado.x,
        mouse_y: im.mouse.estado.y,
        mouse_botoes: im.mouse.estado.botoes as u32,
        mouse_rolagem: im.mouse.estado.rolagem,
        eventos_pendentes: im.eventos.qtd as u32,
        eventos_distribuidos: distribuidos,
    };
    unsafe { publicar(&info); }

    // Retorna ao usr.esp (maestro). NÃO faz loop. Nada é desenhado na tela.
    Status::SUCCESS
}
