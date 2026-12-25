extern crate alloc;

use alloc::vec::Vec;
use super::arquivo::Arquivo;

/// Volume RustFS montado em RAM.
pub struct Volume {
    pub arquivos: Vec<Arquivo>,
    pub montado: bool,
}

impl Volume {
    pub fn novo() -> Self {
        Self { arquivos: Vec::new(), montado: false }
    }

    pub fn montar(&mut self) {
        self.arquivos.clear();
        self.montado = true;
    }

    pub fn adicionar(&mut self, arquivo: Arquivo) {
        self.arquivos.push(arquivo);
    }

    pub fn quantidade(&self) -> usize {
        self.arquivos.len()
    }

    pub fn buscar(&self, nome: &[u8]) -> Option<&Arquivo> {
        for a in self.arquivos.iter() {
            if a.nome_bytes() == nome {
                return Some(a);
            }
        }
        None
    }
}
