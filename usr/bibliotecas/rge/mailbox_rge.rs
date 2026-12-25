// --------------------------- Mailbox (estado publicado da RGE) ---------------------------
pub const RGE_MAILBOX_ADDR: usize = 0x0020_3000;
pub const RGE_MAGIC: u32 = 0x5247_4521; // "RGE!"
pub const RGE_VERSAO: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RgeInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializada: u32,
    pub largura: u32,
    pub altura: u32,
    pub stride_pixels: u32,
    pub bytes_por_pixel: u32,
    pub formato_bgr: u32,
    pub recursos: u32, // bitmask das capacidades
}

impl RgeInfo {
    pub const fn vazio() -> Self {
        Self { magic: 0, versao: 0, inicializada: 0, largura: 0, altura: 0, stride_pixels: 0, bytes_por_pixel: 0, formato_bgr: 0, recursos: 0 }
    }
}

// bits de recursos
pub const RGE_REC_PIXEL: u32      = 1 << 0;
pub const RGE_REC_LINHA: u32      = 1 << 1;
pub const RGE_REC_RETANGULO: u32  = 1 << 2;
pub const RGE_REC_CIRCULO: u32    = 1 << 3;
pub const RGE_REC_FONTE: u32      = 1 << 4;
pub const RGE_REC_IMAGEM: u32     = 1 << 5;
pub const RGE_REC_COR: u32        = 1 << 6;
pub const RGE_REC_CLIP: u32       = 1 << 7;
pub const RGE_REC_COMPOSICAO: u32 = 1 << 8;
pub const RGE_REC_SUPERFICIE: u32 = 1 << 9;
pub const RGE_REC_UPDATE_PARCIAL: u32 = 1 << 10;
pub const RGE_REC_BUFFERS: u32    = 1 << 11;
pub const RGE_RECURSOS_TODOS: u32 = (1 << 12) - 1;

pub unsafe fn publicar(info: &RgeInfo) {
    let slot = RGE_MAILBOX_ADDR as *mut RgeInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}

pub unsafe fn obter() -> Option<RgeInfo> {
    let slot = RGE_MAILBOX_ADDR as *const RgeInfo;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.magic == RGE_MAGIC && h.versao == RGE_VERSAO && h.inicializada == 1 { Some(h) } else { None }
}
