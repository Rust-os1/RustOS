extern crate alloc;
use alloc::vec::Vec;
use crate::imagem::{Imagem, QuadroAnimacao};

pub struct CacheImagens {
    pub nomes: Vec<&'static str>,
    pub qtd: u32,
}
impl CacheImagens {
    pub fn novo() -> Self { Self { nomes: Vec::new(), qtd: 0 } }
    pub fn registrar(&mut self, nome:&'static str) { self.nomes.push(nome); self.qtd += 1; }
}

pub struct GerenciadorImagens {
    pub inicializada: bool,
    pub imagens: Vec<Imagem>,
    pub cache: CacheImagens,
    pub memoria_usada: usize,
}

impl GerenciadorImagens {
    pub fn novo() -> Self { Self { inicializada:false, imagens:Vec::new(), cache:CacheImagens::novo(), memoria_usada:0 } }

    pub fn registrar(&mut self, img: Imagem, nome:&'static str) {
        self.memoria_usada += img.pixels.len();
        self.cache.registrar(nome);
        self.imagens.push(img);
    }

    pub fn ultima(&self) -> Option<&Imagem> { self.imagens.last() }

    pub fn adicionar_quadro_animacao(img:&mut Imagem, atraso_ms:u32) {
        let quadro = QuadroAnimacao { pixels: img.pixels.clone(), atraso_ms };
        img.quadros.push(quadro);
        img.metadados.canais = img.metadados.canais; // mantém
    }
}
