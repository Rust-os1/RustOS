#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EstadoTecla {
    Pressionada,
    Liberada,
    Nenhuma,
}

pub struct GerenciadorTeclado {
    pub habilitado: bool,
    pub ultima_tecla: u8,
    pub estado: EstadoTecla,
    pub pressionadas: u32,
    pub liberadas: u32,
}

impl GerenciadorTeclado {
    pub fn novo() -> Self {
        Self { habilitado: false, ultima_tecla: 0, estado: EstadoTecla::Nenhuma, pressionadas: 0, liberadas: 0 }
    }

    pub fn ativar(&mut self, presente: bool) {
        self.habilitado = presente;
    }

    // 5. Leitura de teclas (sonda porta PS/2 de dados quando há dado disponível)
    pub fn ler_tecla(&mut self) -> Option<u8> {
        if !self.habilitado { return None; }
        unsafe {
            let status: u8 = inb(0x64);
            if (status & 0x01) == 0 { return None; } // sem dado
            if (status & 0x20) != 0 { return None; } // dado do mouse (aux)
            let sc = inb(0x60);
            Some(sc)
        }
    }

    // 6/7. Identificação de teclas pressionadas/liberadas (scancode set 1)
    pub fn processar_scancode(&mut self, sc: u8) {
        self.ultima_tecla = sc & 0x7F;
        if (sc & 0x80) != 0 {
            self.estado = EstadoTecla::Liberada;
            self.liberadas = self.liberadas.saturating_add(1);
        } else {
            self.estado = EstadoTecla::Pressionada;
            self.pressionadas = self.pressionadas.saturating_add(1);
        }
    }
}

#[inline]
unsafe fn inb(port: u16) -> u8 {
    let mut val: u8;
    unsafe {
        core::arch::asm!("in al, dx", out("al") val, in("dx") port, options(nomem, nostack, preserves_flags));
    }
    val
}
