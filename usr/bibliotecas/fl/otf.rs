//! Suporte a fontes OpenType (.otf) - interpretação básica.

#[derive(Clone, Copy)]
pub struct FonteOtf {
    pub carregada: bool,
    pub num_tabelas: u16,
    pub cff: bool,
    pub nome_familia: [u8; 32],
}

impl FonteOtf {
    pub const fn vazia() -> Self {
        Self { carregada: false, num_tabelas: 0, cff: false, nome_familia: *b"OTF-Default\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" }
    }

    pub fn carregar(bytes: &[u8]) -> Self {
        let mut f = Self::vazia();
        if bytes.len() < 12 { return f; }
        let is_otf = &bytes[0..4] == b"OTTO";
        let is_ttf_sfnt = u32::from_be_bytes([bytes[0],bytes[1],bytes[2],bytes[3]]) == 0x0001_0000;
        if !is_otf && !is_ttf_sfnt { return f; }
        f.num_tabelas = u16::from_be_bytes([bytes[4], bytes[5]]);
        f.carregada = true;
        let mut i = 0usize;
        let n = f.num_tabelas as usize;
        let mut off = 12usize;
        while i < n && off + 16 <= bytes.len() {
            let tag = [bytes[off], bytes[off+1], bytes[off+2], bytes[off+3]];
            if &tag == b"CFF " || &tag == b"CFF2" { f.cff = true; }
            off += 16;
            i += 1;
        }
        f
    }
}
