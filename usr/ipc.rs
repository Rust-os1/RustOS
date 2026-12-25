//! IPC (comunicação entre processos) do microkernel RustOS.
//!
//! Fornece: mensagens, portas, PIDs, envio/recebimento e permissões.
//! A ponte é compartilhada entre kerma.r e usr.esp via mailbox em endereço fixo.

pub const MAX_DADOS: usize = 128;
pub const MAX_PORTAS: usize = 8;
pub const MAX_FILA: usize = 4;
pub const MAX_PERMISSOES: usize = 16;
// Endereço físico fixo (2MB) usado como mailbox do ponteiro da ponte IPC.
// A página é reservada pelo Kerma antes do uso.
pub const MAILBOX_ADDR: usize = 0x0020_0000;

pub type Pid = u32;
pub type PortaId = u16;

pub const PID_KERMA: Pid = 1;
pub const PID_USR: Pid = 2;

pub const PORTA_KERMA: PortaId = 1;
pub const PORTA_USR: PortaId = 2;

#[derive(Clone, Copy)]
pub struct Mensagem {
    pub de: Pid,
    pub para_porta: PortaId,
    pub tamanho: usize,
    pub dados: [u8; MAX_DADOS],
}

impl Mensagem {
    pub const fn vazia() -> Self {
        Self { de: 0, para_porta: 0, tamanho: 0, dados: [0; MAX_DADOS] }
    }

    pub fn nova(de: Pid, para_porta: PortaId, dados: &[u8]) -> Self {
        let mut m = Self::vazia();
        m.de = de;
        m.para_porta = para_porta;
        let n = if dados.len() > MAX_DADOS { MAX_DADOS } else { dados.len() };
        let mut i = 0;
        while i < n {
            m.dados[i] = dados[i];
            i += 1;
        }
        m.tamanho = n;
        m
    }
}

#[derive(Clone, Copy)]
pub struct Porta {
    pub id: PortaId,
    pub dona: Pid,
    pub fila: [Mensagem; MAX_FILA],
    pub inicio: usize,
    pub fim: usize,
    pub qtd: usize,
    pub ativa: bool,
}

impl Porta {
    pub const fn nova() -> Self {
        Self {
            id: 0,
            dona: 0,
            fila: [Mensagem::vazia(); MAX_FILA],
            inicio: 0,
            fim: 0,
            qtd: 0,
            ativa: false,
        }
    }

    fn enfileirar(&mut self, msg: Mensagem) -> bool {
        if self.qtd >= MAX_FILA { return false; }
        self.fila[self.fim] = msg;
        self.fim = (self.fim + 1) % MAX_FILA;
        self.qtd += 1;
        true
    }

    fn desenfileirar(&mut self) -> Option<Mensagem> {
        if self.qtd == 0 { return None; }
        let msg = self.fila[self.inicio];
        self.inicio = (self.inicio + 1) % MAX_FILA;
        self.qtd -= 1;
        Some(msg)
    }
}

#[derive(Clone, Copy)]
pub struct Permissao {
    pub de: Pid,
    pub para_porta: PortaId,
    pub permitido: bool,
    pub ativa: bool,
}

impl Permissao {
    pub const fn vazia() -> Self {
        Self { de: 0, para_porta: 0, permitido: false, ativa: false }
    }
}

pub struct PonteIpc {
    pub portas: [Porta; MAX_PORTAS],
    pub permissoes: [Permissao; MAX_PERMISSOES],
    pub n_permissoes: usize,
}

impl PonteIpc {
    pub const fn nova() -> Self {
        Self {
            portas: [Porta::nova(); MAX_PORTAS],
            permissoes: [Permissao::vazia(); MAX_PERMISSOES],
            n_permissoes: 0,
        }
    }

    pub fn criar_porta(&mut self, id: PortaId, dona: Pid) -> bool {
        if self.buscar_porta(id).is_some() { return false; }
        for p in self.portas.iter_mut() {
            if !p.ativa {
                p.id = id;
                p.dona = dona;
                p.inicio = 0;
                p.fim = 0;
                p.qtd = 0;
                p.ativa = true;
                return true;
            }
        }
        false
    }

    pub fn buscar_porta(&mut self, id: PortaId) -> Option<&mut Porta> {
        for p in self.portas.iter_mut() {
            if p.ativa && p.id == id { return Some(p); }
        }
        None
    }

    pub fn definir_permissao(&mut self, de: Pid, para_porta: PortaId, permitido: bool) -> bool {
        // Atualiza se já existe
        let mut i = 0;
        while i < MAX_PERMISSOES {
            let p = &mut self.permissoes[i];
            if p.ativa && p.de == de && p.para_porta == para_porta {
                p.permitido = permitido;
                return true;
            }
            i += 1;
        }
        // Cria nova
        i = 0;
        while i < MAX_PERMISSOES {
            let p = &mut self.permissoes[i];
            if !p.ativa {
                *p = Permissao { de, para_porta, permitido, ativa: true };
                if self.n_permissoes < MAX_PERMISSOES { self.n_permissoes += 1; }
                return true;
            }
            i += 1;
        }
        false
    }

    pub fn pode_enviar(&self, de: Pid, para_porta: PortaId) -> bool {
        let mut i = 0;
        let mut encontrou = false;
        let mut permitido = false;
        while i < MAX_PERMISSOES {
            let p = &self.permissoes[i];
            if p.ativa && p.de == de && p.para_porta == para_porta {
                encontrou = true;
                permitido = p.permitido;
                break;
            }
            i += 1;
        }
        if encontrou { return permitido; }
        // Sem regra explícita: nega por padrão (seguro)
        false
    }

    pub fn enviar(&mut self, de: Pid, para_porta: PortaId, dados: &[u8]) -> bool {
        if !self.pode_enviar(de, para_porta) { return false; }
        let msg = Mensagem::nova(de, para_porta, dados);
        match self.buscar_porta(para_porta) {
            Some(porta) => porta.enfileirar(msg),
            None => false,
        }
    }

    pub fn receber(&mut self, para_porta: PortaId, dona_esperada: Pid) -> Option<Mensagem> {
        // Só a dona da porta pode receber
        let porta = self.buscar_porta(para_porta)?;
        if porta.dona != dona_esperada { return None; }
        porta.desenfileirar()
    }
}

/// Publica o ponteiro da ponte no mailbox fixo (chamado pelo kerma).
pub unsafe fn publicar_ponte(ptr: *mut PonteIpc) {
    let slot = MAILBOX_ADDR as *mut u64;
    unsafe { slot.write_volatile(ptr as u64) };
}

/// Obtém o ponteiro da ponte a partir do mailbox fixo (chamado pelo usr).
pub unsafe fn obter_ponte() -> Option<&'static mut PonteIpc> {
    let slot = MAILBOX_ADDR as *const u64;
    let v = unsafe { slot.read_volatile() };
    if v == 0 { return None; }
    let ptr = v as *mut PonteIpc;
    Some(unsafe { &mut *ptr })
}
