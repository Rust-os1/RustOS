//! RGE - RustOS Graphics Engine (rge.bib)
//! Biblioteca gráfica separada do usr.esp (primeira biblioteca do sistema).
//!
//! Responsabilidades:
//! 1. Desenho de pixels
//! 2. Desenho de linhas
//! 3. Desenho de retângulos
//! 4. Desenho de círculos
//! 5. Renderização de fontes
//! 6. Renderização de imagens
//! 7. Gerenciamento de cores
//! 8. Recorte de regiões (clipping)
//! 9. Composição de imagens
//! 10. Gerenciamento de superfícies
//! 11. Atualização parcial da tela
//! 12. Gerenciamento de buffers gráficos

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod video;
mod cores;
mod recorte;
mod superficies;
mod buffers_graficos;
mod fontes_bitmap;
mod motor_grafico;
mod mailbox_rge;

use uefi::prelude::*;
use crate::mailbox_rge::{publicar, RgeInfo, RGE_RECURSOS_TODOS, RGE_MAGIC, RGE_VERSAO};
use crate::motor_grafico::Rge;

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    // Inicializa a RGE por debaixo dos panos e publica o estado.
    // A frase do sistema passa a ser renderizada pela biblioteca FL (fl.bib).

    if let Some(rge) = Rge::novo_do_handoff() {
        let info = RgeInfo {
            magic: RGE_MAGIC,
            versao: RGE_VERSAO,
            inicializada: 1,
            largura: rge.largura,
            altura: rge.altura,
            stride_pixels: rge.stride_pixels,
            bytes_por_pixel: rge.bytes_por_pixel,
            formato_bgr: if rge.formato_bgr { 1 } else { 0 },
            recursos: RGE_RECURSOS_TODOS,
        };
        unsafe { publicar(&info); }
    } else {
        let info = RgeInfo { magic: RGE_MAGIC, versao: RGE_VERSAO, inicializada: 0, ..RgeInfo::vazio() };
        unsafe { publicar(&info); }
    }

    // Retorna ao usr.esp (maestro). NÃO faz loop. Nada é desenhado na tela.
    Status::SUCCESS
}
