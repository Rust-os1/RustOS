pub const IM_MAILBOX_ADDR: usize = 0x0020_8000;
pub const IM_MAGIC: u32 = 0x494D_3031; // "IM01"
pub const IM_VERSAO: u32 = 1;

// Mailboxes dos drivers PS/2 (publicadas pelos drivers separados)
pub const PS_TECLADO_MAILBOX_ADDR: usize = 0x0020_6000;
pub const PS_TECLADO_MAGIC: u32 = 0x5053_4B21; // "PSK!"
pub const PS_MOUSE_MAILBOX_ADDR: usize = 0x0020_7000;
pub const PS_MOUSE_MAGIC: u32 = 0x5053_4D21; // "PSM!"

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializado: u32,
    pub dispositivos_detectados: u32,
    pub teclados_gerenciados: u32,
    pub mouses_gerenciados: u32,
    pub ultima_tecla: u32,
    pub tecla_pressionada: u32,
    pub tecla_liberada: u32,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub mouse_botoes: u32,
    pub mouse_rolagem: i32,
    pub eventos_pendentes: u32,
    pub eventos_distribuidos: u32,
}

impl ImInfo {
    pub const fn vazio() -> Self {
        Self {
            magic: 0,
            versao: 0,
            inicializado: 0,
            dispositivos_detectados: 0,
            teclados_gerenciados: 0,
            mouses_gerenciados: 0,
            ultima_tecla: 0,
            tecla_pressionada: 0,
            tecla_liberada: 0,
            mouse_x: 0,
            mouse_y: 0,
            mouse_botoes: 0,
            mouse_rolagem: 0,
            eventos_pendentes: 0,
            eventos_distribuidos: 0,
        }
    }
}

pub unsafe fn publicar(info: &ImInfo) {
    let slot = IM_MAILBOX_ADDR as *mut ImInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}

pub unsafe fn ler_teclado_ps2() -> Option<PsTecladoInfo> {
    let slot = PS_TECLADO_MAILBOX_ADDR as *const PsTecladoInfo;
    let info = unsafe { core::ptr::read_volatile(slot) };
    if info.magic == PS_TECLADO_MAGIC { Some(info) } else { None }
}

pub unsafe fn ler_mouse_ps2() -> Option<PsMouseInfo> {
    let slot = PS_MOUSE_MAILBOX_ADDR as *const PsMouseInfo;
    let info = unsafe { core::ptr::read_volatile(slot) };
    if info.magic == PS_MOUSE_MAGIC { Some(info) } else { None }
}
