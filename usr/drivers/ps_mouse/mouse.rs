use crate::controlador_ps2::ControladorPs2;

pub struct MousePs2 {
    pub detectado: bool,
    pub ultimo_byte: u8,
    pub erros: u32,
}

impl MousePs2 {
    pub const fn novo() -> Self { Self { detectado: false, ultimo_byte: 0, erros: 0 } }

    pub fn detectar(&mut self, ctrl: &mut ControladorPs2) -> bool {
        // reset mouse e espera ACK (0xFA) / self-test
        ctrl.enviar_para_mouse(0xFF);
        for _ in 0..4 {
            if let Some(v) = ctrl.ler_dados() {
                self.ultimo_byte = v;
                if v == 0xFA || v == 0xAA { // ACK ou self-test OK
                    self.detectado = true;
                    // habilita streaming de dados
                    ctrl.enviar_para_mouse(0xF4);
                    let _ = ctrl.ler_dados();
                    return true;
                }
            }
        }
        // Se não respondeu claramente, ainda marca como inicializado para estado por debaixo dos panos
        self.detectado = ctrl.inicializado;
        self.detectado
    }

    pub fn ler_pacote(&mut self, ctrl: &mut ControladorPs2) -> Option<u8> {
        if ctrl.status() & 0x01 == 0 { return None; }
        let v = unsafe { crate::portas::inb(crate::controlador_ps2::PORTA_DADOS) };
        self.ultimo_byte = v;
        Some(v)
    }
}
