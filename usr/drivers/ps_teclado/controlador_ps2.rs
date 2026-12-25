use crate::portas::{inb, outb, io_wait};

pub const PORTA_DADOS: u16 = 0x60;
pub const PORTA_STATUS: u16 = 0x64;
pub const PORTA_COMANDO: u16 = 0x64;

pub struct ControladorPs2 {
    pub inicializado: bool,
}

impl ControladorPs2 {
    pub const fn novo() -> Self { Self { inicializado: false } }

    pub fn status(&self) -> u8 { unsafe { inb(PORTA_STATUS) } }

    pub fn esperar_entrada_vazia(&self) {
        for _ in 0..100_000 {
            if self.status() & 0x02 == 0 { return; }
            io_wait();
        }
    }

    pub fn esperar_saida_cheia(&self) -> bool {
        for _ in 0..100_000 {
            if self.status() & 0x01 != 0 { return true; }
            io_wait();
        }
        false
    }

    pub fn enviar_comando(&mut self, cmd: u8) {
        self.esperar_entrada_vazia();
        unsafe { outb(PORTA_COMANDO, cmd); }
    }

    pub fn escrever_dados(&mut self, data: u8) {
        self.esperar_entrada_vazia();
        unsafe { outb(PORTA_DADOS, data); }
    }

    pub fn ler_dados(&mut self) -> Option<u8> {
        if self.esperar_saida_cheia() { Some(unsafe { inb(PORTA_DADOS) }) } else { None }
    }

    pub fn drenar(&mut self) {
        for _ in 0..16 {
            if self.status() & 0x01 == 0 { break; }
            let _ = unsafe { inb(PORTA_DADOS) };
            io_wait();
        }
    }

    pub fn inicializar_teclado(&mut self) -> bool {
        // Desabilita portas, drena, configura, reabilita teclado (porta 1)
        self.enviar_comando(0xAD); // disable first PS/2 port
        self.enviar_comando(0xA7); // disable second PS/2 port (mouse) - seguro
        self.drenar();

        self.enviar_comando(0x20); // read config
        let cfg = self.ler_dados().unwrap_or(0x45);
        // habilita IRQ1 (bit0), mantém tradução scancode set 1 (bit6)
        let nova = (cfg | 0x01) & !0x10; // bit4=0 habilita clock teclado
        self.enviar_comando(0x60);
        self.escrever_dados(nova);

        self.enviar_comando(0xAE); // enable first PS/2 port
        self.inicializado = true;
        true
    }
}
