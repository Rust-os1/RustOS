use crate::tipos::Evento;

pub struct FilaEventos {
    pub itens: [Evento; 64],
    pub qtd: usize,
}

impl FilaEventos {
    pub fn nova() -> Self {
        Self { itens: [Evento::invalido(); 64], qtd: 0 }
    }

    pub fn enfileirar(&mut self, ev: Evento) -> bool {
        if self.qtd >= self.itens.len() { return false; }
        // 4. Priorização de eventos: insere mantendo ordem por prioridade (maior primeiro)
        let mut pos = self.qtd;
        while pos > 0 && (self.itens[pos - 1].prioridade as u8) < (ev.prioridade as u8) {
            self.itens[pos] = self.itens[pos - 1];
            pos -= 1;
        }
        self.itens[pos] = ev;
        self.qtd += 1;
        true
    }

    pub fn retirar_proximo(&mut self) -> Option<Evento> {
        if self.qtd == 0 { return None; }
        let ev = self.itens[0];
        let mut i = 0;
        while i + 1 < self.qtd {
            self.itens[i] = self.itens[i + 1];
            i += 1;
        }
        self.qtd -= 1;
        Some(ev)
    }

    pub fn cancelar(&mut self, id: u32) -> bool {
        let mut i = 0;
        while i < self.qtd {
            if self.itens[i].id == id {
                self.itens[i].cancelado = true;
                return true;
            }
            i += 1;
        }
        false
    }

    pub fn pendentes(&self) -> u32 {
        let mut n = 0u32;
        let mut i = 0;
        while i < self.qtd {
            if !self.itens[i].cancelado { n += 1; }
            i += 1;
        }
        n
    }
}
