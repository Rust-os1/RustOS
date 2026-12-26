//! Terceiro estágio do RustOS (espaço de usuário): usr.esp
//!
//! - Carrega arquivos do sistema em RAM (drivers e bibliotecas da ISO).
//! - Faz a conversa IPC com o Kerma (silencioso).
//! - Carrega a biblioteca gráfica RGE SEPARADA (/usr/bibliotecas/rge.bib) e a inicializa.
//! - Carrega a biblioteca Image Library IL SEPARADA (/usr/bibliotecas/il.bib) e exibe a logo.
//! - Aguarda 3 segundos e carrega o Desktop Environment (DE) (embutido no usr.esp).
//! - O DE carrega/integra FL, DM, WM, PS/2, IM, EM, UI e exibe a interface completa.
//! - Carrega o driver PS/2 teclado SEPARADO (/usr/drivers/ps_teclado.dr) e o inicializa.
//! - Carrega o driver PS/2 mouse SEPARADO (/usr/drivers/ps_mouse.dr) e o inicializa.
//! - O GOP pertence ao Kerma; o desenho é feito pelo DE/driver de vídeo via handoff.

#![no_main]
#![no_std]
#![allow(dead_code)]
#![allow(unsafe_op_in_unsafe_fn)]

extern crate alloc;

mod console;
mod ipc;
mod iso;
mod video;
mod rustfs;
mod ponte;
mod rustfs_montagem;
mod tela;
mod de;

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

    // Exibe a imagem/mensagem por 3 segundos e depois carrega o Desktop Environment (DE).
    boot::stall(core::time::Duration::from_secs(3));

    // Carrega ícone embutido dentro do configuracoes.app (padrão: ícone fica dentro do .app).
    // O app embute um blob RGBA 48x48 com marcador RAPPICON48RGBA.
    #[repr(C)] #[derive(Clone, Copy)]
    struct IconInfo { magic:u32, largura:u32, altura:u32, pixels_ptr:u64, pixels_len:u32, reserved:u32 }
    let app = volume.buscar(b"APLICATIVOS/CONFIGURACOES.APP")
        .or_else(|| volume.buscar(b"APLICATIVOS/CONFIGURAC.APP"))
        .or_else(|| volume.buscar(b"APLICATIVOS/CONF.APP"));
    if let Some(app) = app {
        let bytes = &app.dados;
        let marker: [u8;16] = *b"RAPPICON48RGBA\0\0";
        let mut i: usize = 0;
        while i + 28 <= bytes.len() {
            if bytes[i..i+16] == marker {
                let w = u32::from_le_bytes([bytes[i+16],bytes[i+17],bytes[i+18],bytes[i+19]]);
                let h = u32::from_le_bytes([bytes[i+20],bytes[i+21],bytes[i+22],bytes[i+23]]);
                let len = u32::from_le_bytes([bytes[i+24],bytes[i+25],bytes[i+26],bytes[i+27]]) as usize;
                let data_off = i + 28;
                if data_off + len <= bytes.len() && w > 0 && h > 0 {
                    let ptr = unsafe { bytes.as_ptr().add(data_off) } as u64;
                    let icon = IconInfo { magic: 0x4943_4F4E, largura: w, altura: h, pixels_ptr: ptr, pixels_len: len as u32, reserved: 0 };
                    unsafe { core::ptr::write_volatile(0x0020_E000 as *mut IconInfo, icon); }
                }
                break;
            }
            i += 1;
        }
    }

    // 5) Carrega e inicializa a biblioteca Font Library (fl.bib) separada.
    //    A FL renderiza em buffer offscreen e disponibiliza; o DE/maestro pode usar.
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/FL.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 6) Carrega e inicializa a biblioteca Display Manager (dm.bib) separada.
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/DM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 7) Carrega e inicializa a biblioteca Window Manager (wm.bib) separada.
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/WM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 8) Carrega e inicializa os drivers PS/2 separados (teclado/mouse).
    if let Some(arq) = volume.buscar(b"DRIVERS/PS_TECLADO.DR") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }
    if let Some(arq) = volume.buscar(b"DRIVERS/PS_MOUSE.DR") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 9) Carrega e inicializa Input Manager (im.bib).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/IM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 10) Carrega e inicializa Event Manager (em.bib).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/EM.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 11) Carrega e inicializa UI Framework (ui.bib).
    if let Some(arq) = volume.buscar(b"BIBLIOTECAS/UI.BIB") {
        let buf: &[u8] = &arq.dados;
        if let Ok(image) = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
        ) {
            let _ = boot::start_image(image);
        }
    }

    // 12) Inicia o Desktop Environment (DE) embutido no usr.esp.
    //     O DE integra as bibliotecas/drivers e exibe a interface completa.
    de::iniciar(&volume);

    // Fallback mínimo (se o DE não puder iniciar).
    if let Some(mut c) = tela::abrir_conso_do_handoff() {
        c.limpar();
        let _ = c.escrever("RustOS Beta v0.2 mai9", 10, 10);
    }

    loop { core::hint::spin_loop(); }
}
