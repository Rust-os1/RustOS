// --------------------------- 7. Gerenciamento de cores ---------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Cor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Cor {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self { Self { r, g, b, a } }
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self { Self { r, g, b, a: 255 } }

    /// Empacota a cor para o formato do framebuffer (BGRX/RGBX conforme handoff).
    pub fn empacotar(&self, formato_bgr: bool) -> u32 {
        if formato_bgr {
            (self.b as u32) | ((self.g as u32) << 8) | ((self.r as u32) << 16) | ((self.a as u32) << 24)
        } else {
            (self.r as u32) | ((self.g as u32) << 8) | ((self.b as u32) << 16) | ((self.a as u32) << 24)
        }
    }

    /// Composição alpha (src sobre dst). Retorna cor opaca resultante.
    pub fn alpha_sobre(self, dst: Cor) -> Cor {
        let sa = self.a as u16;
        let da = 255u16.saturating_sub(sa);
        let r = ((self.r as u16 * sa + dst.r as u16 * da) / 255) as u8;
        let g = ((self.g as u16 * sa + dst.g as u16 * da) / 255) as u8;
        let b = ((self.b as u16 * sa + dst.b as u16 * da) / 255) as u8;
        Cor::rgb(r, g, b)
    }
}

pub const PRETO: Cor = Cor::rgb(0, 0, 0);
pub const BRANCO: Cor = Cor::rgb(255, 255, 255);
pub const VERMELHO: Cor = Cor::rgb(255, 0, 0);
pub const VERDE: Cor = Cor::rgb(0, 255, 0);
pub const AZUL: Cor = Cor::rgb(0, 0, 255);
