// --------------------------- 10. Gerenciamento de áreas de trabalho ---------------------------

#[derive(Clone, Copy, Debug)]
pub struct AreaTrabalho {
    pub id: u32,
    pub ativa: bool,
    pub nome: [u8; 16],
    pub nome_len: usize,
}

impl AreaTrabalho {
    pub fn nova(id: u32, nome: &str, ativa: bool) -> Self {
        let mut n = [0u8; 16];
        let b = nome.as_bytes();
        let len = if b.len() > 16 { 16 } else { b.len() };
        n[..len].copy_from_slice(&b[..len]);
        Self { id, ativa, nome: n, nome_len: len }
    }
}
