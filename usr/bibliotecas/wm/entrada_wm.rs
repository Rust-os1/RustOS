//! WM - Window Manager (wm.bib)
//! Biblioteca separada do usr.esp (gerenciador de janelas).
//!
//! Responsabilidades:
//! 1. Criação de janelas.
//! 2. Remoção de janelas.
//! 3. Movimentação de janelas.
//! 4. Redimensionamento.
//! 5. Minimização.
//! 6. Maximização.
//! 7. Fechamento.
//! 8. Controle de foco.
//! 9. Gerenciamento de janelas sobrepostas.
//! 10. Gerenciamento de áreas de trabalho.
//! 11. Controle de visibilidade.
//! 12. Gerenciamento de bordas e títulos.
//! 13. Comunicação com o RGE.
//! 14. Comunicação com o DM.
//! 15. Composição de janelas (por debaixo dos panos, sem desenhar na tela).

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod video;
mod janela;
mod area_trabalho;
mod composicao;
mod canal_rge;
mod canal_dm;
mod gerenciador_janelas;
mod mailbox_wm;

use uefi::prelude::*;
use crate::gerenciador_janelas::WindowManager;
use crate::mailbox_wm::{publicar, WmInfo, WM_MAGIC, WM_VERSAO};

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    // Inicializa o Window Manager por debaixo dos panos e retorna.

    let mut wm = WindowManager::novo();

    // 13/14. comunicação com RGE e DM (lê mailboxes publicadas pelas bibliotecas)
    wm.sincronizar_rge();
    wm.sincronizar_dm();

    // 10. áreas de trabalho (já existe "Principal"; cria uma extra para gerenciamento)
    let _sec = wm.criar_area_trabalho("Trabalho2");
    wm.selecionar_area_trabalho(0);

    // 1. criação de janelas
    let id_a = wm.criar_janela("Janela A", 20, 20, 300, 180);
    let id_b = wm.criar_janela("Janela B", 60, 60, 260, 160);

    // 12. bordas e títulos
    wm.definir_titulo(id_a, "RustOS WM");
    wm.definir_borda(id_a, 2);
    wm.definir_borda(id_b, 1);

    // 3. movimentação
    wm.mover_janela(id_b, 80, 80);

    // 4. redimensionamento
    wm.redimensionar_janela(id_b, 280, 170);

    // 9. sobreposição / z-order
    wm.trazer_para_frente(id_a);
    wm.enviar_para_tras(id_b);
    wm.trazer_para_frente(id_a);

    // 8. foco
    wm.definir_foco(id_a);

    // 11. visibilidade
    wm.definir_visibilidade(id_b, true);

    // 5. minimização / restauração
    wm.minimizar_janela(id_b);
    wm.restaurar_janela(id_b);

    // 6. maximização (estado interno; sem desenhar)
    wm.maximizar_janela(id_a);
    wm.restaurar_janela(id_a);

    // 10. alternância de área de trabalho (gerenciamento interno)
    wm.selecionar_area_trabalho(1);
    let _id_c = wm.criar_janela("Janela C", 30, 30, 200, 120);
    wm.selecionar_area_trabalho(0);

    // 7. fechamento (fecha uma janela de teste, sem afetar a tela)
    wm.fechar_janela(id_b);

    // 15. composição por debaixo dos panos (sem por na tela de novo)
    wm.compor();

    wm.inicializado = true;

    let info = WmInfo {
        magic: WM_MAGIC,
        versao: WM_VERSAO,
        inicializado: 1,
        janelas_total: wm.janelas_total() as u32,
        janelas_visiveis: wm.janelas_visiveis() as u32,
        janela_focada: wm.janela_focada().unwrap_or(0),
        area_trabalho_ativa: wm.area_ativa,
        areas_trabalho: wm.areas.len() as u32,
        composicao_ativa: if wm.compositor.ativo { 1 } else { 0 },
        rge_conectado: if wm.canal_rge.conectado { 1 } else { 0 },
        dm_conectado: if wm.canal_dm.conectado { 1 } else { 0 },
        eventos_pendentes: wm.eventos_pendentes.len() as u32,
    };
    unsafe { publicar(&info); }

    // Retorna ao usr.esp (maestro). NÃO faz loop. Nada é desenhado na tela.
    Status::SUCCESS
}
