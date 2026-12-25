extern crate alloc;
use alloc::vec::Vec;
use crate::imagem::{Imagem, Rgba, FormatoImagem};
use crate::video::{VideoHandoff, FormatoPixel};

pub fn redimensionar(src:&Imagem, nw:u32, nh:u32) -> Imagem {
    if nw==0 || nh==0 { return Imagem::nova_rgba(1,1); }
    let mut dst = Imagem::nova_rgba(nw,nh);
    let mut y=0u32;
    while y < nh {
        let sy = (y * src.altura) / nh;
        let mut x=0u32;
        while x < nw {
            let sx = (x * src.largura) / nw;
            dst.set_pixel(x,y, src.get_pixel(sx,sy));
            x+=1;
        }
        y+=1;
    }
    dst
}

pub fn recortar(src:&Imagem, x0:u32,y0:u32,w:u32,h:u32) -> Imagem {
    let mut dst = Imagem::nova_rgba(w,h);
    let mut y=0u32;
    while y < h {
        let mut x=0u32;
        while x < w {
            dst.set_pixel(x,y, src.get_pixel(x0+x, y0+y));
            x+=1;
        }
        y+=1;
    }
    dst
}

pub fn rotacionar_90(src:&Imagem) -> Imagem {
    let mut dst = Imagem::nova_rgba(src.altura, src.largura);
    let mut y=0u32;
    while y < src.altura {
        let mut x=0u32;
        while x < src.largura {
            dst.set_pixel(src.altura-1-y, x, src.get_pixel(x,y));
            x+=1;
        }
        y+=1;
    }
    dst
}

pub fn espelhar_horizontal(src:&Imagem) -> Imagem {
    let mut dst = Imagem::nova_rgba(src.largura, src.altura);
    let mut y=0u32;
    while y < src.altura {
        let mut x=0u32;
        while x < src.largura {
            dst.set_pixel(src.largura-1-x, y, src.get_pixel(x,y));
            x+=1;
        }
        y+=1;
    }
    dst
}

pub fn espelhar_vertical(src:&Imagem) -> Imagem {
    let mut dst = Imagem::nova_rgba(src.largura, src.altura);
    let mut y=0u32;
    while y < src.altura {
        let mut x=0u32;
        while x < src.largura {
            dst.set_pixel(x, src.altura-1-y, src.get_pixel(x,y));
            x+=1;
        }
        y+=1;
    }
    dst
}

pub fn converter_para_rgba(img:&mut Imagem) { img.formato = FormatoImagem::Rgba; img.metadados.formato = FormatoImagem::Rgba; img.metadados.canais = 4; }
pub fn converter_para_rgb(img:&Imagem) -> Vec<u8> { img.para_rgb() }

pub fn aplicar_alpha(img:&mut Imagem, alpha:u8) {
    let mut i=3usize;
    while i < img.pixels.len() { img.pixels[i] = alpha; i+=4; }
}

pub fn ajustar_canais(img:&mut Imagem, rm:u8, gm:u8, bm:u8) {
    let mut i=0usize;
    while i+3 < img.pixels.len() {
        img.pixels[i] = ((img.pixels[i] as u16 * rm as u16)/255) as u8;
        img.pixels[i+1] = ((img.pixels[i+1] as u16 * gm as u16)/255) as u8;
        img.pixels[i+2] = ((img.pixels[i+2] as u16 * bm as u16)/255) as u8;
        i+=4;
    }
}

fn empacotar(c:Rgba, formato:u32, bpp:u32) -> u32 {
    let (r,g,b) = (c.r as u32, c.g as u32, c.b as u32);
    if bpp == 3 {
        if formato == FormatoPixel::Bgr as u32 { b | (g<<8) | (r<<16) } else { r | (g<<8) | (b<<16) }
    } else {
        if formato == FormatoPixel::Bgr as u32 { b | (g<<8) | (r<<16) } else { r | (g<<8) | (b<<16) }
    }
}

pub fn blit_para_framebuffer(img:&Imagem, h:&VideoHandoff, dst_x:i32, dst_y:i32) {
    let mut y=0u32;
    while y < img.altura {
        let sy = dst_y + y as i32;
        if sy < 0 || sy as u32 >= h.altura { y+=1; continue; }
        let mut x=0u32;
        while x < img.largura {
            let sx = dst_x + x as i32;
            if sx < 0 || sx as u32 >= h.largura { x+=1; continue; }
            let c = img.get_pixel(x,y);
            // alpha blend sobre preto
            let a = c.a as u16;
            let blended = Rgba::new(((c.r as u16*a)/255) as u8, ((c.g as u16*a)/255) as u8, ((c.b as u16*a)/255) as u8, 255);
            let off = (((sy as u32) * h.stride_pixels + (sx as u32)) * h.bytes_por_pixel) as u64;
            let p = empacotar(blended, h.formato, h.bytes_por_pixel);
            unsafe {
                let addr = (h.fb_base + off) as *mut u8;
                if h.bytes_por_pixel == 4 { core::ptr::write_volatile(addr as *mut u32, p); }
                else if h.bytes_por_pixel == 3 {
                    core::ptr::write_volatile(addr, (p & 0xFF) as u8);
                    core::ptr::write_volatile(addr.add(1), ((p>>8)&0xFF) as u8);
                    core::ptr::write_volatile(addr.add(2), ((p>>16)&0xFF) as u8);
                }
            }
            x+=1;
        }
        y+=1;
    }
}

pub fn limpar_framebuffer(h:&VideoHandoff, cor:Rgba) {
    let mut y=0u32;
    while y < h.altura {
        let mut x=0u32;
        while x < h.largura {
            let off = ((y*h.stride_pixels + x) * h.bytes_por_pixel) as u64;
            let p = empacotar(cor, h.formato, h.bytes_por_pixel);
            unsafe {
                let addr = (h.fb_base + off) as *mut u8;
                if h.bytes_por_pixel == 4 { core::ptr::write_volatile(addr as *mut u32, p); }
                else if h.bytes_por_pixel == 3 {
                    core::ptr::write_volatile(addr, (p & 0xFF) as u8);
                    core::ptr::write_volatile(addr.add(1), ((p>>8)&0xFF) as u8);
                    core::ptr::write_volatile(addr.add(2), ((p>>16)&0xFF) as u8);
                }
            }
            x+=1;
        }
        y+=1;
    }
}
