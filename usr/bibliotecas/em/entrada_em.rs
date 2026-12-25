//! EM - Event Manager (em.bib)
//! Biblioteca separada do usr.esp (gerenciador de eventos).
//!
//! Responsabilidades:
//! 1. Recebimento de eventos.
//! 2. Distribuição de eventos.
//! 3. Gerenciamento de filas de eventos.
//! 4. Priorização de eventos.
//! 5. Gerenciamento de tipos de eventos.
//! 6. Encaminhamento de eventos entre processos.
//! 7. Notificação de eventos.
//! 8. Gerenciamento de assinaturas de eventos.
//! 9. Gerenciamento de eventos de teclado.
//! 10. Gerenciamento de eventos de mouse.
//! 11. Gerenciamento de eventos gráficos.
//! 12. Gerenciamento de eventos de janelas.
//! 13. Gerenciamento de eventos do sistema.
//! 14. Sincronização de eventos.
//! 15. Gerenciamento de eventos assíncronos.
//! 16. Controle de eventos pendentes.
//! 17. Cancelamento de eventos.
//! 18. Tratamento de eventos inválidos.
//!
//! Atua por debaixo dos panos: não desenha nada na tela.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod tipos;
mod fila;
mod assinaturas;
mod mailbox_em;
mod gerenciador_eventos;

use uefi::prelude::*;
use crate::gerenciador_eventos::EventManager;
use crate::mailbox_em::{publicar, EmInfo, EM_MAGIC, EM_VERSAO};

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    // Inicializa o Event Manager por debaixo dos panos e retorna.

    let mut em = EventManager::novo();

    // 8. assinaturas de eventos
    em.registrar_assinaturas_padrao();

    // 1/3/4/5/9/10/11/12/13/15/18. recebimento, filas, prioridade, tipos e coleta
    em.coletar_eventos_do_sistema();

    // 17. cancelamento de eventos (política interna)
    em.cancelar_pendentes_baixa_prioridade();

    // 2/6/7/14/16. distribuição, encaminhamento, notificação, sincronização e pendentes
    em.distribuir();

    em.inicializado = true;

    let info = EmInfo {
        magic: EM_MAGIC,
        versao: EM_VERSAO,
        inicializado: 1,
        recebidos: em.recebidos,
        distribuidos: em.distribuidos,
        enfileirados: em.recebidos, // recebidos válidos enfileirados
        pendentes: em.fila.pendentes(),
        cancelados: em.cancelados,
        invalidos: em.invalidos,
        assinaturas: em.assinaturas.ativas(),
        eventos_teclado: em.eventos_teclado,
        eventos_mouse: em.eventos_mouse,
        eventos_graficos: em.eventos_graficos,
        eventos_janela: em.eventos_janela,
        eventos_sistema: em.eventos_sistema,
        assincronos: em.assincronos,
    };
    unsafe { publicar(&info); }

    // Retorna ao usr.esp (maestro). NÃO faz loop. Nada é desenhado na tela.
    Status::SUCCESS
}
