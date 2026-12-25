//! FL - Font Library (fl.bib)
//! Biblioteca separada do usr.esp (gerenciador de fontes).
//!
//! Responsabilidades:
//! 1. Carregamento de arquivos de fontes.
//! 2. Suporte a fontes TrueType (.ttf).
//! 3. Suporte a fontes OpenType (.otf).
//! 4. Suporte a fontes bitmap.
//! 5. Interpretação de tabelas tipográficas.
//! 6. Renderização de caracteres.
//! 7. Gerenciamento de glifos.
//! 8. Gerenciamento de tamanhos de fontes.
//! 9. Gerenciamento de estilos tipográficos.
//! 10. Gerenciamento de famílias de fontes.
//! 11. Gerenciamento de negrito e itálico.
//! 12. Suporte a caracteres Unicode.
//! 13. Suporte a acentuação.
//! 14. Suporte a diferentes alfabetos.
//! 15. Kerning (espaçamento entre pares de caracteres).
//! 16. Controle de espaçamento entre letras.
//! 17. Controle de altura das linhas.
//! 18. Gerenciamento de métricas tipográficas.
//! 19. Cache de glifos.
//! 20. Antialiasing de fontes.
//! 21. Escalonamento de fontes.
//! 22. Fallback entre fontes.
//! 23. Gerenciamento de fontes do sistema.
//! 24. Disponibilização de fontes para o UI Framework.
//!
//! A frase do sistema "RustOS Beta v0.2 mai8" é renderizada por esta biblioteca.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod video;
mod mailbox_fl;
mod fontes_bitmap;
mod unicode;
mod metricas;
mod cache;
mod ttf;
mod otf;
mod renderizador;
mod gerenciador_fontes;

use uefi::prelude::*;
use crate::gerenciador_fontes::{EstiloFonte, GerenciadorFontes};
use crate::mailbox_fl::{publicar, FlInfo, FL_MAGIC, FL_VERSAO};

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    let mut fl = GerenciadorFontes::novo();

    // 4/23. fonte bitmap padrão do sistema
    fl.carregar_bitmap_padrao();

    // 1/2/5. tentativa de carregamento TTF (bytes vazios = sem arquivo; suporte presente)
    let ttf_exemplo: &[u8] = &[];
    fl.carregar_ttf(ttf_exemplo);

    // 1/3/5. tentativa de carregamento OTF
    let otf_exemplo: &[u8] = &[];
    fl.carregar_otf(otf_exemplo);

    // 8/9/11/16/17/18/20/21/22 configurações padrão
    fl.definir_tamanho(8);
    fl.definir_estilo(EstiloFonte::Regular);
    fl.definir_espacamento_letras(0);
    fl.definir_altura_linha(10);
    fl.definir_escala(1);
    fl.antialiasing = true;
    fl.fallback_ativo = true;
    fl.unicode_suportado = true;

    // 6/7/12/13/14/15/19/24 e renderização da frase do sistema via FL (em buffer offscreen)
    let mut buffer_ptr: u64 = 0;
    let mut buffer_len: u32 = 0;
    let mut largura: u32 = 0;
    let mut altura: u32 = 0;
    let mut stride: u32 = 0;
    let mut bpp: u32 = 0;
    let mut formato: u32 = 0;
    let mut buffer_hold: Option<alloc::vec::Vec<u8>> = None;
    if let Some(handoff) = unsafe { video::obter() } {
        let mut r = crate::renderizador::RenderizadorFonte::novo(&handoff);
        r.metricas = fl.metricas;
        r.cache = fl.cache;
        r.antialiasing = fl.antialiasing;
        r.fallback_ativo = fl.fallback_ativo;
        let bg = crate::renderizador::Cor::rgb(0,0,0);
        let fg = crate::renderizador::Cor::rgb(255,255,255);
        r.limpar(bg);
        r.desenhar_texto("RustOS Beta v0.2 mai8", 10, 10, fg);
        fl.cache = r.cache;
        fl.metricas = r.metricas;
        fl.frase_desenhada = true;
        largura = r.largura; altura = r.altura; stride = r.stride; bpp = r.bpp; formato = r.formato;
        buffer_ptr = r.buffer.as_ptr() as u64;
        buffer_len = r.buffer.len() as u32;
        buffer_hold = Some(r.buffer);
    }

    fl.inicializada = true;

    let info = FlInfo {
        magic: FL_MAGIC,
        versao: FL_VERSAO,
        inicializada: 1,
        fontes_carregadas: fl.fontes_disponiveis(),
        familias: fl.familias_total(),
        glifos_cache: fl.cache.qtd,
        tamanho_padrao: fl.metricas.tamanho_px,
        unicode_suportado: if fl.unicode_suportado { 1 } else { 0 },
        antialiasing: if fl.antialiasing { 1 } else { 0 },
        fallback_ativo: if fl.fallback_ativo { 1 } else { 0 },
        frase_desenhada: if fl.frase_desenhada { 1 } else { 0 },
        buffer_ptr,
        buffer_len,
        largura,
        altura,
        stride,
        bpp,
        formato,
    };
    unsafe { publicar(&info); }

    // Mantém buffer vivo para o usr.esp (maestro) blitar na tela.
    core::mem::forget(buffer_hold);
    core::mem::forget(fl);

    // Retorna ao usr.esp (maestro). NÃO faz loop. Não desenha no framebuffer.
    Status::SUCCESS
}
