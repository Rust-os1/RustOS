#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CategoriaEvento {
    Teclado,
    Mouse,
    Grafico,
    Janela,
    Sistema,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Prioridade {
    Baixa = 0,
    Normal = 1,
    Alta = 2,
    Critica = 3,
}

#[derive(Clone, Copy)]
pub struct Evento {
    pub id: u32,
    pub categoria: CategoriaEvento,
    pub codigo: u32,
    pub origem: u32,
    pub destino: u32,
    pub prioridade: Prioridade,
    pub assincrono: bool,
    pub cancelado: bool,
    pub valido: bool,
}

impl Evento {
    pub const fn invalido() -> Self {
        Self {
            id: 0,
            categoria: CategoriaEvento::Sistema,
            codigo: 0,
            origem: 0,
            destino: 0,
            prioridade: Prioridade::Baixa,
            assincrono: false,
            cancelado: false,
            valido: false,
        }
    }
}
