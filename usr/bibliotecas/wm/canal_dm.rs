// --------------------------- 14. Comunicação com o DM ---------------------------

pub const DM_MAILBOX_ADDR: usize = 0x0020_4000;
pub const DM_MAGIC: u32 = 0x444D_4721; // "DMG!"

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DmInfoMin {
    pub magic: u32,
    pub versao: u32,
    pub inicializado: u32,
    pub monitores_conectados: u32,
    pub monitor_principal: u32,
    pub largura_ativa: u32,
    pub altura_ativa: u32,
    pub taxa_hz_ativa: u32,
    pub saida_ativa: u32,
    pub orientacao: u32,
    pub modos_disponiveis: u32,
    pub eventos_pendentes: u32,
    pub driver_conectado: u32,
    pub ge_conectado: u32,
}

pub fn obter_dm() -> Option<DmInfoMin> {
    let slot = DM_MAILBOX_ADDR as *const DmInfoMin;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.magic == DM_MAGIC && h.versao == 1 && h.inicializado == 1 { Some(h) } else { None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MsgDm {
    Nenhuma = 0,
    SincronizarResolucao = 1,
    NotificarFoco = 2,
    NotificarAreaTrabalho = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct CanalDm {
    pub conectado: bool,
    pub largura_ativa: u32,
    pub altura_ativa: u32,
    pub ultima_msg: MsgDm,
}

impl CanalDm {
    pub const fn novo() -> Self {
        Self { conectado: false, largura_ativa: 0, altura_ativa: 0, ultima_msg: MsgDm::Nenhuma }
    }

    pub fn sincronizar(&mut self) {
        if let Some(info) = obter_dm() {
            self.conectado = true;
            self.largura_ativa = info.largura_ativa;
            self.altura_ativa = info.altura_ativa;
        }
    }

    pub fn enviar(&mut self, msg: MsgDm) {
        self.ultima_msg = msg;
        self.conectado = true;
    }
}
