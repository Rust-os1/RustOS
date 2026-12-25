pub const UI_MAILBOX_ADDR: usize = 0x0020_A000;
pub const UI_MAGIC: u32 = 0x5549_3031; // "UI01"
pub const UI_VERSAO: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UiInfo {
    pub magic: u32,
    pub versao: u32,
    pub inicializado: u32,
    pub componentes_total: u32,
    pub botoes: u32,
    pub menus: u32,
    pub barras_ferramentas: u32,
    pub paineis: u32,
    pub campos_texto: u32,
    pub caixas_selecao: u32,
    pub botoes_opcao: u32,
    pub listas: u32,
    pub tabelas: u32,
    pub abas: u32,
    pub caixas_dialogo: u32,
    pub barras_rolagem: u32,
    pub indicadores_progresso: u32,
    pub componentes_interativos: u32,
    pub layouts: u32,
    pub eventos_pendentes: u32,
    pub animacoes_ativas: u32,
}

impl UiInfo {
    pub const fn vazio() -> Self {
        Self {
            magic: 0, versao: 0, inicializado: 0, componentes_total: 0, botoes: 0, menus: 0,
            barras_ferramentas: 0, paineis: 0, campos_texto: 0, caixas_selecao: 0, botoes_opcao: 0,
            listas: 0, tabelas: 0, abas: 0, caixas_dialogo: 0, barras_rolagem: 0,
            indicadores_progresso: 0, componentes_interativos: 0, layouts: 0, eventos_pendentes: 0, animacoes_ativas: 0,
        }
    }
}

pub unsafe fn publicar(info: &UiInfo) {
    let slot = UI_MAILBOX_ADDR as *mut UiInfo;
    unsafe { core::ptr::write_volatile(slot, *info) };
}
