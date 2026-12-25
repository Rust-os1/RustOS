//! IL - Image Library (il.bib)
//! Biblioteca separada do usr.esp (gerenciador de imagens).
//!
//! Responsabilidades:
//! 1. Carregamento de arquivos de imagem.
//! 2. Suporte a PNG.
//! 7. Decodificação de imagens.
//! 8. Codificação de imagens.
//! 9. Redimensionamento de imagens.
//! 10. Recorte de imagens.
//! 11. Rotação de imagens.
//! 12. Espelhamento de imagens.
//! 13. Conversão de formatos.
//! 14. Gerenciamento de canais de cores.
//! 15. Gerenciamento de transparência (Alpha).
//! 16. Gerenciamento de imagens RGBA.
//! 17. Gerenciamento de imagens RGB.
//! 18. Gerenciamento de imagens indexadas.
//! 19. Processamento de imagens.
//! 20. Gerenciamento de metadados.
//! 21. Gerenciamento de imagens animadas.
//! 22. Gerenciamento de quadros de animação.
//! 23. Cache de imagens.
//! 24. Gerenciamento de memória de imagens.
//! 25. Disponibilização de imagens para o RGE e UI Framework.
//!
//! Disponibiliza usr/imagens/logo.png para o usr.esp (maestro) desenhar.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod video;
mod mailbox_il;
mod imagem;
mod png;
mod ops;
mod gerenciador_imagens;

use alloc::vec;
use alloc::vec::Vec;
use uefi::prelude::*;
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileType};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::boot;

use crate::gerenciador_imagens::GerenciadorImagens;
use crate::imagem::Imagem;
use crate::mailbox_il::{publicar, IlInfo, IL_MAGIC, IL_VERSAO};

fn ler_arquivo_logo() -> Option<Vec<u8>> {
    // Lê \usr\imagens\logo.png da partição/ISO via UEFI SimpleFileSystem
    let handle = boot::get_handle_for_protocol::<SimpleFileSystem>().ok()?;
    let mut sfs = boot::open_protocol_exclusive::<SimpleFileSystem>(handle).ok()?;
    let mut root = sfs.open_volume().ok()?;

    // abre usr
    let usr = root.open(cstr16!("usr"), FileMode::Read, FileAttribute::empty()).ok()?;
    let mut usr = match usr.into_type().ok()? { FileType::Dir(d) => d, _ => return None };
    let imagens = usr.open(cstr16!("imagens"), FileMode::Read, FileAttribute::empty()).ok()?;
    let mut imagens = match imagens.into_type().ok()? { FileType::Dir(d) => d, _ => return None };
    let file = imagens.open(cstr16!("logo.png"), FileMode::Read, FileAttribute::empty()).ok()?;
    let mut file = match file.into_type().ok()? { FileType::Regular(f) => f, _ => return None };

    let info = file.get_boxed_info::<uefi::proto::media::file::FileInfo>().ok()?;
    let size = info.file_size() as usize;
    if size == 0 || size > 8 * 1024 * 1024 { return None; }
    let mut buf = vec![0u8; size];
    let read = file.read(&mut buf).ok()?;
    buf.truncate(read);
    Some(buf)
}

// 8. Codificação de imagens (PNG simples/sem compressão) - suporta RGBA
fn codificar_png_rgba(img:&Imagem) -> Vec<u8> {
    fn chunk(t:&[u8;4], d:&[u8]) -> Vec<u8> {
        let mut c = Vec::new(); c.extend_from_slice(t); c.extend_from_slice(d);
        let mut out = Vec::new();
        out.extend_from_slice(&(d.len() as u32).to_be_bytes());
        out.extend_from_slice(&c);
        let crc = crc32(&c);
        out.extend_from_slice(&crc.to_be_bytes());
        out
    }
    fn crc32(data:&[u8]) -> u32 {
        let mut crc: u32 = 0xFFFF_FFFF;
        let mut i=0; while i<data.len(){ let mut b = (crc ^ data[i] as u32) & 0xFF; let mut j=0; while j<8 { b = if (b&1)!=0 { 0xEDB8_8320 ^ (b>>1) } else { b>>1 }; j+=1; } crc = (crc>>8) ^ b; i+=1; }
        !crc
    }
    fn adler32(data:&[u8]) -> u32 {
        let mut a:u32=1; let mut b:u32=0; let mut i=0; while i<data.len(){ a=(a+data[i] as u32)%65521; b=(b+a)%65521; i+=1; } (b<<16)|a
    }
    fn zlib_stored(data:&[u8]) -> Vec<u8> {
        let mut out = Vec::new(); out.extend_from_slice(&[0x78,0x01]);
        let mut i=0; while i < data.len() { let end = core::cmp::min(i+65535, data.len()); let chunk=&data[i..end]; let bfinal = if end>=data.len(){1u8}else{0u8}; out.push(bfinal); out.extend_from_slice(&(chunk.len() as u16).to_le_bytes()); out.extend_from_slice(&((!(chunk.len() as u16)) ).to_le_bytes()); out.extend_from_slice(chunk); i=end; }
        out.extend_from_slice(&adler32(data).to_be_bytes()); out
    }

    let mut raw: Vec<u8> = Vec::with_capacity(((img.largura+1)*img.altura*4) as usize);
    let mut y=0u32; while y<img.altura { raw.push(0); let mut x=0u32; while x<img.largura { let p=img.get_pixel(x,y); raw.push(p.r); raw.push(p.g); raw.push(p.b); raw.push(p.a); x+=1; } y+=1; }

    let mut png: Vec<u8> = Vec::new();
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&img.largura.to_be_bytes());
    ihdr.extend_from_slice(&img.altura.to_be_bytes());
    ihdr.extend_from_slice(&[8,6,0,0,0]); // RGBA 8-bit
    png.extend_from_slice(&chunk(b"IHDR", &ihdr));
    let idat = zlib_stored(&raw);
    png.extend_from_slice(&chunk(b"IDAT", &idat));
    png.extend_from_slice(&chunk(b"IEND", &[]));
    png
}

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    let mut il = GerenciadorImagens::novo();
    let mut exibiu = false;
    let mut largura = 0u32;
    let mut altura = 0u32;
    let mut frames = 0u32;

    // 1/2/7. Carregar e decodificar PNG (usr/imagens/logo.png)
    // Preferência: bytes publicados pelo usr.esp (RustFS/ISO em RAM). Fallback: leitura via UEFI FS.
    let bytes_opt = unsafe { mailbox_il::ler_input() }.map(|s| s.to_vec()).or_else(|| ler_arquivo_logo());
    if let Some(bytes) = bytes_opt {
        if let Some(mut img) = png::decodificar_png(&bytes) {
            largura = img.largura;
            altura = img.altura;

            // 20. metadados já preenchidos no decode
            // 16/17/18. formatos RGBA/RGB/indexada (conversões internas disponíveis)
            let _rgb = img.para_rgb(); // 17. RGB
            // 18. marca suporte indexado via metadados (decode trata PLTE)
            // 13/14/15. conversão/ajuste de canais/transparência
            ops::ajustar_canais(&mut img, 255, 255, 255);
            // 21/22. imagem animada/quadro (estrutura preparada; PNG estático = 1 quadro)
            crate::gerenciador_imagens::GerenciadorImagens::adicionar_quadro_animacao(&mut img, 3000);
            frames = img.quadros.len() as u32;

            // 19. processamento (pipeline) + 9/10/11/12 em cópia (demonstração sob os panos)
            let pequena = ops::redimensionar(&img, img.largura/2, img.altura/2);
            let _corte = ops::recortar(&pequena, 0, 0, core::cmp::min(100, pequena.largura), core::cmp::min(100, pequena.altura));
            let _rot = ops::rotacionar_90(&pequena);
            let _esp = ops::espelhar_horizontal(&pequena);
            let _espv = ops::espelhar_vertical(&pequena);

            // 8. codificação (gera PNG em memória, sem gravar)
            let _png2 = codificar_png_rgba(&pequena);

            // 23/24. cache e memória
            il.registrar(img.clone(), "logo.png");
            // 25. disponibilização para RGE/UI Framework e para o usr.esp (maestro)
            // A IL NÃO desenha na tela: apenas decodifica/processa e publica os dados.
            exibiu = true; // significa "imagem disponibilizada"
            // img fica registrado no gerenciador; ponteiro publicado no mailbox abaixo
            let _keep = img;
        }
    }

    il.inicializada = true;
    let (pixels_ptr, pixels_len) = if let Some(img) = il.ultima() {
        (img.pixels.as_ptr() as u64, img.pixels.len() as u32)
    } else { (0u64, 0u32) };
    let info = IlInfo {
        magic: IL_MAGIC,
        versao: IL_VERSAO,
        inicializada: 1,
        imagens_carregadas: il.cache.qtd,
        largura,
        altura,
        formato_rgba: 1,
        frames,
        cache_itens: il.cache.qtd,
        ultima_operacao: if exibiu { 2 } else { 1 },
        pixels_ptr,
        pixels_len,
        reserved: 0,
    };
    unsafe { publicar(&info); }

    // Mantém o gerenciador vivo (memória dos pixels permanece válida no heap UEFI)
    core::mem::forget(il);

    // Retorna ao usr.esp (maestro). NÃO faz loop.
    Status::SUCCESS
}
