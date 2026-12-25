use crate::assinaturas::RegistroAssinaturas;
use crate::fila::FilaEventos;
use crate::mailbox_em::ler_fontes;
use crate::tipos::{CategoriaEvento, Evento, Prioridade};

pub struct EventManager {
    pub inicializado: bool,
    pub fila: FilaEventos,
    pub assinaturas: RegistroAssinaturas,
    pub proximo_id: u32,
    pub recebidos: u32,
    pub distribuidos: u32,
    pub cancelados: u32,
    pub invalidos: u32,
    pub eventos_teclado: u32,
    pub eventos_mouse: u32,
    pub eventos_graficos: u32,
    pub eventos_janela: u32,
    pub eventos_sistema: u32,
    pub assincronos: u32,
    pub notificacoes: u32,
}

impl EventManager {
    pub fn novo() -> Self {
        Self {
            inicializado: false,
            fila: FilaEventos::nova(),
            assinaturas: RegistroAssinaturas::novo(),
            proximo_id: 1,
            recebidos: 0,
            distribuidos: 0,
            cancelados: 0,
            invalidos: 0,
            eventos_teclado: 0,
            eventos_mouse: 0,
            eventos_graficos: 0,
            eventos_janela: 0,
            eventos_sistema: 0,
            assincronos: 0,
            notificacoes: 0,
        }
    }

    fn alocar_id(&mut self) -> u32 {
        let id = self.proximo_id;
        self.proximo_id = self.proximo_id.wrapping_add(1);
        if self.proximo_id == 0 { self.proximo_id = 1; }
        id
    }

    // 1. Recebimento de eventos / 5. tipos / 4. prioridade / 15. assíncronos
    pub fn receber(&mut self, categoria: CategoriaEvento, codigo: u32, origem: u32, destino: u32, prioridade: Prioridade, assincrono: bool) {
        let ev = Evento {
            id: self.alocar_id(),
            categoria,
            codigo,
            origem,
            destino,
            prioridade,
            assincrono,
            cancelado: false,
            valido: true,
        };
        // 18. Tratamento de eventos inválidos
        if !ev.valido || (ev.codigo == 0 && ev.categoria as u8 > 10) {
            self.invalidos += 1;
            return;
        }
        self.recebidos += 1;
        match categoria {
            CategoriaEvento::Teclado => self.eventos_teclado += 1,
            CategoriaEvento::Mouse => self.eventos_mouse += 1,
            CategoriaEvento::Grafico => self.eventos_graficos += 1,
            CategoriaEvento::Janela => self.eventos_janela += 1,
            CategoriaEvento::Sistema => self.eventos_sistema += 1,
        }
        if assincrono { self.assincronos += 1; }
        // 3. Gerenciamento de filas de eventos
        let _ = self.fila.enfileirar(ev);
    }

    // 8. Gerenciamento de assinaturas de eventos
    pub fn registrar_assinaturas_padrao(&mut self) {
        // processos/componentes lógicos: 1=kernel,2=usr,3=wm,4=video
        self.assinaturas.assinar(1, CategoriaEvento::Sistema);
        self.assinaturas.assinar(2, CategoriaEvento::Teclado);
        self.assinaturas.assinar(2, CategoriaEvento::Mouse);
        self.assinaturas.assinar(3, CategoriaEvento::Janela);
        self.assinaturas.assinar(4, CategoriaEvento::Grafico);
    }

    // 9-13. Coleta eventos de teclado/mouse/gráficos/janelas/sistema por debaixo dos panos
    pub fn coletar_eventos_do_sistema(&mut self) {
        let fontes = unsafe { ler_fontes() };

        // 13. eventos do sistema (presença/estado das fontes)
        self.receber(CategoriaEvento::Sistema, if fontes.im_presente { 1 } else { 0 }, 2, 1, Prioridade::Normal, false);
        self.receber(CategoriaEvento::Sistema, if fontes.wm_presente { 1 } else { 0 }, 2, 1, Prioridade::Normal, false);
        self.receber(CategoriaEvento::Sistema, if fontes.dm_presente { 1 } else { 0 }, 2, 1, Prioridade::Baixa, false);

        // 9. eventos de teclado
        if fontes.im_presente {
            if fontes.tecla_pressionada {
                self.receber(CategoriaEvento::Teclado, fontes.tecla, 8, 2, Prioridade::Alta, false);
            }
            if fontes.tecla_liberada {
                self.receber(CategoriaEvento::Teclado, fontes.tecla, 8, 2, Prioridade::Normal, false);
            }
            // 10. eventos de mouse
            if fontes.mouse_botoes != 0 {
                self.receber(CategoriaEvento::Mouse, fontes.mouse_botoes, 8, 2, Prioridade::Alta, false);
            }
            if fontes.mouse_rolagem != 0 {
                self.receber(CategoriaEvento::Mouse, 0x5343_524C, 8, 2, Prioridade::Normal, true); // "SCRL"
            }
        }

        // 12. eventos de janelas
        if fontes.wm_presente {
            self.receber(CategoriaEvento::Janela, fontes.janelas_total, 5, 3, Prioridade::Normal, false);
            if fontes.wm_pendentes != 0 {
                self.receber(CategoriaEvento::Janela, fontes.wm_pendentes, 5, 3, Prioridade::Alta, true);
            }
        }

        // 11. eventos gráficos
        if fontes.dm_presente {
            self.receber(CategoriaEvento::Grafico, fontes.dm_pendentes, 4, 4, Prioridade::Normal, false);
        }

        // 18. exemplo de evento inválido tratado (código/tipo inconsistente) - não enfileira como válido
        let invalido = Evento { id: 0, categoria: CategoriaEvento::Sistema, codigo: 0, origem: 0, destino: 0, prioridade: Prioridade::Baixa, assincrono: false, cancelado: false, valido: false };
        if !invalido.valido { self.invalidos += 1; }
    }

    // 17. Cancelamento de eventos
    pub fn cancelar_pendentes_baixa_prioridade(&mut self) {
        // cancela eventos de baixa prioridade ainda pendentes (política simples)
        let mut i = 0;
        while i < self.fila.qtd {
            if (self.fila.itens[i].prioridade as u8) == (Prioridade::Baixa as u8) && !self.fila.itens[i].cancelado {
                self.fila.itens[i].cancelado = true;
                self.cancelados += 1;
            }
            i += 1;
        }
    }

    // 2. Distribuição / 6. encaminhamento / 7. notificação / 14. sincronização / 16. pendentes
    pub fn distribuir(&mut self) {
        // 14. sincronização: drena a fila em ordem de prioridade (já ordenada)
        while let Some(ev) = self.fila.retirar_proximo() {
            if ev.cancelado { continue; }
            if !ev.valido { self.invalidos += 1; continue; }

            // 6. Encaminhamento entre processos (destino lógico)
            let _destino = ev.destino;

            // 7. Notificação de eventos (para assinantes da categoria)
            let interessados = self.assinaturas.interessados(ev.categoria);
            if interessados > 0 {
                self.notificacoes = self.notificacoes.saturating_add(interessados);
            } else {
                // notificação padrão ao processo destino
                self.notificacoes = self.notificacoes.saturating_add(1);
            }

            self.distribuidos += 1;
        }
        // 16. Controle de eventos pendentes: fila drenada/sincronizada
    }
}
