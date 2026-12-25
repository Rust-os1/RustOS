// --------------------------- Window Manager (WM) ---------------------------
// Responsável por gerenciar janelas por debaixo dos panos.

use alloc::vec::Vec;
use crate::area_trabalho::AreaTrabalho;
use crate::canal_dm::{CanalDm, MsgDm};
use crate::canal_rge::{CanalRge, MsgRge};
use crate::composicao::Compositor;
use crate::janela::{EstadoJanela, Janela, Retangulo};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EventoWm {
    Nenhum = 0,
    JanelaCriada = 1,
    JanelaRemovida = 2,
    JanelaMovida = 3,
    JanelaRedimensionada = 4,
    FocoAlterado = 5,
    AreaTrabalhoAlterada = 6,
    VisibilidadeAlterada = 7,
}

pub struct WindowManager {
    pub janelas: Vec<Janela>,
    pub areas: Vec<AreaTrabalho>,
    pub area_ativa: u32,
    pub proximo_id_janela: u32,
    pub proximo_z: u32,
    pub compositor: Compositor,
    pub canal_rge: CanalRge,
    pub canal_dm: CanalDm,
    pub eventos_pendentes: Vec<EventoWm>,
    pub inicializado: bool,
}

impl WindowManager {
    pub fn novo() -> Self {
        let mut wm = Self {
            janelas: Vec::new(),
            areas: Vec::new(),
            area_ativa: 0,
            proximo_id_janela: 1,
            proximo_z: 1,
            compositor: Compositor::novo(),
            canal_rge: CanalRge::novo(),
            canal_dm: CanalDm::novo(),
            eventos_pendentes: Vec::new(),
            inicializado: false,
        };
        // 10. áreas de trabalho padrão
        wm.areas.push(AreaTrabalho::nova(0, "Principal", true));
        wm.areas.push(AreaTrabalho::nova(1, "Secundaria", false));
        wm
    }

    fn emitir(&mut self, ev: EventoWm) { self.eventos_pendentes.push(ev); }

    fn indice_por_id(&self, id: u32) -> Option<usize> {
        self.janelas.iter().position(|j| j.id == id && j.estado != EstadoJanela::Fechada)
    }

    // 1. Criação de janelas.
    pub fn criar_janela(&mut self, titulo: &str, x: i32, y: i32, w: u32, h: u32) -> u32 {
        let id = self.proximo_id_janela;
        self.proximo_id_janela += 1;
        let mut j = Janela::nova(id, titulo, x, y, w, h, self.area_ativa);
        j.z_index = self.proximo_z;
        self.proximo_z += 1;
        self.janelas.push(j);
        self.emitir(EventoWm::JanelaCriada);
        // foco na janela criada
        self.definir_foco(id);
        self.compor();
        id
    }

    // 2. Remoção de janelas.
    pub fn remover_janela(&mut self, id: u32) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            self.janelas.remove(i);
            self.emitir(EventoWm::JanelaRemovida);
            self.revalidar_foco();
            self.compor();
            return true;
        }
        false
    }

    // 3. Movimentação de janelas.
    pub fn mover_janela(&mut self, id: u32, x: i32, y: i32) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            self.janelas[i].geometria.x = x;
            self.janelas[i].geometria.y = y;
            self.emitir(EventoWm::JanelaMovida);
            self.compor();
            return true;
        }
        false
    }

    // 4. Redimensionamento.
    pub fn redimensionar_janela(&mut self, id: u32, w: u32, h: u32) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            let nw = if w < 1 { 1 } else { w };
            let nh = if h < 1 { 1 } else { h };
            self.janelas[i].geometria.w = nw;
            self.janelas[i].geometria.h = nh;
            self.emitir(EventoWm::JanelaRedimensionada);
            self.compor();
            return true;
        }
        false
    }

    // 5. Minimização.
    pub fn minimizar_janela(&mut self, id: u32) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            self.janelas[i].estado = EstadoJanela::Minimizada;
            self.janelas[i].visivel = false;
            self.emitir(EventoWm::VisibilidadeAlterada);
            self.revalidar_foco();
            self.compor();
            return true;
        }
        false
    }

    // 6. Maximização.
    pub fn maximizar_janela(&mut self, id: u32) -> bool {
        let (max_w, max_h) = self.limites_tela();
        if let Some(i) = self.indice_por_id(id) {
            if self.janelas[i].estado != EstadoJanela::Maximizada {
                self.janelas[i].geometria_restaurada = self.janelas[i].geometria;
            }
            self.janelas[i].estado = EstadoJanela::Maximizada;
            self.janelas[i].visivel = true;
            self.janelas[i].geometria = Retangulo::novo(0, 0, max_w, max_h);
            self.definir_foco(id);
            self.emitir(EventoWm::JanelaRedimensionada);
            self.compor();
            return true;
        }
        false
    }

    pub fn restaurar_janela(&mut self, id: u32) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            self.janelas[i].estado = EstadoJanela::Normal;
            self.janelas[i].geometria = self.janelas[i].geometria_restaurada;
            self.janelas[i].visivel = true;
            self.emitir(EventoWm::VisibilidadeAlterada);
            self.compor();
            return true;
        }
        false
    }

    // 7. Fechamento.
    pub fn fechar_janela(&mut self, id: u32) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            self.janelas[i].estado = EstadoJanela::Fechada;
            self.janelas[i].visivel = false;
            self.janelas[i].focada = false;
            self.emitir(EventoWm::JanelaRemovida);
            self.revalidar_foco();
            self.compor();
            return true;
        }
        false
    }

    // 8. Controle de foco.
    pub fn definir_foco(&mut self, id: u32) -> bool {
        if self.indice_por_id(id).is_none() { return false; }
        for j in self.janelas.iter_mut() {
            j.focada = j.id == id && j.estado != EstadoJanela::Minimizada && j.estado != EstadoJanela::Fechada;
        }
        // trazer para frente ao focar
        self.trazer_para_frente(id);
        self.emitir(EventoWm::FocoAlterado);
        self.canal_dm.enviar(MsgDm::NotificarFoco);
        true
    }

    pub fn janela_focada(&self) -> Option<u32> {
        self.janelas.iter().find(|j| j.focada).map(|j| j.id)
    }

    fn revalidar_foco(&mut self) {
        if self.janela_focada().is_some() { return; }
        // escolhe topo visível da área ativa
        let mut melhor: Option<(u32, u32)> = None; // (z,id)
        for j in self.janelas.iter().filter(|j| j.visivel && j.area_trabalho == self.area_ativa && j.estado != EstadoJanela::Fechada) {
            if melhor.map(|(z, _)| j.z_index >= z).unwrap_or(true) { melhor = Some((j.z_index, j.id)); }
        }
        if let Some((_, id)) = melhor {
            for j in self.janelas.iter_mut() { j.focada = j.id == id; }
        }
    }

    // 9. Gerenciamento de janelas sobrepostas.
    pub fn trazer_para_frente(&mut self, id: u32) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            self.janelas[i].z_index = self.proximo_z;
            self.proximo_z += 1;
            self.compor();
            return true;
        }
        false
    }

    pub fn enviar_para_tras(&mut self, id: u32) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            // z 0 e normaliza depois
            self.janelas[i].z_index = 0;
            self.normalizar_z();
            self.compor();
            return true;
        }
        false
    }

    fn normalizar_z(&mut self) {
        // ordena ids por z atual e reatribui sequencial
        let mut ord: Vec<(u32, u32)> = self.janelas.iter().map(|j| (j.z_index, j.id)).collect();
        ord.sort_by_key(|(z, id)| (*z, *id));
        let mut z = 1u32;
        for (_, id) in ord {
            if let Some(j) = self.janelas.iter_mut().find(|j| j.id == id) { j.z_index = z; z += 1; }
        }
        self.proximo_z = z;
    }

    // 10. Gerenciamento de áreas de trabalho.
    pub fn criar_area_trabalho(&mut self, nome: &str) -> u32 {
        let id = self.areas.len() as u32;
        self.areas.push(AreaTrabalho::nova(id, nome, false));
        id
    }

    pub fn selecionar_area_trabalho(&mut self, id: u32) -> bool {
        if !self.areas.iter().any(|a| a.id == id) { return false; }
        for a in self.areas.iter_mut() { a.ativa = a.id == id; }
        self.area_ativa = id;
        // esconde/mostra por área (visibilidade lógica)
        for j in self.janelas.iter_mut() {
            if j.estado == EstadoJanela::Fechada { continue; }
            if j.estado == EstadoJanela::Minimizada { j.visivel = false; continue; }
            j.visivel = j.area_trabalho == id;
        }
        self.emitir(EventoWm::AreaTrabalhoAlterada);
        self.canal_dm.enviar(MsgDm::NotificarAreaTrabalho);
        self.canal_rge.enviar(MsgRge::NotificarAreaTrabalho);
        self.revalidar_foco();
        self.compor();
        true
    }

    // 11. Controle de visibilidade.
    pub fn definir_visibilidade(&mut self, id: u32, visivel: bool) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            self.janelas[i].visivel = visivel;
            if !visivel && self.janelas[i].focada {
                self.janelas[i].focada = false;
                self.revalidar_foco();
            }
            self.emitir(EventoWm::VisibilidadeAlterada);
            self.compor();
            return true;
        }
        false
    }

    // 12. Gerenciamento de bordas e títulos.
    pub fn definir_borda(&mut self, id: u32, borda: u32) -> bool {
        if let Some(i) = self.indice_por_id(id) { self.janelas[i].borda = borda; return true; }
        false
    }

    pub fn definir_titulo(&mut self, id: u32, titulo: &str) -> bool {
        if let Some(i) = self.indice_por_id(id) {
            let mut t = [0u8; 32];
            let b = titulo.as_bytes();
            let n = if b.len() > 32 { 32 } else { b.len() };
            t[..n].copy_from_slice(&b[..n]);
            self.janelas[i].titulo = t;
            self.janelas[i].titulo_len = n;
            self.janelas[i].tem_titulo = n > 0;
            return true;
        }
        false
    }

    // 13. Comunicação com o RGE.
    pub fn sincronizar_rge(&mut self) {
        self.canal_rge.sincronizar();
        if self.canal_rge.conectado {
            self.canal_rge.enviar(MsgRge::SincronizarSuperficie);
        }
    }

    // 14. Comunicação com o DM.
    pub fn sincronizar_dm(&mut self) {
        self.canal_dm.sincronizar();
        if self.canal_dm.conectado {
            self.canal_dm.enviar(MsgDm::SincronizarResolucao);
        }
    }

    // 15. Composição de janelas (por debaixo dos panos).
    pub fn compor(&mut self) {
        self.compositor.compor(&self.janelas, self.area_ativa);
        // Nenhum desenho na tela: apenas estado interno de composição.
        self.canal_rge.enviar(MsgRge::SolicitarComposicao);
    }

    fn limites_tela(&self) -> (u32, u32) {
        if self.canal_dm.largura_ativa > 0 && self.canal_dm.altura_ativa > 0 {
            return (self.canal_dm.largura_ativa, self.canal_dm.altura_ativa);
        }
        if self.canal_rge.largura > 0 && self.canal_rge.altura > 0 {
            return (self.canal_rge.largura, self.canal_rge.altura);
        }
        (640, 480)
    }

    pub fn janelas_visiveis(&self) -> usize {
        self.janelas.iter().filter(|j| j.visivel && j.estado != EstadoJanela::Fechada && j.area_trabalho == self.area_ativa).count()
    }

    pub fn janelas_total(&self) -> usize {
        self.janelas.iter().filter(|j| j.estado != EstadoJanela::Fechada).count()
    }
}
