//! Suporte a fontes TrueType (.ttf) - interpretação básica de tabelas.

#[derive(Clone, Copy)]
pub struct TabelaTtf {
    pub tag: [u8; 4],
    pub offset: u32,
    pub tamanho: u32,
}

#[derive(Clone, Copy)]
pub struct FonteTtf {
    pub carregada: bool,
    pub num_tabelas: u16,
    pub unidades_por_em: u16,
    pub nome_familia: [u8; 32],
}

impl FonteTtf {
    pub const fn vazia() -> Self {
        Self { carregada: false, num_tabelas: 0, unidades_por_em: 0, nome_familia: *b"TTF-Default\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" }
    }

    // Parser mínimo: valida assinatura de fonte TrueType/OpenType SFNT (0x00010000 ou "true")
    pub fn carregar(bytes: &[u8]) -> Self {
        let mut f = Self::vazia();
        if bytes.len() < 12 { return f; }
        let sfnt = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let is_ttf = sfnt == 0x0001_0000 || &bytes[0..4] == b"true";
        if !is_ttf { return f; }
        f.num_tabelas = u16::from_be_bytes([bytes[4], bytes[5]]);
        f.unidades_por_em = 1000; // padrão quando head não é lida completamente
        f.carregada = true;
        // leitura simples de "head" para unitsPerEm se existir
        let mut i = 0usize;
        let n = f.num_tabelas as usize;
        let mut off = 12usize;
        while i < n && off + 16 <= bytes.len() {
            let tag = [bytes[off], bytes[off+1], bytes[off+2], bytes[off+3]];
            let toff = u32::from_be_bytes([bytes[off+8], bytes[off+9], bytes[off+10], bytes[off+11]]) as usize;
            if &tag == b"head" && toff + 20 <= bytes.len() {
                f.unidades_por_em = u16::from_be_bytes([bytes[toff+18], bytes[toff+19]]);
            }
            off += 16;
            i += 1;
        }
        f
    }
}
