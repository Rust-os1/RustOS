pub const PS_MOUSE_MAILBOX_ADDR: usize = 0x0020_7000;
pub const PS_MOUSE_MAGIC: u32 = 0x5053_4D21; // "PSM!"
pub const PS_MOUSE_VERSAO: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PsMouseInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializado: u32,
    pub detectado: u32,
    pub porta: u32,
    pub ultimo_byte: u32,
    pub erros: u32,
}

impl PsMouseInfo {
    pub const fn vazio() -> Self {
        Self { magic: 0, versao: 0, inicializado: 0, detectado: 0, porta: 0, ultimo_byte: 0, erros: 0 }
    }
}

pub unsafe fn publicar(info: &PsMouseInfo) {
    let slot = PS_MOUSE_MAILBOX_ADDR as *mut PsMouseInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}
