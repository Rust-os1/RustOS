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
use crate::cores::Cor;
use crate::mailbox_rge::{publicar, RgeInfo, RGE_RECURSOS_TODOS, RGE_MAGIC, RGE_VERSAO};
use crate::motor_grafico::Rge;
use crate::recorte::Rect;
use crate::superficies::Superficie;

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    // Inicializa a RGE a partir do handoff do Kerma e publica o estado.

    if let Some(mut rge) = Rge::novo_do_handoff() {
        // Prepara superfície de teste (demonstra superfícies/imagens/composição/cores).
        let mut surf = Superficie::nova(32, 16);
        surf.limpar(Cor::rgb(0, 0, 0).empacotar(rge.formato_bgr));
        for y in 0..16u32 {
            for x in 0..32u32 {
                surf.set_pixel(x, y, Cor::rgb((x * 8) as u8, (y * 16) as u8, 64).empacotar(rge.formato_bgr));
            }
        }

        // Usa buffer gráfico + clipping + desenho para renderizar a frase do sistema.
        rge.ativar_double_buffer();
        rge.resetar_clip();
        let bg = Cor::rgb(0, 0, 0);
        let fg = Cor::rgb(255, 255, 255);
        rge.retangulo_preenchido(Rect::novo(0, 0, rge.largura as i32, rge.altura as i32), bg);

        // Exercita primitivas da RGE (pixel/linha/retângulo/círculo) em área fora do texto.
        rge.pixel(2, 2, fg);
        rge.linha(0, 0, 20, 0, fg);
        rge.retangulo_contorno(Rect::novo(0, 30, 24, 12), fg);
        rge.circulo_contorno(12, 60, 8, fg);

        // Composição de imagem/superfície (offscreen) antes do texto.
        rge.blit_superficie(&surf, 0, 0);

        // Renderização de fonte/texto pela RGE.
        rge.desenhar_texto("RustOS Beta v0.2 mai6", 10, 10, fg, 1);

        // Atualização parcial da tela (região do texto) + flush.
        rge.atualizar_regiao(Rect::novo(0, 0, 320, 40));
        rge.atualizar_tela();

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

    // Retorna ao usr.esp (maestro). NÃO faz loop.
    Status::SUCCESS
}
