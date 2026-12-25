use crate::dispositivos::{RegistroDispositivos, TipoDispositivo};
use crate::eventos::{EventoEntrada, FilaEventos, TipoEventoEntrada};
use crate::mouse::GerenciadorMouse;
use crate::teclado::{EstadoTecla, GerenciadorTeclado};
use crate::mailbox_im::{ler_mouse_ps2, ler_teclado_ps2};

pub struct InputManager {
    pub inicializado: bool,
    pub dispositivos: RegistroDispositivos,
    pub teclado: GerenciadorTeclado,
    pub mouse: GerenciadorMouse,
    pub eventos: FilaEventos,
}

impl InputManager {
    pub fn novo() -> Self {
        Self {
            inicializado: false,
            dispositivos: RegistroDispositivos::novo(),
            teclado: GerenciadorTeclado::novo(),
            mouse: GerenciadorMouse::novo(),
            eventos: FilaEventos::nova(),
        }
    }

    // 1. Detecção de dispositivos de entrada (+ 13. múltiplos dispositivos)
    pub fn detectar_dispositivos(&mut self) {
        let tec = unsafe { ler_teclado_ps2() };
        let mou = unsafe { ler_mouse_ps2() };

        let teclado_ok = tec.map(|t| t.magic != 0 && t.detectado != 0).unwrap_or(false);
        let mouse_ok = mou.map(|m| m.magic != 0 && m.detectado != 0).unwrap_or(false);

        // Registra dispositivos detectados (múltiplos)
        self.dispositivos.detectar_ps2(teclado_ok, mouse_ok);
        // Registra também presença do canal de gerenciamento (teclado/mouse lógicos)
        if teclado_ok {
            self.eventos.enfileirar(EventoEntrada { tipo: TipoEventoEntrada::DispositivoConectado, dado_a: 1, dado_b: 0 });
        }
        if mouse_ok {
            self.eventos.enfileirar(EventoEntrada { tipo: TipoEventoEntrada::DispositivoConectado, dado_a: 2, dado_b: 0 });
        }

        // 2/3. gerenciamento de teclado/mouse
        self.teclado.ativar(teclado_ok);
        self.mouse.ativar(mouse_ok);

        // Se os drivers PS/2 publicaram último scancode/byte, usa como estado inicial
        if let Some(t) = tec {
            if t.ultimo_scancode != 0 {
                self.teclado.processar_scancode(t.ultimo_scancode as u8);
            }
        }
        if let Some(m) = mou {
            if m.ultimo_byte != 0 {
                // usa o último byte como indicação de atividade do mouse
                self.mouse.aplicar_pacote(0x08, 0, 0, 0);
                let _ = m.ultimo_byte;
            }
        }
    }

    // 5/6/7. leitura e identificação de teclas pressionadas/liberadas
    pub fn atualizar_teclado(&mut self) {
        if let Some(sc) = self.teclado.ler_tecla() {
            self.teclado.processar_scancode(sc);
            let tipo = match self.teclado.estado {
                EstadoTecla::Pressionada => TipoEventoEntrada::TeclaPressionada,
                EstadoTecla::Liberada => TipoEventoEntrada::TeclaLiberada,
                EstadoTecla::Nenhuma => TipoEventoEntrada::TeclaPressionada,
            };
            // 11. gerenciamento de eventos de entrada
            self.eventos.enfileirar(EventoEntrada { tipo, dado_a: self.teclado.ultima_tecla as u32, dado_b: 0 });
        }
    }

    // 8/9/10. movimentos, botões e rolagem do mouse
    pub fn atualizar_mouse(&mut self) {
        let antes_mov = self.mouse.movimentos;
        let antes_cliques = self.mouse.cliques;
        let antes_scroll = self.mouse.estado.rolagem;
        self.mouse.sondar();

        if self.mouse.movimentos != antes_mov {
            self.eventos.enfileirar(EventoEntrada {
                tipo: TipoEventoEntrada::MovimentoMouse,
                dado_a: self.mouse.estado.x as u32,
                dado_b: self.mouse.estado.y,
            });
        }
        if self.mouse.cliques != antes_cliques {
            self.eventos.enfileirar(EventoEntrada {
                tipo: TipoEventoEntrada::BotaoMouse,
                dado_a: self.mouse.estado.botoes as u32,
                dado_b: 0,
            });
        }
        if self.mouse.estado.rolagem != antes_scroll {
            self.eventos.enfileirar(EventoEntrada {
                tipo: TipoEventoEntrada::RolagemMouse,
                dado_a: 0,
                dado_b: self.mouse.estado.rolagem,
            });
        }
    }

    // 11/12. gerenciar e distribuir eventos
    pub fn distribuir_eventos(&mut self) -> u32 {
        self.eventos.distribuir_todos()
    }

    pub fn teclados(&self) -> u32 { self.dispositivos.contar_tipo(TipoDispositivo::Teclado) }
    pub fn mouses(&self) -> u32 { self.dispositivos.contar_tipo(TipoDispositivo::Mouse) }
}
