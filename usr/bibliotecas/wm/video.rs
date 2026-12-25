// Handoff de vídeo publicado pelo Kerma (mailbox fixo).
pub const HANDOFF_ADDR: usize = 0x001F_F000;
pub const HANDOFF_MAGIC: u32 = 0x524F_5356; // "ROSV"

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VideoHandoff {
    pub magic: u32,
    pub versao: u32,
    pub framebuffer_base: u64,
    pub framebuffer_size: u64,
    pub largura: u32,
    pub altura: u32,
    pub stride_pixels: u32,
    pub bytes_por_pixel: u32,
    pub pixel_format_bgr: u32,
}

pub fn obter_handoff() -> Option<VideoHandoff> {
    let slot = HANDOFF_ADDR as *const VideoHandoff;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.magic == HANDOFF_MAGIC && h.versao == 1 && h.framebuffer_base != 0 && h.bytes_por_pixel == 4 {
        Some(h)
    } else {
        None
    }
}
