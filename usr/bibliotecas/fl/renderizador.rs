use crate::cache::CacheGlifos;
use crate::fontes_bitmap;
use crate::metricas::MetricasFonte;
use crate::unicode::{eh_unicode_suportado, normalizar_para_bitmap};
use crate::video::{FormatoPixel, VideoHandoff};
extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone, Copy)]
pub struct Cor {
    pub r: u8, pub g: u8, pub b: u8,
}
impl Cor {
    pub const fn rgb(r:u8,g:u8,b:u8)->Self{Self{r,g,b}}
    pub fn empacotar(self, formato: u32, bytes_por_pixel: u32) -> u32 {
        if bytes_por_pixel == 3 {
            let (r,g,b) = (self.r as u32, self.g as u32, self.b as u32);
            if formato == FormatoPixel::Bgr as u32 { b | (g<<8) | (r<<16) } else { r | (g<<8) | (b<<16) }
        } else {
            let (r,g,b) = (self.r as u32, self.g as u32, self.b as u32);
            if formato == FormatoPixel::Bgr as u32 { b | (g<<8) | (r<<16) } else { r | (g<<8) | (b<<16) }
        }
    }
}

pub struct RenderizadorFonte {
    pub largura: u32,
    pub altura: u32,
    pub stride: u32,
    pub bpp: u32,
    pub formato: u32,
    pub buffer: Vec<u8>,
    pub metricas: MetricasFonte,
    pub cache: CacheGlifos,
    pub antialiasing: bool,
    pub fallback_ativo: bool,
    pub glifos_renderizados: u32,
}

impl RenderizadorFonte {
    pub fn novo(h: &VideoHandoff) -> Self {
        let size = ((h.stride_pixels * h.altura) * h.bytes_por_pixel) as usize;
        Self {
            largura: h.largura,
            altura: h.altura,
            stride: h.stride_pixels,
            bpp: h.bytes_por_pixel,
            formato: h.formato,
            buffer: vec![0u8; size],
            metricas: MetricasFonte::padrao(),
            cache: CacheGlifos::novo(),
            antialiasing: true,
            fallback_ativo: true,
            glifos_renderizados: 0,
        }
    }

    fn put_pixel(&mut self, x: i32, y: i32, cor: Cor) {
        if x < 0 || y < 0 { return; }
        let (x, y) = (x as u32, y as u32);
        if x >= self.largura || y >= self.altura { return; }
        let off = ((y * self.stride + x) * self.bpp) as usize;
        let p = cor.empacotar(self.formato, self.bpp);
        if off + (self.bpp as usize) > self.buffer.len() { return; }
        if self.bpp == 4 {
            self.buffer[off..off+4].copy_from_slice(&p.to_le_bytes());
        } else if self.bpp == 3 {
            self.buffer[off] = (p & 0xFF) as u8;
            self.buffer[off+1] = ((p >> 8) & 0xFF) as u8;
            self.buffer[off+2] = ((p >> 16) & 0xFF) as u8;
        }
    }

    fn blend_pixel(&mut self, x: i32, y: i32, cor: Cor, alpha: u8) {
        if !self.antialiasing || alpha >= 250 { self.put_pixel(x,y,cor); return; }
        if alpha == 0 { return; }
        // antialiasing simples: mistura com preto (fundo padrão)
        let a = alpha as u16;
        let c = Cor::rgb(((cor.r as u16 * a)/255) as u8, ((cor.g as u16 * a)/255) as u8, ((cor.b as u16 * a)/255) as u8);
        self.put_pixel(x,y,c);
    }

    pub fn limpar(&mut self, cor: Cor) {
        let mut y = 0u32;
        while y < self.altura {
            let mut x = 0u32;
            while x < self.largura {
                self.put_pixel(x as i32, y as i32, cor);
                x += 1;
            }
            y += 1;
        }
    }

    // Kerning simples (pares comuns)
    pub fn kerning(&self, a: char, b: char) -> i32 {
        match (a,b) {
            ('A','V') | ('V','A') | ('T','o') | ('T','a') => -1,
            ('W','A') | ('A','W') => -1,
            _ => 0,
        }
    }

    pub fn desenhar_glifo(&mut self, ch: char, x: i32, y: i32, cor: Cor) {
        let ch = if eh_unicode_suportado(ch) { normalizar_para_bitmap(ch) } else if self.fallback_ativo { '?' } else { ' ' };
        let g = fontes_bitmap::glifo_8x8(ch);
        let escala = if self.metricas.escala == 0 { 1 } else { self.metricas.escala as i32 };
        let chave = CacheGlifos::chave(ch, escala as u32);
        if self.cache.obter(chave).is_none() {
            self.cache.inserir(chave, (8*escala) as u8, (8*escala) as u8);
        }

        let mut row = 0i32;
        while row < 8 {
            let bits = g[row as usize];
            let mut col = 0i32;
            while col < 8 {
                let mask = 0x80u8 >> col;
                if (bits & mask) != 0 {
                    let mut sy = 0i32;
                    while sy < escala {
                        let mut sx = 0i32;
                        while sx < escala {
                            // antialiasing simples nas bordas quando escalado
                            let alpha = if self.antialiasing && escala > 1 && (sx == 0 || sy == 0 || sx == escala-1 || sy == escala-1) { 220 } else { 255 };
                            self.blend_pixel(x + col*escala + sx, y + row*escala + sy, cor, alpha);
                            sx += 1;
                        }
                        sy += 1;
                    }
                }
                col += 1;
            }
            row += 1;
        }
        self.glifos_renderizados += 1;
    }

    pub fn desenhar_texto(&mut self, texto: &str, x: i32, y: i32, cor: Cor) {
        let mut cx = x;
        let mut cy = y;
        let mut prev: Option<char> = None;
        for ch in texto.chars() {
            if ch == '\n' {
                cy += self.metricas.altura_linha as i32;
                cx = x;
                prev = None;
                continue;
            }
            if let Some(p) = prev { cx += self.kerning(p, ch); }
            self.desenhar_glifo(ch, cx, cy, cor);
            cx += self.metricas.avancamento();
            prev = Some(ch);
        }
    }
}
