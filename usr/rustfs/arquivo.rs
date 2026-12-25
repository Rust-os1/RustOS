extern crate alloc;

use alloc::vec::Vec;

/// Representa um arquivo carregado do RustFS para a RAM.
#[derive(Clone)]
pub struct Arquivo {
    pub nome: [u8; 64],
    pub nome_len: usize,
    pub dados: Vec<u8>,
}

impl Arquivo {
    pub fn novo(nome: &[u8], dados: Vec<u8>) -> Self {
        let mut n = [0u8; 64];
        let len = core::cmp::min(nome.len(), 64);
        n[..len].copy_from_slice(&nome[..len]);
        Self { nome: n, nome_len: len, dados }
    }

    pub fn nome_bytes(&self) -> &[u8] {
        &self.nome[..self.nome_len]
    }
}
