use crate::formato_pixel::FormatoPixelDrv;

// 9. modos
#[derive(Clone, Copy, Debug)]
pub struct ModoVideo { pub largura: u32, pub altura: u32, pub stride_pixels: u32, pub formato: FormatoPixelDrv }
