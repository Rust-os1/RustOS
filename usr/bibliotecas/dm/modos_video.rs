// --------------------------- 4/5/10. Resoluções / taxas / modos ---------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModoVideo {
    pub largura: u32,
    pub altura: u32,
    pub taxa_hz: u32,
    pub bits_por_pixel: u16,
}

impl ModoVideo {
    pub const fn novo(largura: u32, altura: u32, taxa_hz: u32, bits_por_pixel: u16) -> Self {
        Self { largura, altura, taxa_hz, bits_por_pixel }
    }
}
