//! Módulo responsável por criar um console baseado no framebuffer.
//!
//! O Kerma cria o console a partir do GOP (UEFI) e publica o handoff de vídeo.
//! O espaço de usuário cria o console a partir do handoff publicado, sem usar GOP.

use embedded_graphics::mono_font::{ascii::FONT_6X10, MonoTextStyleBuilder};
use embedded_graphics::pixelcolor::Rgb888;
use embedded_graphics::prelude::*;
use embedded_graphics::text::Text;
use uefi::boot::ScopedProtocol;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};

/// Erro do console.
#[derive(Debug)]
pub enum ConsoleErro {
    ForaDosLimites,
}

/// Formato de pixel simplificado (independente do GOP para o lado do usuário).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormatoPixel {
    Rgb,
    Bgr,
    Bitmask,
    BltOnly,
}

impl FormatoPixel {
    pub fn from_gop(pf: PixelFormat) -> Self {
        match pf {
            PixelFormat::Rgb => Self::Rgb,
            PixelFormat::Bgr => Self::Bgr,
            PixelFormat::Bitmask => Self::Bitmask,
            PixelFormat::BltOnly => Self::BltOnly,
        }
    }

    pub fn para_u32(self) -> u32 {
        match self {
            Self::Rgb => crate::video::FormatoPixel::Rgb as u32,
            Self::Bgr => crate::video::FormatoPixel::Bgr as u32,
            Self::Bitmask => crate::video::FormatoPixel::Bitmask as u32,
            Self::BltOnly => crate::video::FormatoPixel::BltOnly as u32,
        }
    }

    pub fn de_u32(v: u32) -> Self {
        match v {
            x if x == crate::video::FormatoPixel::Rgb as u32 => Self::Rgb,
            x if x == crate::video::FormatoPixel::Bgr as u32 => Self::Bgr,
            x if x == crate::video::FormatoPixel::Bitmask as u32 => Self::Bitmask,
            x if x == crate::video::FormatoPixel::BltOnly as u32 => Self::BltOnly,
            _ => Self::Bgr,
        }
    }
}

/// Estrutura que representa o console (framebuffer) para o crate embedded-graphics.
pub struct Console {
    fbptr: *mut u8,
    fbwidth: usize,
    fbheight: usize,
    fbstride: usize, // pixels por linha
    fbsize: usize,
    pixel_format: FormatoPixel,
}

impl Console {
    /// Cria um console a partir do protocolo GOP aberto (usado pelo Kerma).
    pub fn novo_a_partir_do_gop(mut gop: ScopedProtocol<GraphicsOutput>) -> Self {
        let modo = gop.current_mode_info();
        let (largura, altura) = modo.resolution();
        let mut framebuffer = gop.frame_buffer();
        let fbptr = framebuffer.as_mut_ptr();
        let fbsize = framebuffer.size();
        let pixel_format = FormatoPixel::from_gop(modo.pixel_format());
        Console {
            fbptr,
            fbwidth: largura,
            fbheight: altura,
            fbstride: modo.stride(),
            fbsize,
            pixel_format,
        }
    }

    /// Cria um console a partir de um handoff de vídeo bruto (usado pelo usr/driver).
    pub fn novo_a_partir_de_framebuffer(
        fb_base: u64,
        fb_size: usize,
        largura: usize,
        altura: usize,
        stride_pixels: usize,
        formato: FormatoPixel,
    ) -> Self {
        Console {
            fbptr: fb_base as *mut u8,
            fbwidth: largura,
            fbheight: altura,
            fbstride: stride_pixels,
            fbsize: fb_size,
            pixel_format: formato,
        }
    }

    /// Exporta informações do framebuffer como handoff de vídeo.
    pub fn handoff_video(&self, modo_atual: u32, total_modos: u32) -> crate::video::VideoHandoff {
        crate::video::VideoHandoff {
            magic: crate::video::VIDEO_MAGIC,
            versao: crate::video::VIDEO_VERSAO,
            fb_base: self.fbptr as u64,
            fb_size: self.fbsize as u64,
            largura: self.fbwidth as u32,
            altura: self.fbheight as u32,
            stride_pixels: self.fbstride as u32,
            bytes_por_pixel: 4,
            formato: self.pixel_format.para_u32(),
            modo_atual,
            total_modos,
        }
    }

    pub fn largura(&self) -> usize { self.fbwidth }
    pub fn altura(&self) -> usize { self.fbheight }
    pub fn stride_pixels(&self) -> usize { self.fbstride }
    pub fn fb_base(&self) -> *mut u8 { self.fbptr }
    pub fn fb_size(&self) -> usize { self.fbsize }
    pub fn formato(&self) -> FormatoPixel { self.pixel_format }

    /// Escreve uma string na tela, na posição (x, y).
    pub fn escrever(&mut self, texto: &str, x: i32, y: i32) -> Result<(), ConsoleErro> {
        let estilo = MonoTextStyleBuilder::new()
            .font(&FONT_6X10)
            .text_color(Rgb888::WHITE)
            .background_color(Rgb888::BLACK)
            .build();
        let texto_grafico = Text::new(texto, Point::new(x, y), estilo);
        texto_grafico.draw(&mut *self)?;
        Ok(())
    }

    /// Limpa toda a tela com preto.
    pub fn limpar(&mut self) {
        let fbsize = self.fbsize;
        let fb = unsafe { core::slice::from_raw_parts_mut(self.fbptr, fbsize) };
        for b in fb.iter_mut() { *b = 0; }
    }

    /// Limpa uma faixa horizontal (em pixels) com preto.
    pub fn limpar_faixa(&mut self, y_inicio: usize, altura: usize) {
        let y_fim = core::cmp::min(y_inicio + altura, self.fbheight);
        let y_inicio = core::cmp::min(y_inicio, self.fbheight);
        let fbsize = self.fbsize;
        let fb = unsafe { core::slice::from_raw_parts_mut(self.fbptr, fbsize) };
        for y in y_inicio..y_fim {
            let inicio = y * self.fbstride * 4;
            let fim = inicio + self.fbwidth * 4;
            if fim <= fbsize {
                for b in fb[inicio..fim].iter_mut() { *b = 0; }
            }
        }
    }
}

impl OriginDimensions for Console {
    fn size(&self) -> Size {
        Size::new(self.fbwidth as u32, self.fbheight as u32)
    }
}

impl DrawTarget for Console {
    type Color = Rgb888;
    type Error = ConsoleErro;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let fbsize = self.fbsize;
        let fb = unsafe { core::slice::from_raw_parts_mut(self.fbptr, fbsize) };

        for Pixel(Point { x: px, y: py }, cor) in pixels.into_iter() {
            let x = px as usize;
            let y = py as usize;
            if x < self.fbwidth && y < self.fbheight {
                let offset = (y * (self.fbstride * 4)) + (x * 4);
                if offset + 3 >= fbsize { return Err(ConsoleErro::ForaDosLimites); }
                fb[offset + 1] = cor.g();
                if self.pixel_format == FormatoPixel::Bgr {
                    fb[offset] = cor.b();
                    fb[offset + 2] = cor.r();
                } else {
                    fb[offset] = cor.r();
                    fb[offset + 2] = cor.b();
                }
            } else {
                return Err(ConsoleErro::ForaDosLimites);
            }
        }
        Ok(())
    }
}
