//! Terceiro estágio do RustOS (espaço de usuário): usr.esp
//!
//! - Carrega arquivos do sistema em RAM (drivers e bibliotecas da ISO).
//! - Faz a conversa IPC com o Kerma (silencioso).
//! - Carrega a biblioteca gráfica RGE SEPARADA (/usr/bibliotecas/rge.bib) e a inicializa.
//! - Carrega a biblioteca Image Library IL SEPARADA (/usr/bibliotecas/il.bib) e exibe a logo.
//! - Aguarda 3 segundos e carrega a biblioteca Font Library FL SEPARADA (/usr/bibliotecas/fl.bib) (renderiza a frase do sistema).
//! - Carrega a biblioteca Display Manager DM SEPARADA (/usr/bibliotecas/dm.bib) e a inicializa.
//! - Carrega a biblioteca Window Manager WM SEPARADA (/usr/bibliotecas/wm.bib) e a inicializa.
//! - Carrega a biblioteca Input Manager IM SEPARADA (/usr/bibliotecas/im.bib) e a inicializa.
//! - Carrega a biblioteca Event Manager EM SEPARADA (/usr/bibliotecas/em.bib) e a inicializa.
//! - Carrega a biblioteca UI Framework UI SEPARADA (/usr/bibliotecas/ui.bib) e a inicializa.
//! - Carrega o driver PS/2 teclado SEPARADO (/usr/drivers/ps_teclado.dr) e o inicializa.
//! - Carrega o driver PS/2 mouse SEPARADO (/usr/drivers/ps_mouse.dr) e o inicializa.
//! - Localiza e inicia o driver de vídeo SEPARADO (/usr/drivers/video.dr).
//!   Os drivers NÃO estão embutidos no usr.esp: são binários próprios carregados em runtime.
//! - O GOP pertence ao Kerma; o desenho é feito pelo driver de vídeo.

#![no_main]
#![no_std]
#![allow(dead_code)]

extern crate alloc;

mod console;
mod ipc;
mod iso;
mod video;
mod rustfs;
mod ponte;
mod rustfs_montagem;
mod tela;

use uefi::prelude::*;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    // 1) Carrega arquivos do sistema em RAM (drivers e bibliotecas).
    let volume = rustfs_montagem::carregar_e_montar();

    // 2) Conversa IPC com o kerma (silencioso, sem novas mensagens na tela).
    ponte::conversar_com_kerma();

    // 3) Carrega e inicializa a biblioteca RGE separada (rge.bib) a partir de /usr/bibliotecas.
    //    A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //    Ela inicializa e retorna, publicando seu estado no mailbox da RGE.
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/RGE.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // Publica a imagem (logo.png) em mailbox para a IL (fallback robusto além do FS UEFI).
    if let Some(img) = volume.buscar(b"IMAGENS/LOGO.PNG") {
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct IlInputInfo { magic: u32, versao: u32, size: u32, reserved: u32, ptr: u64 }
        let info = IlInputInfo { magic: 0x494C_494E, versao: 1, size: img.dados.len() as u32, reserved: 0, ptr: img.dados.as_ptr() as u64 };
        unsafe { core::ptr::write_volatile(0x0020_D000 as *mut IlInputInfo, info); }
    }

    // 4) Carrega e inicializa a biblioteca Image Library (il.bib) separada.
    //    IL apenas decodifica/disponibiliza a imagem; o usr.esp (maestro) desenha.
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/IL.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // Maestro (usr.esp): lê dados da IL e desenha a logo no framebuffer.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct IlInfo { magic:u32, versao:u32, inicializada:u32, imagens_carregadas:u32, largura:u32, altura:u32, formato_rgba:u32, frames:u32, cache_itens:u32, ultima_operacao:u32, pixels_ptr:u64, pixels_len:u32, reserved:u32 }
    let il_info = unsafe { core::ptr::read_volatile(0x0020_C000 as *const IlInfo) };
    if il_info.magic == 0x494C_3031 && il_info.pixels_ptr != 0 && il_info.largura > 0 && il_info.altura > 0 {
        if let Some(fb) = unsafe { crate::video::obter() } {
            let pixels = unsafe { core::slice::from_raw_parts(il_info.pixels_ptr as *const u8, il_info.pixels_len as usize) };
            // limpa tela
            for y in 0..fb.altura { for x in 0..fb.largura {
                let off = ((y*fb.stride_pixels + x) * fb.bytes_por_pixel) as u64;
                unsafe {
                    let addr = (fb.fb_base + off) as *mut u8;
                    if fb.bytes_por_pixel == 4 { core::ptr::write_volatile(addr as *mut u32, 0x00000000); }
                    else if fb.bytes_por_pixel == 3 { core::ptr::write_volatile(addr,0); core::ptr::write_volatile(addr.add(1),0); core::ptr::write_volatile(addr.add(2),0); }
                }
            }}
            // desenha logo centralizada
            let dx = ((fb.largura as i32) - (il_info.largura as i32)) / 2;
            let dy = ((fb.altura as i32) - (il_info.altura as i32)) / 2;
            let mut y=0u32;
            while y < il_info.altura {
                let sy = dy + y as i32;
                if sy >= 0 && (sy as u32) < fb.altura {
                    let mut x=0u32;
                    while x < il_info.largura {
                        let sx = dx + x as i32;
                        if sx >= 0 && (sx as u32) < fb.largura {
                            let i = ((y*il_info.largura + x) * 4) as usize;
                            if i+3 < pixels.len() {
                                let r=pixels[i] as u32; let g=pixels[i+1] as u32; let b=pixels[i+2] as u32; let a=pixels[i+3] as u32;
                                let rr=((r*a)/255) as u32; let gg=((g*a)/255) as u32; let bb=((b*a)/255) as u32;
                                let packed = if fb.formato == 1 { bb | (gg<<8) | (rr<<16) } else { rr | (gg<<8) | (bb<<16) };
                                let off = (((sy as u32)*fb.stride_pixels + (sx as u32)) * fb.bytes_por_pixel) as u64;
                                unsafe {
                                    let addr = (fb.fb_base + off) as *mut u8;
                                    if fb.bytes_por_pixel == 4 { core::ptr::write_volatile(addr as *mut u32, packed); }
                                    else if fb.bytes_por_pixel == 3 {
                                        core::ptr::write_volatile(addr,(packed&0xFF) as u8);
                                        core::ptr::write_volatile(addr.add(1),((packed>>8)&0xFF) as u8);
                                        core::ptr::write_volatile(addr.add(2),((packed>>16)&0xFF) as u8);
                                    }
                                }
                            }
                        }
                        x+=1;
                    }
                }
                y+=1;
            }
        }
    }

    // Exibe a imagem/mensagem por 3 segundos e depois segue para a tela com a frase.
    boot::stall(core::time::Duration::from_secs(3));

    // 5) Carrega e inicializa a biblioteca Font Library (fl.bib) separada.
    //    A FL renderiza em buffer offscreen e disponibiliza; o usr.esp (maestro) blita na tela.
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/FL.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }
    // Maestro (usr.esp): blita o buffer de texto renderizado pela FL no framebuffer.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FlInfo { magic:u32,versao:u32,inicializada:u32,fontes_carregadas:u32,familias:u32,glifos_cache:u32,tamanho_padrao:u32,unicode_suportado:u32,antialiasing:u32,fallback_ativo:u32,frase_desenhada:u32,buffer_ptr:u64,buffer_len:u32,largura:u32,altura:u32,stride:u32,bpp:u32,formato:u32 }
    let fl_info = unsafe { core::ptr::read_volatile(0x0020_B000 as *const FlInfo) };
    if fl_info.magic == 0x464C_3031 && fl_info.buffer_ptr != 0 && fl_info.buffer_len > 0 {
        if let Some(fb) = unsafe { crate::video::obter() } {
            let src = unsafe { core::slice::from_raw_parts(fl_info.buffer_ptr as *const u8, fl_info.buffer_len as usize) };
            let h = core::cmp::min(fl_info.altura, fb.altura);
            let w = core::cmp::min(fl_info.largura, fb.largura);
            let bpp = core::cmp::min(fl_info.bpp, fb.bytes_por_pixel) as usize;
            let mut y=0u32;
            while y < h {
                let mut x=0u32;
                while x < w {
                    let so = ((y*fl_info.stride + x) * fl_info.bpp) as usize;
                    let doff = ((y*fb.stride_pixels + x) * fb.bytes_por_pixel) as usize;
                    if so + bpp <= src.len() {
                        unsafe {
                            let dst = (fb.fb_base as usize + doff) as *mut u8;
                            let mut i=0usize; while i < bpp { core::ptr::write_volatile(dst.add(i), src[so+i]); i+=1; }
                        }
                    }
                    x+=1;
                }
                y+=1;
            }
        }
    }

    // 4) Carrega e inicializa a biblioteca Display Manager (dm.bib) separada.
    //    A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //    Ela inicializa por debaixo dos panos e retorna (desenho da tela continua igual).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/DM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 5) Carrega e inicializa a biblioteca Window Manager (wm.bib) separada.
    //    A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //    Ela gerencia janelas por debaixo dos panos e retorna (sem desenhar na tela).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/WM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 6) Carrega e inicializa o driver PS/2 teclado separado (ps_teclado.dr).
    //    Driver próprio, não embutido no usr.esp. Inicializa por debaixo dos panos e retorna.
    if let Some(arq) = volume.buscar(b"DRIVERS/PS_TECLADO.DR") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 7) Carrega e inicializa o driver PS/2 mouse separado (ps_mouse.dr).
    //    Driver próprio, não embutido no usr.esp. Inicializa por debaixo dos panos e retorna.
    if let Some(arq) = volume.buscar(b"DRIVERS/PS_MOUSE.DR") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 8) Carrega e inicializa a biblioteca Input Manager (im.bib) separada.
    //    A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //    Ela gerencia entrada por debaixo dos panos e retorna (sem desenhar na tela).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/IM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 9) Carrega e inicializa a biblioteca Event Manager (em.bib) separada.
    //    A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //    Ela gerencia eventos por debaixo dos panos e retorna (sem desenhar na tela).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/EM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 10) Carrega e inicializa a biblioteca UI Framework (ui.bib) separada.
    //     A biblioteca NÃO está embutida no usr.esp: é um binário próprio carregado em runtime.
    //     Ela inicializa o framework de UI por debaixo dos panos e retorna (sem desenhar na tela).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/UI.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 11) Carrega e inicia o driver de vídeo separado (video.dr) a partir de /usr/drivers.
    //     O driver é um binário independente, não embutido no usr.esp.
    if let Some(arq) = volume.buscar(b"DRIVERS/VIDEO.DR") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
            // se o driver retornar, cai no fallback abaixo
        }
    }

    // Fallback mínimo (sem driver): usa handoff do Kerma apenas para não ficar em tela preta.
    if let Some(mut c) = tela::abrir_conso_do_handoff() {
        c.limpar();
        let _ = c.escrever("RustOS Beta v0.2 mai8", 10, 10);
    }

    loop { core::hint::spin_loop(); }
}
