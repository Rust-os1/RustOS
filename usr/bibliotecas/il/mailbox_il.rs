pub const IL_MAILBOX_ADDR: usize = 0x0020_C000;
pub const IL_MAGIC: u32 = 0x494C_3031; // "IL01"
pub const IL_VERSAO: u32 = 1;

// Mailbox de entrada para imagem (publicado pelo usr.esp)
pub const IL_INPUT_MAILBOX_ADDR: usize = 0x0020_D000;
pub const IL_INPUT_MAGIC: u32 = 0x494C_494E; // "ILIN"

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IlInputInfo {
    pub magic: u32,
    pub versao: u32,
    pub size: u32,
    pub reserved: u32,
    pub ptr: u64,
}

pub unsafe fn publicar_input(info: &IlInputInfo) {
    let slot = IL_INPUT_MAILBOX_ADDR as *mut IlInputInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}

pub unsafe fn ler_input() -> Option<&'static [u8]> {
    let slot = IL_INPUT_MAILBOX_ADDR as *const IlInputInfo;
    let info = unsafe { core::ptr::read_volatile(slot) };
    if info.magic != IL_INPUT_MAGIC || info.ptr == 0 || info.size == 0 { return None; }
    let slice = unsafe { core::slice::from_raw_parts(info.ptr as *const u8, info.size as usize) };
    Some(slice)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IlInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializada: u32,
    pub imagens_carregadas: u32,
    pub largura: u32,
    pub altura: u32,
    pub formato_rgba: u32,
    pub frames: u32,
    pub cache_itens: u32,
    pub ultima_operacao: u32, // 1=decode png, 2=disponibilizou
    pub pixels_ptr: u64,
    pub pixels_len: u32,
    pub reserved: u32,
}

impl IlInfo {
    pub const fn vazio() -> Self {
        Self { magic:0,versao:0,inicializada:0,imagens_carregadas:0,largura:0,altura:0,formato_rgba:0,frames:0,cache_itens:0,ultima_operacao:0,pixels_ptr:0,pixels_len:0,reserved:0 }
    }
}

pub unsafe fn publicar(info: &IlInfo) {
    let slot = IL_MAILBOX_ADDR as *mut IlInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}
