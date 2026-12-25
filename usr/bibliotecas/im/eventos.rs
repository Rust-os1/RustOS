#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TipoEventoEntrada {
    TeclaPressionada,
    TeclaLiberada,
    MovimentoMouse,
    BotaoMouse,
    RolagemMouse,
    DispositivoConectado,
}

#[derive(Clone, Copy)]
pub struct EventoEntrada {
    pub tipo: TipoEventoEntrada,
    pub dado_a: u32,
    pub dado_b: i32,
}

pub struct FilaEventos {
    pub itens: [EventoEntrada; 64],
    pub inicio: usize,
    pub fim: usize,
    pub qtd: usize,
    pub distribuidos: u32,
}

impl FilaEventos {
    pub fn nova() -> Self {
        Self {
            itens: [EventoEntrada { tipo: TipoEventoEntrada::DispositivoConectado, dado_a: 0, dado_b: 0 }; 64],
            inicio: 0,
            fim: 0,
            qtd: 0,
            distribuidos: 0,
        }
    }

    pub fn enfileirar(&mut self, ev: EventoEntrada) {
        if self.qtd >= self.itens.len() { return; }
        self.itens[self.fim] = ev;
        self.fim = (self.fim + 1) % self.itens.len();
        self.qtd += 1;
    }

    pub fn desenfileirar(&mut self) -> Option<EventoEntrada> {
        if self.qtd == 0 { return None; }
        let ev = self.itens[self.inicio];
        self.inicio = (self.inicio + 1) % self.itens.len();
        self.qtd -= 1;
        Some(ev)
    }

    // 12. Distribuição de eventos aos componentes do sistema (drena fila internamente)
    pub fn distribuir_todos(&mut self) -> u32 {
        let mut n = 0u32;
        while self.desenfileirar().is_some() {
            n += 1;
            self.distribuidos = self.distribuidos.saturating_add(1);
        }
        n
    }
}
