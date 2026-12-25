use alloc::vec;
use alloc::vec::Vec;
use crate::recorte::Rect;

// --------------------------- 12. Gerenciamento de buffers gráficos ---------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModoBuffer { Single, Double }

pub struct BufferGrafico {
    pub modo: ModoBuffer,
    pub largura: u32,
    pub altura: u32,
    pub stride_pixels: u32,
    pub bytes_por_pixel: u32,
    pub front: *mut u8,
    pub back: Vec<u8>,
}

impl BufferGrafico {
    pub fn novo_single(front: *mut u8, largura: u32, altura: u32, stride_pixels: u32, bytes_por_pixel: u32) -> Self {
        Self { modo: ModoBuffer::Single, largura, altura, stride_pixels, bytes_por_pixel, front, back: Vec::new() }
    }

    pub fn ativar_double(&mut self) {
        let bytes = (self.stride_pixels as usize) * (self.altura as usize) * (self.bytes_por_pixel as usize);
        self.back = vec![0u8; bytes];
        self.modo = ModoBuffer::Double;
    }

    pub fn alvo(&mut self) -> (*mut u8, usize) {
        let bytes = (self.stride_pixels as usize) * (self.altura as usize) * (self.bytes_por_pixel as usize);
        match self.modo {
            ModoBuffer::Single => (self.front, bytes),
            ModoBuffer::Double => { let len = self.back.len(); (self.back.as_mut_ptr(), len) }
        }
    }

    /// 11. Atualização parcial da tela (flush de região).
    pub fn flush_regiao(&mut self, r: Rect) {
        if self.modo != ModoBuffer::Double { return; }
        let bpp = self.bytes_por_pixel as usize;
        let stride = self.stride_pixels as usize;
        let w = self.largura as i32;
        let h = self.altura as i32;
        let tela = Rect::novo(0, 0, w, h);
        let Some(rr) = tela.intersecao(r) else { return; };
        let front = self.front as *mut u8;
        let back = self.back.as_ptr();
        let total = (stride * (self.altura as usize)) * bpp;
        for y in rr.y..(rr.y + rr.h) {
            let off = ((y as usize) * stride + (rr.x as usize)) * bpp;
            let bytes = (rr.w as usize) * bpp;
            if off + bytes <= total && off + bytes <= self.back.len() {
                unsafe {
                    core::ptr::copy_nonoverlapping(back.add(off), front.add(off), bytes);
                }
            }
        }
    }

    pub fn flush_total(&mut self) {
        if self.modo != ModoBuffer::Double { return; }
        let total = self.back.len();
        unsafe { core::ptr::copy_nonoverlapping(self.back.as_ptr(), self.front, total); }
    }
}
