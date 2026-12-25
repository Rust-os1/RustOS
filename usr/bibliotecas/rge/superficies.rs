use alloc::vec;
use alloc::vec::Vec;

// --------------------------- 10. Gerenciamento de superfícies ---------------------------
#[derive(Clone, Debug)]
pub struct Superficie {
    pub largura: u32,
    pub altura: u32,
    pub stride_pixels: u32,
    pub pixels: Vec<u32>, // ARGB/BGRA empacotado conforme formato_bgr
}

impl Superficie {
    pub fn nova(largura: u32, altura: u32) -> Self {
        let n = (largura as usize) * (altura as usize);
        Self { largura, altura, stride_pixels: largura, pixels: vec![0u32; n] }
    }

    pub fn limpar(&mut self, cor: u32) {
        for p in self.pixels.iter_mut() { *p = cor; }
    }

    #[inline]
    fn idx(&self, x: u32, y: u32) -> Option<usize> {
        if x < self.largura && y < self.altura {
            Some((y as usize) * (self.stride_pixels as usize) + (x as usize))
        } else { None }
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<u32> {
        self.idx(x, y).map(|i| self.pixels[i])
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, cor: u32) {
        if let Some(i) = self.idx(x, y) { self.pixels[i] = cor; }
    }
}
