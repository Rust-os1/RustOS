use crate::controlador_ps2::ControladorPs2;

pub struct TecladoPs2 {
    pub detectado: bool,
    pub ultimo_scancode: u8,
    pub erros: u32,
}

impl TecladoPs2 {
    pub const fn novo() -> Self { Self { detectado: false, ultimo_scancode: 0, erros: 0 } }

    pub fn detectar(&mut self, ctrl: &mut ControladorPs2) -> bool {
        // reset/identify simples: envia 0xF2 (identify) ou 0xEE (echo)
        ctrl.escrever_dados(0xEE);
        match ctrl.ler_dados() {
            Some(0xEE) | Some(0xFA) => { self.detectado = true; true }
            Some(v) => { self.ultimo_scancode = v; self.detectado = true; true } // respondeu algo
            None => {
                // alguns ambientes não respondem ao echo imediatamente; considera detectável se ctrl inicializou
                self.detectado = ctrl.inicializado;
                self.detectado
            }
        }
    }

    pub fn ler_scancode(&mut self, ctrl: &mut ControladorPs2) -> Option<u8> {
        if ctrl.status() & 0x01 == 0 { return None; }
        let v = unsafe { crate::portas::inb(crate::controlador_ps2::PORTA_DADOS) };
        self.ultimo_scancode = v;
        Some(v)
    }
}
