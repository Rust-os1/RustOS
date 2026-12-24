//! Módulo responsável por criar um console baseado no framebuffer do GOP.
//!
//! Este módulo cria um objeto `Console` que implementa a trait `DrawTarget`
//! do crate `embedded-graphics`, permitindo desenhar texto (usando a fonte
//! embutida `FONT_6X10`) diretamente no framebuffer do GOP.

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

/// Estrutura que representa o console (framebuffer do GOP) para o crate embedded-graphics.
pub struct Console {
    /// Endereço de base do framebuffer.
    fbptr: *mut u8,
    /// Largura da tela em pixels.
    fbwidth: usize,
    /// Altura da tela em pixels.
    fbheight: usize,
    /// Passo (stride) entre as linhas do framebuffer, em bytes.
    fbstride: usize,
    /// Formato de pixels do framebuffer.
    pixel_format: PixelFormat,
}

impl Console {
    /// Cria um console a partir do protocolo GOP aberto.
    pub fn novo_a_partir_do_gop(mut gop: ScopedProtocol<GraphicsOutput>) -> Self {
        // Informações do modo atual.
        let modo = gop.current_mode_info();
        let (largura, altura) = modo.resolution();

        // Endereço do framebuffer.
        let mut framebuffer = gop.frame_buffer();
        let fbptr = framebuffer.as_mut_ptr();

        Console {
            fbptr,
            fbwidth: largura,
            fbheight: altura,
            fbstride: modo.stride(),
            pixel_format: modo.pixel_format(),
        }
    }

    /// Escreve uma string na tela, na posição (x, y).
    /// O fundo de cada caractere é preenchido (preto) para evitar sobreposição.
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
        let fbsize = self.fbstride * self.fbheight * 4;
        // SAFETY: framebuffer válido durante a vida da tela.
        let fb = unsafe { core::slice::from_raw_parts_mut(self.fbptr, fbsize) };
        for b in fb.iter_mut() {
            *b = 0;
        }
    }

    /// Limpa uma faixa horizontal (em pixels) com preto.
    pub fn limpar_faixa(&mut self, y_inicio: usize, altura: usize) {
        let y_fim = core::cmp::min(y_inicio + altura, self.fbheight);
        let y_inicio = core::cmp::min(y_inicio, self.fbheight);
        let fbsize = self.fbstride * self.fbheight * 4;
        // SAFETY: framebuffer válido durante a vida da tela.
        let fb = unsafe { core::slice::from_raw_parts_mut(self.fbptr, fbsize) };
        for y in y_inicio..y_fim {
            let inicio = y * self.fbstride * 4;
            let fim = inicio + self.fbwidth * 4;
            if fim <= fbsize {
                for b in fb[inicio..fim].iter_mut() {
                    *b = 0;
                }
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
        // Cria uma fatia do framebuffer uma única vez.
        let fbsize = self.fbstride * self.fbheight * 4;
        // SAFETY: o endereço do framebuffer é válido durante a vida da tela.
        let fb = unsafe { core::slice::from_raw_parts_mut(self.fbptr, fbsize) };

        for Pixel(Point { x: px, y: py }, cor) in pixels.into_iter() {
            let x = px as usize;
            let y = py as usize;
            if x < self.fbwidth && y < self.fbheight {
                // Calcula o índice do pixel no framebuffer.
                let offset = (y * (self.fbstride * 4)) + (x * 4);
                fb[offset + 1] = cor.g();

                // Converte de RGB para BGR, se necessário.
                if self.pixel_format == PixelFormat::Bgr {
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
