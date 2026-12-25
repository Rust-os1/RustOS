pub const PS_TECLADO_MAILBOX_ADDR: usize = 0x0020_6000;
pub const PS_TECLADO_MAGIC: u32 = 0x5053_4B21; // "PSK!"
pub const PS_TECLADO_VERSAO: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PsTecladoInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializado: u32,
    pub detectado: u32,
    pub porta: u32,
    pub ultimo_scancode: u32,
    pub erros: u32,
}

impl PsTecladoInfo {
    pub const fn vazio() -> Self {
        Self { magic: 0, versao: 0, inicializado: 0, detectado: 0, porta: 0, ultimo_scancode: 0, erros: 0 }
    }
}

pub unsafe fn publicar(info: &PsTecladoInfo) {
    let slot = PS_TECLADO_MAILBOX_ADDR as *mut PsTecladoInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}
