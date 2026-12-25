// --------------------------- 11. Orientação ---------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Orientacao {
    Paisagem = 0,
    Retrato = 1,
    PaisagemInvertida = 2,
    RetratoInvertido = 3,
}
