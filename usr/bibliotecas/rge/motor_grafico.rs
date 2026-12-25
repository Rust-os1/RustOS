use crate::video;
use crate::buffers_graficos::{BufferGrafico};
use crate::cores::Cor;
use crate::fontes_bitmap::fonte_8x8;
use crate::recorte::Rect;
use crate::superficies::Superficie;

// --------------------------- RGE core (desenho) ---------------------------
pub struct Rge {
    pub largura: u32,
    pub altura: u32,
    pub stride_pixels: u32,
    pub bytes_por_pixel: u32,
    pub formato_bgr: bool,
    pub clip: Rect,
    pub buffer: BufferGrafico,
}

impl Rge {
    pub fn novo_do_handoff() -> Option<Self> {
        let h = unsafe { video::obter() }?;
        if !h.valido() || h.fb_base == 0 { return None; }
        let formato_bgr = h.formato == (crate::video::FormatoPixel::Bgr as u32);
        let bpp = if h.bytes_por_pixel == 0 { 4 } else { h.bytes_por_pixel };
        let buffer = BufferGrafico::novo_single(h.fb_base as *mut u8, h.largura, h.altura, h.stride_pixels, bpp);
        let clip = Rect::novo(0, 0, h.largura as i32, h.altura as i32);
        Some(Self { largura: h.largura, altura: h.altura, stride_pixels: h.stride_pixels, bytes_por_pixel: bpp, formato_bgr, clip, buffer })
    }

    pub fn definir_clip(&mut self, r: Rect) {
        let tela = Rect::novo(0, 0, self.largura as i32, self.altura as i32);
        self.clip = tela.intersecao(r).unwrap_or(Rect::novo(0, 0, 0, 0));
    }

    pub fn resetar_clip(&mut self) {
        self.clip = Rect::novo(0, 0, self.largura as i32, self.altura as i32);
    }

    #[inline]
    fn dentro_clip(&self, x: i32, y: i32) -> bool { self.clip.contem(x, y) }

    #[inline]
    fn escrever_pixel_raw(&mut self, x: i32, y: i32, packed: u32) {
        if x < 0 || y < 0 { return; }
        let (ux, uy) = (x as u32, y as u32);
        if ux >= self.largura || uy >= self.altura { return; }
        let (ptr, len) = self.buffer.alvo();
        let off = ((uy as usize) * (self.stride_pixels as usize) + (ux as usize)) * (self.bytes_por_pixel as usize);
        if off + 4 > len { return; }
        unsafe {
            let p = ptr.add(off) as *mut u32;
            core::ptr::write_volatile(p, packed);
        }
    }

    // 1. Desenho de pixels
    pub fn pixel(&mut self, x: i32, y: i32, cor: Cor) {
        if !self.dentro_clip(x, y) { return; }
        let packed = cor.empacotar(self.formato_bgr);
        self.escrever_pixel_raw(x, y, packed);
    }

    pub fn pixel_alpha(&mut self, x: i32, y: i32, cor: Cor) {
        if !self.dentro_clip(x, y) { return; }
        if cor.a == 255 { self.pixel(x, y, cor); return; }
        if cor.a == 0 { return; }
        // lê dst
        let (ux, uy) = (x as u32, y as u32);
        let (ptr, len) = self.buffer.alvo();
        let off = ((uy as usize) * (self.stride_pixels as usize) + (ux as usize)) * (self.bytes_por_pixel as usize);
        if off + 4 > len { return; }
        let dst_packed = unsafe { core::ptr::read_volatile(ptr.add(off) as *const u32) };
        let dst = desempacotar(dst_packed, self.formato_bgr);
        let out = cor.alpha_sobre(dst);
        self.escrever_pixel_raw(x, y, out.empacotar(self.formato_bgr));
    }

    // 2. Desenho de linhas (Bresenham)
    pub fn linha(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, cor: Cor) {
        let mut x = x0;
        let mut y = y0;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -((y1 - y0).abs());
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.pixel(x, y, cor);
            if x == x1 && y == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x += sx; }
            if e2 <= dx { err += dx; y += sy; }
        }
    }

    // 3. Desenho de retângulos
    pub fn retangulo_contorno(&mut self, r: Rect, cor: Cor) {
        self.linha(r.x, r.y, r.x + r.w - 1, r.y, cor);
        self.linha(r.x, r.y + r.h - 1, r.x + r.w - 1, r.y + r.h - 1, cor);
        self.linha(r.x, r.y, r.x, r.y + r.h - 1, cor);
        self.linha(r.x + r.w - 1, r.y, r.x + r.w - 1, r.y + r.h - 1, cor);
    }

    pub fn retangulo_preenchido(&mut self, r: Rect, cor: Cor) {
        let tela = Rect::novo(0, 0, self.largura as i32, self.altura as i32);
        let Some(r1) = tela.intersecao(r) else { return; };
        let Some(r2) = self.clip.intersecao(r1) else { return; };
        let packed = cor.empacotar(self.formato_bgr);
        for yy in r2.y..(r2.y + r2.h) {
            for xx in r2.x..(r2.x + r2.w) {
                self.escrever_pixel_raw(xx, yy, packed);
            }
        }
    }

    // 4. Desenho de círculos (midpoint)
    pub fn circulo_contorno(&mut self, cx: i32, cy: i32, raio: i32, cor: Cor) {
        if raio < 0 { return; }
        let mut x = raio;
        let mut y = 0;
        let mut err = 0;
        while x >= y {
            self.pixel(cx + x, cy + y, cor);
            self.pixel(cx + y, cy + x, cor);
            self.pixel(cx - y, cy + x, cor);
            self.pixel(cx - x, cy + y, cor);
            self.pixel(cx - x, cy - y, cor);
            self.pixel(cx - y, cy - x, cor);
            self.pixel(cx + y, cy - x, cor);
            self.pixel(cx + x, cy - y, cor);
            y += 1;
            if err <= 0 { err += 2 * y + 1; }
            if err > 0 { x -= 1; err -= 2 * x + 1; }
        }
    }

    pub fn circulo_preenchido(&mut self, cx: i32, cy: i32, raio: i32, cor: Cor) {
        if raio < 0 { return; }
        let mut x = raio;
        let mut y = 0;
        let mut err = 0;
        while x >= y {
            self.linha_h(cx - x, cx + x, cy + y, cor);
            self.linha_h(cx - x, cx + x, cy - y, cor);
            self.linha_h(cx - y, cx + y, cy + x, cor);
            self.linha_h(cx - y, cx + y, cy - x, cor);
            y += 1;
            if err <= 0 { err += 2 * y + 1; }
            if err > 0 { x -= 1; err -= 2 * x + 1; }
        }
    }

    fn linha_h(&mut self, x0: i32, x1: i32, y: i32, cor: Cor) {
        let (a, b) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        for x in a..=b { self.pixel(x, y, cor); }
    }

    // 5. Renderização de fontes (bitmap 8x8 embutido, ASCII básico)
    pub fn desenhar_char(&mut self, c: u8, x: i32, y: i32, cor: Cor, escala: i32) {
        let glyph = fonte_8x8(c);
        let esc = if escala < 1 { 1 } else { escala };
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..8i32 {
                let on = (bits & (1u8 << (7 - col as u8))) != 0;
                if on {
                    for dy in 0..esc {
                        for dx in 0..esc {
                            self.pixel(x + col * esc + dx, y + (row as i32) * esc + dy, cor);
                        }
                    }
                }
            }
        }
    }

    pub fn desenhar_texto(&mut self, texto: &str, x: i32, y: i32, cor: Cor, escala: i32) {
        let esc = if escala < 1 { 1 } else { escala };
        let mut cx = x;
        let mut cy = y;
        for &b in texto.as_bytes() {
            if b == b'\n' { cx = x; cy += 8 * esc; continue; }
            self.desenhar_char(b, cx, cy, cor, esc);
            cx += 8 * esc;
        }
    }

    // 6. Renderização de imagens (blit de superfície)
    pub fn blit_superficie(&mut self, src: &Superficie, dst_x: i32, dst_y: i32) {
        for y in 0..(src.altura as i32) {
            for x in 0..(src.largura as i32) {
                if let Some(px) = src.pixel(x as u32, y as u32) {
                    // px já empacotado; desenha direto respeitando clip
                    let dx = dst_x + x;
                    let dy = dst_y + y;
                    if !self.dentro_clip(dx, dy) { continue; }
                    self.escrever_pixel_raw(dx, dy, px);
                }
            }
        }
    }

    // 9. Composição de imagens (alpha blend de superfície)
    pub fn compor_superficie_alpha(&mut self, src: &Superficie, dst_x: i32, dst_y: i32) {
        for y in 0..(src.altura as i32) {
            for x in 0..(src.largura as i32) {
                if let Some(px) = src.pixel(x as u32, y as u32) {
                    let cor = desempacotar(px, self.formato_bgr);
                    self.pixel_alpha(dst_x + x, dst_y + y, cor);
                }
            }
        }
    }

    // 11. Atualização parcial da tela
    pub fn atualizar_regiao(&mut self, r: Rect) { self.buffer.flush_regiao(r); }
    pub fn atualizar_tela(&mut self) { self.buffer.flush_total(); }

    // 12. Gerenciamento de buffers gráficos (exposição)
    pub fn ativar_double_buffer(&mut self) { self.buffer.ativar_double(); }
}

pub fn desempacotar(packed: u32, formato_bgr: bool) -> Cor {
    if formato_bgr {
        let b = (packed & 0xFF) as u8;
        let g = ((packed >> 8) & 0xFF) as u8;
        let r = ((packed >> 16) & 0xFF) as u8;
        let a = ((packed >> 24) & 0xFF) as u8;
        Cor::rgba(r, g, b, a)
    } else {
        let r = (packed & 0xFF) as u8;
        let g = ((packed >> 8) & 0xFF) as u8;
        let b = ((packed >> 16) & 0xFF) as u8;
        let a = ((packed >> 24) & 0xFF) as u8;
        Cor::rgba(r, g, b, a)
    }
}
