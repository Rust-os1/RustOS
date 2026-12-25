#[derive(Clone, Copy)]
pub struct EstadoMouse {
    pub x: i32,
    pub y: i32,
    pub botoes: u8,   // bit0=esq bit1=dir bit2=meio
    pub rolagem: i32, // acumulado
}

pub struct GerenciadorMouse {
    pub habilitado: bool,
    pub estado: EstadoMouse,
    pub movimentos: u32,
    pub cliques: u32,
}

impl GerenciadorMouse {
    pub fn novo() -> Self {
        Self {
            habilitado: false,
            estado: EstadoMouse { x: 0, y: 0, botoes: 0, rolagem: 0 },
            movimentos: 0,
            cliques: 0,
        }
    }

    pub fn ativar(&mut self, presente: bool) {
        self.habilitado = presente;
    }

    // Leitura de pacote PS/2 do mouse (3 bytes) quando disponível no controlador.
    pub fn sondar(&mut self) {
        if !self.habilitado { return; }
        // Tenta ler um pacote de 3 bytes se o controlador indicar dado de mouse.
        let b0 = match ler_dado_mouse() { Some(v) => v, None => return };
        let b1 = match ler_dado_mouse() { Some(v) => v, None => return };
        let b2 = match ler_dado_mouse() { Some(v) => v, None => return };
        self.aplicar_pacote(b0, b1, b2, 0);
    }

    // 8/9/10. movimentos, botões e rolagem
    pub fn aplicar_pacote(&mut self, b0: u8, b1: u8, b2: u8, scroll: i8) {
        // bit 3 deve estar setado em pacote válido; se não, ignora
        if (b0 & 0x08) == 0 && b0 == 0 { return; }
        let novos_botoes = b0 & 0x07;
        if novos_botoes != self.estado.botoes { self.cliques = self.cliques.saturating_add(1); }
        self.estado.botoes = novos_botoes;

        let dx = decode_delta(b1, (b0 & 0x10) != 0);
        let dy = decode_delta(b2, (b0 & 0x20) != 0);
        if dx != 0 || dy != 0 {
            self.estado.x += dx as i32;
            self.estado.y -= dy as i32; // PS/2: Y positivo é para cima
            self.movimentos = self.movimentos.saturating_add(1);
        }
        if scroll != 0 {
            self.estado.rolagem += scroll as i32;
        }
    }

    pub fn aplicar_rolagem(&mut self, delta: i32) {
        if delta != 0 { self.estado.rolagem += delta; }
    }
}

fn decode_delta(val: u8, negativo: bool) -> i16 {
    let mut v = val as i16;
    if negativo { v |= !0xFFi16; } // sinaliza extensão
    // Se negativo bit set mas valor pequeno, tratar como signed 9-bit simples:
    if negativo && v > 0 { v = (val as i16) - 256; }
    v
}

fn ler_dado_mouse() -> Option<u8> {
    unsafe {
        let status: u8 = inb(0x64);
        if (status & 0x01) == 0 { return None; } // sem dado
        if (status & 0x20) == 0 { return None; } // não é do mouse
        Some(inb(0x60))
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
