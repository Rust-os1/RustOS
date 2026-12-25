extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormatoImagem { Rgba, Rgb, Indexada }

#[derive(Clone, Copy)]
pub struct Rgba { pub r:u8, pub g:u8, pub b:u8, pub a:u8 }
impl Rgba { pub const fn new(r:u8,g:u8,b:u8,a:u8)->Self{Self{r,g,b,a}} }

#[derive(Clone)]
pub struct MetadadosImagem {
    pub largura: u32,
    pub altura: u32,
    pub formato: FormatoImagem,
    pub canais: u8,
    pub bits_por_canal: u8,
}

#[derive(Clone)]
pub struct QuadroAnimacao {
    pub pixels: Vec<u8>, // RGBA
    pub atraso_ms: u32,
}

#[derive(Clone)]
pub struct Imagem {
    pub pixels: Vec<u8>, // RGBA
    pub largura: u32,
    pub altura: u32,
    pub formato: FormatoImagem,
    pub paleta: Vec<Rgba>, // para indexada
    pub metadados: MetadadosImagem,
    pub quadros: Vec<QuadroAnimacao>, // animação
}

impl Imagem {
    pub fn nova_rgba(largura:u32, altura:u32) -> Self {
        let size = (largura as usize) * (altura as usize) * 4;
        Self {
            pixels: vec![0u8; size],
            largura, altura,
            formato: FormatoImagem::Rgba,
            paleta: Vec::new(),
            metadados: MetadadosImagem { largura, altura, formato: FormatoImagem::Rgba, canais:4, bits_por_canal:8 },
            quadros: Vec::new(),
        }
    }

    pub fn from_rgba(largura:u32, altura:u32, pixels:Vec<u8>) -> Self {
        let mut img = Self::nova_rgba(largura, altura);
        img.pixels = pixels;
        img
    }

    pub fn get_pixel(&self, x:u32,y:u32) -> Rgba {
        if x>=self.largura || y>=self.altura { return Rgba::new(0,0,0,0); }
        let i = ((y*self.largura + x) * 4) as usize;
        Rgba::new(self.pixels[i], self.pixels[i+1], self.pixels[i+2], self.pixels[i+3])
    }

    pub fn set_pixel(&mut self, x:u32,y:u32, c:Rgba) {
        if x>=self.largura || y>=self.altura { return; }
        let i = ((y*self.largura + x) * 4) as usize;
        self.pixels[i]=c.r; self.pixels[i+1]=c.g; self.pixels[i+2]=c.b; self.pixels[i+3]=c.a;
    }

    pub fn para_rgb(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity((self.largura*self.altura*3) as usize);
        let mut i=0usize;
        while i+3 < self.pixels.len() {
            out.push(self.pixels[i]); out.push(self.pixels[i+1]); out.push(self.pixels[i+2]);
            i+=4;
        }
        out
    }
}
