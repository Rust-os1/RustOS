// --------------------------- Mailbox público do WM (Window Manager) ---------------------------
pub const WM_MAILBOX_ADDR: usize = 0x0020_5000;
pub const WM_MAGIC: u32 = 0x574D_4721; // "WMG!"
pub const WM_VERSAO: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WmInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializado: u32,
    pub janelas_total: u32,
    pub janelas_visiveis: u32,
    pub janela_focada: u32,      // id (0 = nenhuma)
    pub area_trabalho_ativa: u32,
    pub areas_trabalho: u32,
    pub composicao_ativa: u32,
    pub rge_conectado: u32,
    pub dm_conectado: u32,
    pub eventos_pendentes: u32,
}

impl WmInfo {
    pub const fn vazio() -> Self {
        Self {
            magic: 0,
            versao: 0,
            inicializado: 0,
            janelas_total: 0,
            janelas_visiveis: 0,
            janela_focada: 0,
            area_trabalho_ativa: 0,
            areas_trabalho: 0,
            composicao_ativa: 0,
            rge_conectado: 0,
            dm_conectado: 0,
            eventos_pendentes: 0,
        }
    }
}

pub unsafe fn publicar(info: &WmInfo) {
    let slot = WM_MAILBOX_ADDR as *mut WmInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}

pub unsafe fn obter() -> Option<WmInfo> {
    let slot = WM_MAILBOX_ADDR as *const WmInfo;
    let h = unsafe { core::ptr::read_volatile(slot) };
    if h.magic == WM_MAGIC && h.versao == WM_VERSAO && h.inicializado == 1 { Some(h) } else { None }
}
