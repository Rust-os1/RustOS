// --------------------------- 13. Comunicação com o RGE ---------------------------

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

pub fn obter_rge() -> Option<RgeInfoMin> {
    let slot = RGE_MAILBOX_ADDR as *const RgeInfoMin;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.magic == RGE_MAGIC && h.versao == 1 && h.inicializada == 1 { Some(h) } else { None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MsgRge {
    Nenhuma = 0,
    SincronizarSuperficie = 1,
    SolicitarComposicao = 2,
    NotificarAreaTrabalho = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct CanalRge {
    pub conectado: bool,
    pub largura: u32,
    pub altura: u32,
    pub ultima_msg: MsgRge,
}

impl CanalRge {
    pub const fn novo() -> Self {
        Self { conectado: false, largura: 0, altura: 0, ultima_msg: MsgRge::Nenhuma }
    }

    pub fn sincronizar(&mut self) {
        if let Some(info) = obter_rge() {
            self.conectado = true;
            self.largura = info.largura;
            self.altura = info.altura;
        }
    }

    pub fn enviar(&mut self, msg: MsgRge) {
        // Comunicação lógica por estado/mailbox (por debaixo dos panos).
        self.ultima_msg = msg;
        self.conectado = true;
    }
}
