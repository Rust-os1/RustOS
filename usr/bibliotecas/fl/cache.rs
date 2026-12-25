//! Cache de glifos (bitmap escalado/renderizado).

#[derive(Clone, Copy)]
pub struct EntradaCacheGlifo {
    pub chave: u32, // (codepoint << 8) | tamanho/escala
    pub largura: u8,
    pub altura: u8,
    pub usado: bool,
}

#[derive(Clone, Copy)]
pub struct CacheGlifos {
    pub entradas: [EntradaCacheGlifo; 128],
    pub qtd: u32,
}

impl CacheGlifos {
    pub fn novo() -> Self {
        Self { entradas: [EntradaCacheGlifo { chave: 0, largura: 0, altura: 0, usado: false }; 128], qtd: 0 }
    }

    pub fn chave(ch: char, escala: u32) -> u32 {
        ((ch as u32) << 8) | (escala & 0xFF)
    }

    pub fn obter(&self, chave: u32) -> Option<EntradaCacheGlifo> {
        let mut i = 0;
        while i < self.entradas.len() {
            let e = self.entradas[i];
            if e.usado && e.chave == chave { return Some(e); }
            i += 1;
        }
        None
    }

    pub fn inserir(&mut self, chave: u32, largura: u8, altura: u8) {
        if self.obter(chave).is_some() { return; }
        let mut i = 0;
        while i < self.entradas.len() {
            if !self.entradas[i].usado {
                self.entradas[i] = EntradaCacheGlifo { chave, largura, altura, usado: true };
                self.qtd += 1;
                return;
            }
            i += 1;
        }
        // cache cheio: substitui primeiro slot (política simples)
        self.entradas[0] = EntradaCacheGlifo { chave, largura, altura, usado: true };
    }
}
