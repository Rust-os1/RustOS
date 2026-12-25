// --------------------------- 13. Comunicação com Graphics Engine ---------------------------

// Mailbox da RGE (para comunicação DM <-> Graphics Engine)
pub const RGE_MAILBOX_ADDR: usize = 0x0020_3000;
pub const RGE_MAGIC: u32 = 0x5247_4521; // "RGE!"

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RgeInfoMin {
    pub magic: u32,
    pub versao: u32,
    pub inicializada: u32,
    pub largura: u32,
    pub altura: u32,
    pub stride_pixels: u32,
    pub bytes_por_pixel: u32,
    pub formato_bgr: u32,
    pub recursos: u32,
}

fn obter_rge() -> Option<RgeInfoMin> {
    let slot = RGE_MAILBOX_ADDR as *const RgeInfoMin;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.magic == RGE_MAGIC && h.versao == 1 && h.inicializada == 1 { Some(h) } else { None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MsgGraphicsEngine {
    Nenhuma = 0,
    NotificarResolucao = 1,
    NotificarMonitorPrincipal = 2,
    NotificarOrientacao = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct CanalGraphicsEngine {
    pub conectado: bool,
    pub rge_inicializada: bool,
    pub ultima_msg: MsgGraphicsEngine,
}

impl CanalGraphicsEngine {
    pub const fn novo() -> Self { Self { conectado: false, rge_inicializada: false, ultima_msg: MsgGraphicsEngine::Nenhuma } }
    pub fn sincronizar_rge(&mut self) {
        if let Some(info) = obter_rge() {
            self.conectado = true;
            self.rge_inicializada = info.inicializada == 1;
        }
    }
    pub fn enviar(&mut self, msg: MsgGraphicsEngine) {
        self.ultima_msg = msg;
        self.conectado = true;
    }
}
