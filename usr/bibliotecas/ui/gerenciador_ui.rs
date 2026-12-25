use crate::componentes::{Alinhamento, Componente, EstadoComponente, LayoutInfo, Margens, TipoComponente};
use crate::eventos_ui::{EventoUi, FilaEventosUi, TipoEventoUi};

pub struct UiFramework {
    pub inicializado: bool,
    pub componentes: [Componente; 128],
    pub total: usize,
    pub proximo_id: u32,
    pub eventos: FilaEventosUi,
    pub layouts: u32,
}

impl UiFramework {
    pub fn novo() -> Self {
        Self {
            inicializado: false,
            componentes: [Componente::vazio(); 128],
            total: 0,
            proximo_id: 1,
            eventos: FilaEventosUi::nova(),
            layouts: 0,
        }
    }

    fn alocar_id(&mut self) -> u32 {
        let id = self.proximo_id;
        self.proximo_id = self.proximo_id.wrapping_add(1);
        if self.proximo_id == 0 { self.proximo_id = 1; }
        id
    }

    fn criar(&mut self, tipo: TipoComponente, pai: u32, layout: LayoutInfo) -> u32 {
        if self.total >= self.componentes.len() { return 0; }
        let id = self.alocar_id();
        let mut c = Componente::vazio();
        c.id = id;
        c.tipo = tipo;
        c.pai = pai;
        c.layout = layout;
        self.componentes[self.total] = c;
        self.total += 1;
        id
    }

    // 1-14. Criação de componentes
    pub fn criar_botao(&mut self, pai: u32, x: i32, y: i32, w: u32, h: u32) -> u32 {
        let mut l = LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=w; l.altura=h; self.criar(TipoComponente::Botao, pai, l)
    }
    pub fn criar_menu(&mut self, pai: u32) -> u32 { self.criar(TipoComponente::Menu, pai, LayoutInfo::padrao()) }
    pub fn criar_barra_ferramentas(&mut self, pai: u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.altura=40; l.largura=640; l.espacamento=6; self.criar(TipoComponente::BarraFerramentas,pai,l)
    }
    pub fn criar_painel(&mut self, pai: u32, x:i32,y:i32,w:u32,h:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=w; l.altura=h; l.margem=Margens::pad(8); self.criar(TipoComponente::Painel,pai,l)
    }
    pub fn criar_campo_texto(&mut self, pai: u32, x:i32,y:i32,w:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=w; l.altura=28; self.criar(TipoComponente::CampoTexto,pai,l)
    }
    pub fn criar_caixa_selecao(&mut self, pai: u32, x:i32,y:i32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=20; l.altura=20; self.criar(TipoComponente::CaixaSelecao,pai,l)
    }
    pub fn criar_botao_opcao(&mut self, pai: u32, x:i32,y:i32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=20; l.altura=20; self.criar(TipoComponente::BotaoOpcao,pai,l)
    }
    pub fn criar_lista(&mut self, pai: u32, x:i32,y:i32,w:u32,h:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=w; l.altura=h; self.criar(TipoComponente::Lista,pai,l)
    }
    pub fn criar_tabela(&mut self, pai: u32, x:i32,y:i32,w:u32,h:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=w; l.altura=h; self.criar(TipoComponente::Tabela,pai,l)
    }
    pub fn criar_aba(&mut self, pai: u32, x:i32,y:i32,w:u32,h:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=w; l.altura=h; self.criar(TipoComponente::Aba,pai,l)
    }
    pub fn criar_caixa_dialogo(&mut self, pai: u32, w:u32,h:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=100; l.y=80; l.largura=w; l.altura=h; l.margem=Margens::pad(12); self.criar(TipoComponente::CaixaDialogo,pai,l)
    }
    pub fn criar_barra_rolagem(&mut self, pai: u32, x:i32,y:i32,h:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=16; l.altura=h; self.criar(TipoComponente::BarraRolagem,pai,l)
    }
    pub fn criar_indicador_progresso(&mut self, pai: u32, x:i32,y:i32,w:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=w; l.altura=20; self.criar(TipoComponente::IndicadorProgresso,pai,l)
    }
    pub fn criar_componente_interativo(&mut self, pai: u32, x:i32,y:i32,w:u32,h:u32) -> u32 {
        let mut l=LayoutInfo::padrao(); l.x=x; l.y=y; l.largura=w; l.altura=h; self.criar(TipoComponente::Interativo,pai,l)
    }

    fn indice_por_id(&self, id: u32) -> Option<usize> {
        let mut i=0; while i<self.total { if self.componentes[i].id==id { return Some(i); } i+=1; } None
    }

    // 15/16/17/18. layout, margens/espaçamentos, alinhamento, tamanhos
    pub fn definir_layout(&mut self, id:u32, x:i32,y:i32,w:u32,h:u32,margem:Margens,espacamento:i32,alinhamento:Alinhamento) {
        if let Some(i)=self.indice_por_id(id) {
            let l=&mut self.componentes[i].layout;
            l.x=x; l.y=y; l.largura=w; l.altura=h; l.margem=margem; l.espacamento=espacamento; l.alinhamento=alinhamento;
            self.layouts = self.layouts.saturating_add(1);
            self.eventos.push(EventoUi{tipo:TipoEventoUi::LayoutAtualizado, componente_id:id, dado:0});
        }
    }

    // 21. Gerenciamento de estados dos componentes
    pub fn definir_estado(&mut self, id:u32, estado:EstadoComponente) {
        if let Some(i)=self.indice_por_id(id) {
            self.componentes[i].estado = estado;
            self.componentes[i].visivel = estado != EstadoComponente::Oculto;
            self.componentes[i].habilitado = estado != EstadoComponente::Desabilitado;
            if estado == EstadoComponente::Focado {
                self.eventos.push(EventoUi{tipo:TipoEventoUi::Foco, componente_id:id, dado:0});
            }
        }
    }

    // 22. Gerenciamento de animações de interface (estado interno)
    pub fn definir_animacao(&mut self, id:u32, ativa:bool) {
        if let Some(i)=self.indice_por_id(id) {
            self.componentes[i].animacao_ativa = ativa;
            if ativa { self.eventos.push(EventoUi{tipo:TipoEventoUi::Animacao, componente_id:id, dado:1}); }
        }
    }

    // 23. Gerenciamento de eventos dos componentes
    pub fn emitir_evento(&mut self, id:u32, tipo:TipoEventoUi, dado:i32) {
        if self.indice_por_id(id).is_some() {
            self.eventos.push(EventoUi{tipo, componente_id:id, dado});
        }
    }

    // 25. Gerenciamento de hierarquia de componentes
    pub fn definir_pai(&mut self, id:u32, pai:u32) {
        if let Some(i)=self.indice_por_id(id) {
            self.componentes[i].pai = pai;
        }
    }

    pub fn contar(&self, tipo:TipoComponente) -> u32 {
        let mut n=0u32; let mut i=0; while i<self.total { if self.componentes[i].tipo==tipo { n+=1; } i+=1; } n
    }

    pub fn animacoes_ativas(&self) -> u32 {
        let mut n=0u32; let mut i=0; while i<self.total { if self.componentes[i].animacao_ativa { n+=1; } i+=1; } n
    }
}
