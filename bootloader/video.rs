//! Handoff de vídeo do Kerma (GOP) para o espaço de usuário.
//!
//! O microkernel (Kerma) é o único componente que abre o GOP. Ele publica
//! as informações do framebuffer neste mailbox para que o driver de vídeo do
//! espaço de usuário (usr.esp + video.dr) possa desenhar na tela sem usar GOP.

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
    pub stride_pixels: u32, // pixels por linha (stride)
    pub bytes_por_pixel: u32,
    pub formato: u32, // FormatoPixel
    pub modo_atual: u32,
    pub total_modos: u32,
}

impl VideoHandoff {
    pub const fn vazio() -> Self {
        Self {
            magic: 0,
            versao: 0,
            fb_base: 0,
            fb_size: 0,
            largura: 0,
            altura: 0,
            stride_pixels: 0,
            bytes_por_pixel: 4,
            formato: FormatoPixel::Desconhecido as u32,
            modo_atual: 0,
            total_modos: 0,
        }
    }

    pub fn valido(&self) -> bool {
        self.magic == VIDEO_MAGIC
            && self.versao == VIDEO_VERSAO
            && self.fb_base != 0
            && self.largura > 0
            && self.altura > 0
            && self.stride_pixels >= self.largura
    }
}

/// Publica o handoff de vídeo no mailbox fixo (chamado pelo kerma).
pub unsafe fn publicar(handoff: &VideoHandoff) {
    let slot = VIDEO_MAILBOX_ADDR as *mut VideoHandoff;
    unsafe { core::ptr::write_volatile(slot, *handoff) };
}

/// Obtém o handoff de vídeo publicado pelo kerma (chamado pelo usr).
pub unsafe fn obter() -> Option<VideoHandoff> {
    let slot = VIDEO_MAILBOX_ADDR as *const VideoHandoff;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.valido() { Some(h) } else { None }
}
