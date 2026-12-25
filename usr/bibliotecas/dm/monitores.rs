// --------------------------- 1/2/3. Monitores ---------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TipoConexao {
    Desconhecida = 0,
    Interna = 1,
    Hdmi = 2,
    DisplayPort = 3,
    Vga = 4,
    Dvi = 5,
    UsbC = 6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EstadoConexao {
    Desconectado = 0,
    Conectado = 1,
}

#[derive(Clone, Copy, Debug)]
pub struct Monitor {
    pub id: u8,
    pub estado: EstadoConexao,
    pub conexao: TipoConexao,
    pub largura_nativa: u32,
    pub altura_nativa: u32,
    pub taxa_hz: u32,
    pub principal: bool,
    pub nome: [u8; 32],
    pub nome_len: u8,
}

impl Monitor {
    pub const fn vazio(id: u8) -> Self {
        Self {
            id,
            estado: EstadoConexao::Desconectado,
            conexao: TipoConexao::Desconhecida,
            largura_nativa: 0,
            altura_nativa: 0,
            taxa_hz: 0,
            principal: false,
            nome: [0; 32],
            nome_len: 0,
        }
    }

    pub fn com_nome(mut self, nome: &[u8]) -> Self {
        let mut i = 0;
        while i < nome.len() && i < self.nome.len() {
            self.nome[i] = nome[i];
            i += 1;
        }
        self.nome_len = i as u8;
        self
    }
}
