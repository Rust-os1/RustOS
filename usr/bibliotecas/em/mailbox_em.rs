pub const EM_MAILBOX_ADDR: usize = 0x0020_9000;
pub const EM_MAGIC: u32 = 0x454D_3031; // "EM01"
pub const EM_VERSAO: u32 = 1;

// Mailboxes de outras bibliotecas (para coletar eventos por debaixo dos panos)
pub const IM_MAILBOX_ADDR: usize = 0x0020_8000;
pub const IM_MAGIC: u32 = 0x494D_3031;
pub const WM_MAILBOX_ADDR: usize = 0x0020_5000;
pub const WM_MAGIC: u32 = 0x574D_3031;
pub const DM_MAILBOX_ADDR: usize = 0x0020_4000;
pub const DM_MAGIC: u32 = 0x444D_3031;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializado: u32,
    pub recebidos: u32,
    pub distribuidos: u32,
    pub enfileirados: u32,
    pub pendentes: u32,
    pub cancelados: u32,
    pub invalidos: u32,
    pub assinaturas: u32,
    pub eventos_teclado: u32,
    pub eventos_mouse: u32,
    pub eventos_graficos: u32,
    pub eventos_janela: u32,
    pub eventos_sistema: u32,
    pub assincronos: u32,
}

impl EmInfo {
    pub const fn vazio() -> Self {
        Self {
            magic: 0, versao: 0, inicializado: 0, recebidos: 0, distribuidos: 0,
            enfileirados: 0, pendentes: 0, cancelados: 0, invalidos: 0, assinaturas: 0,
            eventos_teclado: 0, eventos_mouse: 0, eventos_graficos: 0, eventos_janela: 0,
            eventos_sistema: 0, assincronos: 0,
        }
    }
}

pub unsafe fn publicar(info: &EmInfo) {
    let slot = EM_MAILBOX_ADDR as *mut EmInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ImSnap { magic: u32, versao: u32, inicializado: u32, dispositivos: u32, teclados: u32, mouses: u32, ultima_tecla: u32, tecla_pressionada: u32, tecla_liberada: u32, mouse_x: i32, mouse_y: i32, mouse_botoes: u32, mouse_rolagem: i32, eventos_pendentes: u32, eventos_distribuidos: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct WmSnap { magic: u32, versao: u32, inicializado: u32, janelas_total: u32, janelas_visiveis: u32, janela_focada: u32, area_trabalho_ativa: u32, areas_trabalho: u32, composicao_ativa: u32, rge_conectado: u32, dm_conectado: u32, eventos_pendentes: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct DmSnap { magic: u32, versao: u32, inicializado: u32, monitores_conectados: u32, monitor_principal: u32, largura_ativa: u32, altura_ativa: u32, taxa_hz_ativa: u32, saida_ativa: u32, orientacao: u32, modos_disponiveis: u32, eventos_pendentes: u32, driver_conectado: u32, ge_conectado: u32 }

pub struct FontesEventos {
    pub im_presente: bool,
    pub wm_presente: bool,
    pub dm_presente: bool,
    pub tecla: u32,
    pub tecla_pressionada: bool,
    pub tecla_liberada: bool,
    pub mouse_botoes: u32,
    pub mouse_rolagem: i32,
    pub janelas_total: u32,
    pub wm_pendentes: u32,
    pub dm_pendentes: u32,
}

pub unsafe fn ler_fontes() -> FontesEventos {
    let mut f = FontesEventos {
        im_presente: false, wm_presente: false, dm_presente: false,
        tecla: 0, tecla_pressionada: false, tecla_liberada: false,
        mouse_botoes: 0, mouse_rolagem: 0, janelas_total: 0, wm_pendentes: 0, dm_pendentes: 0,
    };
    let im = unsafe { core::ptr::read_volatile(IM_MAILBOX_ADDR as *const ImSnap) };
    if im.magic == IM_MAGIC {
        f.im_presente = true;
        f.tecla = im.ultima_tecla;
        f.tecla_pressionada = im.tecla_pressionada != 0;
        f.tecla_liberada = im.tecla_liberada != 0;
        f.mouse_botoes = im.mouse_botoes;
        f.mouse_rolagem = im.mouse_rolagem;
    }
    let wm = unsafe { core::ptr::read_volatile(WM_MAILBOX_ADDR as *const WmSnap) };
    if wm.magic == WM_MAGIC {
        f.wm_presente = true;
        f.janelas_total = wm.janelas_total;
        f.wm_pendentes = wm.eventos_pendentes;
    }
    let dm = unsafe { core::ptr::read_volatile(DM_MAILBOX_ADDR as *const DmSnap) };
    if dm.magic == DM_MAGIC {
        f.dm_presente = true;
        f.dm_pendentes = dm.eventos_pendentes;
    }
    f
}
