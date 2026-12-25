// --------------------------- Mailbox público do DM ---------------------------
pub const DM_MAILBOX_ADDR: usize = 0x0020_4000;
pub const DM_MAGIC: u32 = 0x444D_4721; // "DMG!"
pub const DM_VERSAO: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DmInfo {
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

impl DmInfo {
    pub const fn vazio() -> Self {
        Self {
            magic: 0,
            versao: 0,
            inicializado: 0,
            monitores_conectados: 0,
            monitor_principal: 0,
            largura_ativa: 0,
            altura_ativa: 0,
            taxa_hz_ativa: 0,
            saida_ativa: 0,
            orientacao: 0,
            modos_disponiveis: 0,
            eventos_pendentes: 0,
            driver_conectado: 0,
            ge_conectado: 0,
        }
    }
}

pub unsafe fn publicar(info: &DmInfo) {
    let slot = DM_MAILBOX_ADDR as *mut DmInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}

pub unsafe fn obter() -> Option<DmInfo> {
    let slot = DM_MAILBOX_ADDR as *const DmInfo;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.magic == DM_MAGIC && h.versao == DM_VERSAO && h.inicializado == 1 { Some(h) } else { None }
}
