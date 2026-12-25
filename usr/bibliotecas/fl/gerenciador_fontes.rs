extern crate alloc;
use alloc::vec::Vec;

use crate::cache::CacheGlifos;
use crate::metricas::MetricasFonte;
use crate::otf::FonteOtf;
use crate::renderizador::{Cor, RenderizadorFonte};
use crate::ttf::FonteTtf;
use crate::video::VideoHandoff;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EstiloFonte {
    Regular,
    Negrito,
    Italico,
    NegritoItalico,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TipoFonte {
    Bitmap,
    TrueType,
    OpenType,
}

#[derive(Clone)]
pub struct FamiliaFonte {
    pub nome: &'static str,
    pub tipo: TipoFonte,
    pub estilo: EstiloFonte,
}

pub struct GerenciadorFontes {
    pub inicializada: bool,
    pub familias: Vec<FamiliaFonte>,
    pub ttf: Option<FonteTtf>,
    pub otf: Option<FonteOtf>,
    pub metricas: MetricasFonte,
    pub cache: CacheGlifos,
    pub fallback_ativo: bool,
    pub antialiasing: bool,
    pub unicode_suportado: bool,
    pub frase_desenhada: bool,
}

impl GerenciadorFontes {
    pub fn novo() -> Self {
        Self {
            inicializada: false,
            familias: Vec::new(),
            ttf: None,
            otf: None,
            metricas: MetricasFonte::padrao(),
            cache: CacheGlifos::novo(),
            fallback_ativo: true,
            antialiasing: true,
            unicode_suportado: true,
            frase_desenhada: false,
        }
    }

    // 1. Carregamento de arquivos de fontes (a partir de bytes; padrão embutido)
    pub fn carregar_bitmap_padrao(&mut self) {
        self.familias.push(FamiliaFonte { nome: "RustOS-Bitmap", tipo: TipoFonte::Bitmap, estilo: EstiloFonte::Regular });
        self.familias.push(FamiliaFonte { nome: "RustOS-Bitmap", tipo: TipoFonte::Bitmap, estilo: EstiloFonte::Negrito });
        self.familias.push(FamiliaFonte { nome: "RustOS-Bitmap", tipo: TipoFonte::Bitmap, estilo: EstiloFonte::Italico });
    }

    // 2. Suporte a fontes TrueType (.ttf)
    pub fn carregar_ttf(&mut self, bytes: &[u8]) {
        let f = FonteTtf::carregar(bytes);
        if f.carregada {
            self.familias.push(FamiliaFonte { nome: "RustOS-TTF", tipo: TipoFonte::TrueType, estilo: EstiloFonte::Regular });
            self.ttf = Some(f);
        }
    }

    // 3. Suporte a fontes OpenType (.otf)
    pub fn carregar_otf(&mut self, bytes: &[u8]) {
        let f = FonteOtf::carregar(bytes);
        if f.carregada {
            self.familias.push(FamiliaFonte { nome: "RustOS-OTF", tipo: TipoFonte::OpenType, estilo: EstiloFonte::Regular });
            self.otf = Some(f);
        }
    }

    // 8/9/10/11/16/17/21 configurações
    pub fn definir_tamanho(&mut self, px: u32) { self.metricas.tamanho_px = px; self.metricas.altura_linha = px + 2; }
    pub fn definir_estilo(&mut self, _estilo: EstiloFonte) { /* estilo selecionado na renderização/família */ }
    pub fn definir_espacamento_letras(&mut self, v: i32) { self.metricas.espacamento_letras = v; }
    pub fn definir_altura_linha(&mut self, v: u32) { self.metricas.altura_linha = v; }
    pub fn definir_escala(&mut self, escala: u32) { self.metricas.escala = if escala == 0 { 1 } else { escala }; }

    // 24. Disponibilização de fontes para o UI Framework (estado publicado via mailbox no entry)
    pub fn fontes_disponiveis(&self) -> u32 { self.familias.len() as u32 }
    pub fn familias_total(&self) -> u32 {
        // conta nomes distintos (simples)
        let mut n = 0u32;
        let mut i = 0;
        while i < self.familias.len() {
            let mut seen = false;
            let mut j = 0;
            while j < i { if self.familias[j].nome == self.familias[i].nome { seen = true; break; } j+=1; }
            if !seen { n += 1; }
            i += 1;
        }
        n
    }

    // Desenha a frase do sistema usando a FL (renderização de fonte + métricas + cache + fallback).
    pub fn desenhar_frase_sistema(&mut self, handoff: &VideoHandoff, frase: &str) {
        let mut r = RenderizadorFonte::novo(handoff);
        r.metricas = self.metricas;
        r.cache = self.cache;
        r.antialiasing = self.antialiasing;
        r.fallback_ativo = self.fallback_ativo;

        let bg = Cor::rgb(0, 0, 0);
        let fg = Cor::rgb(255, 255, 255);
        r.limpar(bg);
        r.desenhar_texto(frase, 10, 10, fg);

        // preserva cache/contadores
        self.cache = r.cache;
        self.metricas = r.metricas;
        self.frase_desenhada = true;
    }
}
