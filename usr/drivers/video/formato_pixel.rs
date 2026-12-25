use crate::console::FormatoPixel;

// 8. formatos de pixel
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatoPixelDrv { Rgb, Bgr, Bitmask, BltOnly }
impl FormatoPixelDrv {
    pub fn de_handoff(f: u32) -> Self { match FormatoPixel::de_u32(f) { FormatoPixel::Rgb=>Self::Rgb, FormatoPixel::Bgr=>Self::Bgr, FormatoPixel::Bitmask=>Self::Bitmask, FormatoPixel::BltOnly=>Self::BltOnly } }
    pub fn para_console(self) -> FormatoPixel { match self { Self::Rgb=>FormatoPixel::Rgb, Self::Bgr=>FormatoPixel::Bgr, Self::Bitmask=>FormatoPixel::Bitmask, Self::BltOnly=>FormatoPixel::BltOnly } }
    pub fn bytes_por_pixel(&self) -> usize { 4 }
}
