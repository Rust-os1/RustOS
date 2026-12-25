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

    pub fn enviar_para_mouse(&mut self, data: u8) {
        self.enviar_comando(0xD4); // próximo byte vai para o mouse (porta 2)
        self.escrever_dados(data);
    }

    pub fn inicializar_mouse(&mut self) -> bool {
        // Habilita porta auxiliar (mouse)
        self.enviar_comando(0xA8);
        self.drenar();

        // Habilita IRQ12 (bit1) na config do controlador, sem quebrar teclado
        self.enviar_comando(0x20);
        let cfg = self.ler_dados().unwrap_or(0x47);
        let nova = cfg | 0x02; // bit1 = IRQ mouse
        self.enviar_comando(0x60);
        self.escrever_dados(nova);

        self.inicializado = true;
        true
    }
}
