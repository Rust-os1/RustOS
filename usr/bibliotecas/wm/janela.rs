// --------------------------- Modelo de janela ---------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EstadoJanela {
    Normal = 0,
    Minimizada = 1,
    Maximizada = 2,
    Fechada = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct Retangulo {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Retangulo {
    pub const fn novo(x: i32, y: i32, w: u32, h: u32) -> Self { Self { x, y, w, h } }
}

#[derive(Clone, Copy, Debug)]
pub struct Janela {
    pub id: u32,
    pub titulo: [u8; 32],
    pub titulo_len: usize,
    pub geometria: Retangulo,
    pub geometria_restaurada: Retangulo,
    pub visivel: bool,
    pub focada: bool,
    pub z_index: u32,
    pub area_trabalho: u32,
    pub estado: EstadoJanela,
    pub borda: u32,
    pub tem_titulo: bool,
}

impl Janela {
    pub fn nova(id: u32, titulo: &str, x: i32, y: i32, w: u32, h: u32, area_trabalho: u32) -> Self {
        let mut t = [0u8; 32];
        let bytes = titulo.as_bytes();
        let n = if bytes.len() > 32 { 32 } else { bytes.len() };
        t[..n].copy_from_slice(&bytes[..n]);
        let geo = Retangulo::novo(x, y, w, h);
        Self {
            id,
            titulo: t,
            titulo_len: n,
            geometria: geo,
            geometria_restaurada: geo,
            visivel: true,
            focada: false,
            z_index: 0,
            area_trabalho,
            estado: EstadoJanela::Normal,
            borda: 1,
            tem_titulo: true,
        }
    }
}
