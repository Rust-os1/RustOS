// --------------------------- 15. Composição de janelas (por debaixo dos panos) ---------------------------
// Monta a ordem de composição (z-order) das janelas visíveis sem desenhar na tela.

use alloc::vec::Vec;
use crate::janela::Janela;

#[derive(Clone, Copy, Debug)]
pub struct CamadaComposicao {
    pub janela_id: u32,
    pub z_index: u32,
    pub area_trabalho: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Compositor {
    pub camadas: Vec<CamadaComposicao>,
    pub ativo: bool,
}

impl Compositor {
    pub fn novo() -> Self { Self { camadas: Vec::new(), ativo: true } }

    /// Recalcula a composição por debaixo dos panos (sem desenhar na tela).
    pub fn compor(&mut self, janelas: &[Janela], area_ativa: u32) {
        self.camadas.clear();
        // coleta visíveis da área ativa
        let mut tmp: Vec<CamadaComposicao> = janelas
            .iter()
            .filter(|j| j.visivel && j.area_trabalho == area_ativa && j.estado as u8 != 3)
            .map(|j| CamadaComposicao { janela_id: j.id, z_index: j.z_index, area_trabalho: j.area_trabalho })
            .collect();
        // ordena por z_index (baixo -> topo)
        tmp.sort_by_key(|c| c.z_index);
        self.camadas = tmp;
        self.ativo = true;
        // Importante: nenhuma escrita em framebuffer/tela aqui.
    }
}
