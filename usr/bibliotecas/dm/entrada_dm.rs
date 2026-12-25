//! DM - Display Manager (dm.bib)
//! Biblioteca separada do usr.esp (gerenciador de display).
//!
//! Responsabilidades:
//! 1. Detecção de monitores.
//! 2. Identificação dos monitores conectados.
//! 3. Gerenciamento de múltiplos monitores.
//! 4. Gerenciamento de resoluções.
//! 5. Gerenciamento de taxas de atualização.
//! 6. Gerenciamento de conexões HDMI, DisplayPort e VGA.
//! 7. Seleção da saída de vídeo.
//! 8. Configuração do monitor principal.
//! 9. Detecção de conexão e desconexão.
//! 10. Gerenciamento de modos de vídeo.
//! 11. Configuração de orientação da tela.
//! 12. Comunicação com o driver de vídeo.
//! 13. Comunicação com o Graphics Engine.
//! 14. Notificação de eventos de vídeo.
//!
//! Por enquanto atua por debaixo dos panos: o desenho da tela continua igual.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod video;
mod monitores;
mod modos_video;
mod orientacao;
mod eventos_video;
mod canal_driver_video;
mod canal_graphics_engine;
mod gerenciador_display;
mod mailbox_dm;

use uefi::prelude::*;
use crate::gerenciador_display::DisplayManager;
use crate::mailbox_dm::{publicar, DmInfo, DM_MAGIC, DM_VERSAO};
use crate::orientacao::Orientacao;

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    // Inicializa o Display Manager por debaixo dos panos e retorna.

    let mut dm = DisplayManager::novo();

    // 1/2/3. detectar e identificar monitores
    dm.detectar_monitores();
    let _conectados = dm.identificar_conectados();

    // 10. modos de vídeo
    dm.carregar_modos();

    // 4/5. resolução/taxa ativa a partir do monitor principal
    let (largura, altura, taxa) = if let Some(m) = dm.monitores.iter().find(|m| m.principal) {
        (m.largura_nativa, m.altura_nativa, m.taxa_hz)
    } else { (0, 0, 0) };

    // 6/7. conexão/saída ativa
    if let Some(m) = dm.monitores.iter().find(|m| m.principal) {
        dm.saida_ativa = m.conexao;
    }
    dm.selecionar_saida(dm.saida_ativa);

    // 8. monitor principal
    let _ = dm.definir_monitor_principal(dm.monitor_principal);

    // 11. orientação padrão
    dm.definir_orientacao(Orientacao::Paisagem);

    // 12. comunicação com driver de vídeo
    dm.sincronizar_driver_video();

    // 13. comunicação com Graphics Engine
    dm.sincronizar_graphics_engine();

    // 9. hotplug (detecção inicial)
    dm.detectar_hotplug();

    // 14. notificação de eventos (estado inicial)
    dm.emitir_evento(crate::eventos_video::TipoEventoVideo::MonitorConectado, dm.monitor_principal);

    dm.inicializado = true;

    let info = DmInfo {
        magic: DM_MAGIC,
        versao: DM_VERSAO,
        inicializado: 1,
        monitores_conectados: dm.identificar_conectados().len() as u32,
        monitor_principal: dm.monitor_principal as u32,
        largura_ativa: largura,
        altura_ativa: altura,
        taxa_hz_ativa: taxa,
        saida_ativa: dm.saida_ativa as u32,
        orientacao: dm.orientacao as u32,
        modos_disponiveis: dm.modos.len() as u32,
        eventos_pendentes: dm.eventos.len() as u32,
        driver_conectado: if dm.canal_driver.conectado { 1 } else { 0 },
        ge_conectado: if dm.canal_ge.conectado { 1 } else { 0 },
    };
    unsafe { publicar(&info); }

    // Retorna ao usr.esp (maestro). NÃO faz loop. Desenho da tela continua igual.
    Status::SUCCESS
}
