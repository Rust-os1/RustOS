#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TipoDispositivo {
    Teclado,
    Mouse,
    Desconhecido,
}

#[derive(Clone, Copy)]
pub struct DispositivoEntrada {
    pub id: u32,
    pub tipo: TipoDispositivo,
    pub presente: bool,
    pub porta: u16,
}

pub struct RegistroDispositivos {
    pub itens: [DispositivoEntrada; 8],
    pub total: usize,
}

impl RegistroDispositivos {
    pub fn novo() -> Self {
        Self {
            itens: [DispositivoEntrada { id: 0, tipo: TipoDispositivo::Desconhecido, presente: false, porta: 0 }; 8],
            total: 0,
        }
    }

    pub fn registrar(&mut self, tipo: TipoDispositivo, porta: u16, presente: bool) -> u32 {
        if self.total >= self.itens.len() { return 0; }
        let id = (self.total as u32) + 1;
        self.itens[self.total] = DispositivoEntrada { id, tipo, presente, porta };
        self.total += 1;
        id
    }

    pub fn detectar_ps2(&mut self, teclado_ok: bool, mouse_ok: bool) {
        // 1. Detecção de dispositivos de entrada (PS/2 teclado/mouse)
        self.registrar(TipoDispositivo::Teclado, 0x60, teclado_ok);
        self.registrar(TipoDispositivo::Mouse, 0x60, mouse_ok);
    }

    pub fn presentes(&self) -> u32 {
        let mut n = 0u32;
        let mut i = 0;
        while i < self.total {
            if self.itens[i].presente { n += 1; }
            i += 1;
        }
        n
    }

    pub fn contar_tipo(&self, tipo: TipoDispositivo) -> u32 {
        let mut n = 0u32;
        let mut i = 0;
        while i < self.total {
            if self.itens[i].tipo == tipo && self.itens[i].presente { n += 1; }
            i += 1;
        }
        n
    }
}
