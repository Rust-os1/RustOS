#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TipoComponente {
    Botao,
    Menu,
    BarraFerramentas,
    Painel,
    CampoTexto,
    CaixaSelecao,
    BotaoOpcao,
    Lista,
    Tabela,
    Aba,
    CaixaDialogo,
    BarraRolagem,
    IndicadorProgresso,
    Interativo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EstadoComponente {
    Normal,
    Focado,
    Pressionado,
    Desabilitado,
    Oculto,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Alinhamento {
    Inicio,
    Centro,
    Fim,
    Esticar,
}

#[derive(Clone, Copy)]
pub struct Margens {
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub left: i32,
}

impl Margens {
    pub const fn zero() -> Self { Self { top: 0, right: 0, bottom: 0, left: 0 } }
    pub const fn pad(v: i32) -> Self { Self { top: v, right: v, bottom: v, left: v } }
}

#[derive(Clone, Copy)]
pub struct LayoutInfo {
    pub x: i32,
    pub y: i32,
    pub largura: u32,
    pub altura: u32,
    pub margem: Margens,
    pub espacamento: i32,
    pub alinhamento: Alinhamento,
}

impl LayoutInfo {
    pub const fn padrao() -> Self {
        Self { x: 0, y: 0, largura: 100, altura: 30, margem: Margens::pad(4), espacamento: 4, alinhamento: Alinhamento::Inicio }
    }
}

#[derive(Clone, Copy)]
pub struct Componente {
    pub id: u32,
    pub tipo: TipoComponente,
    pub pai: u32, // 0 = raiz
    pub estado: EstadoComponente,
    pub visivel: bool,
    pub habilitado: bool,
    pub layout: LayoutInfo,
    pub valor: i32,      // progresso/scroll/seleção etc.
    pub animacao_ativa: bool,
}

impl Componente {
    pub const fn vazio() -> Self {
        Self {
            id: 0,
            tipo: TipoComponente::Painel,
            pai: 0,
            estado: EstadoComponente::Normal,
            visivel: true,
            habilitado: true,
            layout: LayoutInfo::padrao(),
            valor: 0,
            animacao_ativa: false,
        }
    }
}
