pub const MEM_POOL_BYTES: usize = 64 * 1024;

pub struct GerenciadorMemoria {
    base: usize,
    tamanho: usize,
    usado: usize,
}

impl GerenciadorMemoria {
    pub const fn novo() -> Self { Self { base: 0, tamanho: 0, usado: 0 } }

    pub fn iniciar(&mut self, base: usize, tamanho: usize) {
        self.base = base;
        self.tamanho = tamanho;
        self.usado = 0;
    }

    pub fn alocar(&mut self, bytes: usize, align: usize) -> Option<usize> {
        let align = if align == 0 { 1 } else { align };
        let atual = self.base + self.usado;
        let alinhado = (atual + align - 1) & !(align - 1);
        let novo_usado = alinhado + bytes - self.base;
        if novo_usado > self.tamanho { return None; }
        self.usado = novo_usado;
        Some(alinhado)
    }
}
