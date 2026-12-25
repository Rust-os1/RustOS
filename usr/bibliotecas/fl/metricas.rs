//! Métricas tipográficas e controle de layout de texto.

#[derive(Clone, Copy)]
pub struct MetricasFonte {
    pub tamanho_px: u32,
    pub altura_linha: u32,
    pub ascendente: u32,
    pub descendente: u32,
    pub espacamento_letras: i32, // tracking
    pub escala: u32,             // 1 = 100%
}

impl MetricasFonte {
    pub fn padrao() -> Self {
        Self { tamanho_px: 8, altura_linha: 10, ascendente: 7, descendente: 1, espacamento_letras: 0, escala: 1 }
    }

    pub fn largura_char(&self) -> u32 {
        (8 * self.escala) as u32
    }

    pub fn altura_char(&self) -> u32 {
        (8 * self.escala) as u32
    }

    pub fn avancamento(&self) -> i32 {
        (self.largura_char() as i32) + self.espacamento_letras
    }
}
