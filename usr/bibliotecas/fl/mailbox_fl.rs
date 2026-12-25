pub const FL_MAILBOX_ADDR: usize = 0x0020_B000;
pub const FL_MAGIC: u32 = 0x464C_3031; // "FL01"
pub const FL_VERSAO: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializada: u32,
    pub fontes_carregadas: u32,
    pub familias: u32,
    pub glifos_cache: u32,
    pub tamanho_padrao: u32,
    pub unicode_suportado: u32,
    pub antialiasing: u32,
    pub fallback_ativo: u32,
    pub frase_desenhada: u32,
    pub buffer_ptr: u64,
    pub buffer_len: u32,
    pub largura: u32,
    pub altura: u32,
    pub stride: u32,
    pub bpp: u32,
    pub formato: u32,
}

impl FlInfo {
    pub const fn vazio() -> Self {
        Self { magic: 0, versao: 0, inicializada: 0, fontes_carregadas: 0, familias: 0, glifos_cache: 0, tamanho_padrao: 0, unicode_suportado: 0, antialiasing: 0, fallback_ativo: 0, frase_desenhada: 0, buffer_ptr:0, buffer_len:0, largura:0, altura:0, stride:0, bpp:0, formato:0 }
    }
}

pub unsafe fn publicar(info: &FlInfo) {
    let slot = FL_MAILBOX_ADDR as *mut FlInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}
