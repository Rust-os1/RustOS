use crate::tipos::CategoriaEvento;

#[derive(Clone, Copy)]
pub struct Assinatura {
    pub ativa: bool,
    pub processo: u32,
    pub categoria: CategoriaEvento,
}

pub struct RegistroAssinaturas {
    pub itens: [Assinatura; 16],
    pub total: usize,
}

impl RegistroAssinaturas {
    pub fn novo() -> Self {
        Self {
            itens: [Assinatura { ativa: false, processo: 0, categoria: CategoriaEvento::Sistema }; 16],
            total: 0,
        }
    }

    pub fn assinar(&mut self, processo: u32, categoria: CategoriaEvento) -> bool {
        if self.total >= self.itens.len() { return false; }
        self.itens[self.total] = Assinatura { ativa: true, processo, categoria };
        self.total += 1;
        true
    }

    pub fn interessados(&self, categoria: CategoriaEvento) -> u32 {
        let mut n = 0u32;
        let mut i = 0;
        while i < self.total {
            if self.itens[i].ativa && self.itens[i].categoria == categoria { n += 1; }
            i += 1;
        }
        n
    }

    pub fn ativas(&self) -> u32 {
        let mut n = 0u32;
        let mut i = 0;
        while i < self.total {
            if self.itens[i].ativa { n += 1; }
            i += 1;
        }
        n
    }
}
