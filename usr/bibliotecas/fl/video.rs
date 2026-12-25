//! Handoff de vídeo publicado pelo Kerma (mailbox fixo).

pub const VIDEO_MAILBOX_ADDR: usize = 0x0020_1000;
pub const VIDEO_MAGIC: u32 = 0x5644_5246; // "VDRF"
pub const VIDEO_VERSAO: u32 = 1;

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatoPixel {
    Rgb = 0,
    Bgr = 1,
    Bitmask = 2,
    BltOnly = 3,
    Desconhecido = 255,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VideoHandoff {
    pub magic: u32,
    pub versao: u32,
    pub fb_base: u64,
    pub fb_size: u64,
    pub largura: u32,
    pub altura: u32,
    pub stride_pixels: u32,
    pub bytes_por_pixel: u32,
    pub formato: u32,
    pub modo_atual: u32,
    pub total_modos: u32,
}

impl VideoHandoff {
    pub fn valido(&self) -> bool {
        self.magic == VIDEO_MAGIC
            && self.versao == VIDEO_VERSAO
            && self.fb_base != 0
            && self.largura > 0
            && self.altura > 0
            && self.stride_pixels >= self.largura
    }
}

pub unsafe fn obter() -> Option<VideoHandoff> {
    let slot = VIDEO_MAILBOX_ADDR as *const VideoHandoff;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.valido() { Some(h) } else { None }
}
