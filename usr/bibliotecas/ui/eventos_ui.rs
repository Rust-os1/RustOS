#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TipoEventoUi {
    Clique,
    MudancaValor,
    Foco,
    LayoutAtualizado,
    Animacao,
}

#[derive(Clone, Copy)]
pub struct EventoUi {
    pub tipo: TipoEventoUi,
    pub componente_id: u32,
    pub dado: i32,
}

pub struct FilaEventosUi {
    pub itens: [EventoUi; 64],
    pub qtd: usize,
}

impl FilaEventosUi {
    pub fn nova() -> Self {
        Self { itens: [EventoUi { tipo: TipoEventoUi::Clique, componente_id: 0, dado: 0 }; 64], qtd: 0 }
    }

    pub fn push(&mut self, ev: EventoUi) {
        if self.qtd >= self.itens.len() { return; }
        self.itens[self.qtd] = ev;
        self.qtd += 1;
    }

    pub fn limpar(&mut self) { self.qtd = 0; }
}
