//! Aplicativo Configurações (configuracoes.app) - RustOS
//! Binário separado do usr.esp. Padrão de aplicativos: .app
//!
//! Abre uma tela de configurações simples usando o framebuffer (handoff do Kerma).

#![no_main]
#![no_std]
#![allow(dead_code)]
#![allow(unsafe_op_in_unsafe_fn)]

extern crate alloc;

include!("../../sistema/janela_padrao.rs");

#[used]
static ICON_BLOB: &[u8] = include_bytes!("icone48.icon");

static mut LAST_MX: i32 = 0;
static mut LAST_MY: i32 = 0;
static mut HAS_CURSOR: bool = false;


use uefi::prelude::*;
use uefi::boot;

const VIDEO_MAILBOX_ADDR: usize = 0x0020_1000;
const VIDEO_MAGIC: u32 = 0x5644_5246; // "VDRF"
const VIDEO_VERSAO: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
struct VideoHandoff {
    magic: u32,
    versao: u32,
    fb_base: u64,
    fb_size: u64,
    largura: u32,
    altura: u32,
    stride_pixels: u32,
    bytes_por_pixel: u32,
    formato: u32,
    modo_atual: u32,
    total_modos: u32,
}

impl VideoHandoff {
    fn valido(&self) -> bool {
        self.magic == VIDEO_MAGIC && self.versao == VIDEO_VERSAO && self.fb_base != 0 && self.largura > 0 && self.altura > 0
    }
}

#[derive(Clone, Copy)]
struct Cor { r:u8,g:u8,b:u8,a:u8 }
impl Cor { const fn rgb(r:u8,g:u8,b:u8)->Self{Self{r,g,b,a:255}} }

#[derive(Clone, Copy)]
struct Fb { base:*mut u8, size:usize, w:u32, h:u32, stride:u32, bpp:u32, formato:u32 }
impl Fb {
    fn from_handoff(h: VideoHandoff) -> Self { Self{base:h.fb_base as *mut u8,size:h.fb_size as usize,w:h.largura,h:h.altura,stride:h.stride_pixels,bpp:h.bytes_por_pixel,formato:h.formato} }
    fn from_buf(buf:&mut [u8], w:u32,h:u32,stride:u32,bpp:u32,formato:u32)->Self{ Self{base:buf.as_mut_ptr(),size:buf.len(),w,h,stride,bpp,formato} }
    #[inline] unsafe fn put_pixel(&self,x:i32,y:i32,c:Cor){
        if x<0||y<0 {return;} let (x,y)=(x as u32,y as u32); if x>=self.w||y>=self.h {return;}
        let off=((y*self.stride+x)*self.bpp) as usize; if off+(self.bpp as usize)>self.size {return;}
        let ptr=self.base.add(off); let (r,g,b)=(c.r as u32,c.g as u32,c.b as u32);
        if self.bpp==4 { let packed = if self.formato==1 { b|(g<<8)|(r<<16) } else { r|(g<<8)|(b<<16) }; core::ptr::write_volatile(ptr as *mut u32, packed); }
        else if self.bpp==3 { let (c0,c1,c2)= if self.formato==1 {(b as u8,g as u8,r as u8)} else {(r as u8,g as u8,b as u8)}; core::ptr::write_volatile(ptr,c0); core::ptr::write_volatile(ptr.add(1),c1); core::ptr::write_volatile(ptr.add(2),c2); }
    }
    unsafe fn fill_rect(&self,x:i32,y:i32,w:i32,h:i32,c:Cor){
        let x0=x.max(0); let y0=y.max(0); let x1=(x+w).min(self.w as i32); let y1=(y+h).min(self.h as i32);
        if x0>=x1 || y0>=y1 { return; }
        if self.bpp == 4 {
            let (r,g,b)=(c.r as u32,c.g as u32,c.b as u32);
            let packed = if self.formato==1 { b|(g<<8)|(r<<16) } else { r|(g<<8)|(b<<16) };
            let mut yy=y0; while yy<y1 {
                let mut xx=x0; while xx<x1 {
                    let off=((yy as u32*self.stride + xx as u32)*4) as usize;
                    if off+4 <= self.size { core::ptr::write_volatile(self.base.add(off) as *mut u32, packed); }
                    xx+=1;
                }
                yy+=1;
            }
        } else {
            let mut yy=y0; while yy<y1 { let mut xx=x0; while xx<x1 { self.put_pixel(xx,yy,c); xx+=1;} yy+=1; }
        }
    }
    unsafe fn rect(&self,x:i32,y:i32,w:i32,h:i32,c:Cor){ let mut i=0; while i<w { self.put_pixel(x+i,y,c); self.put_pixel(x+i,y+h-1,c); i+=1;} let mut j=0; while j<h { self.put_pixel(x,y+j,c); self.put_pixel(x+w-1,y+j,c); j+=1;} }
    unsafe fn blit_from(&self, src:&[u8]){ let n=core::cmp::min(self.size, src.len()); core::ptr::copy_nonoverlapping(src.as_ptr(), self.base, n); }
}

static FONT8X8: [[u8;8];96] = [
    [0,0,0,0,0,0,0,0],[0x18,0x3C,0x3C,0x18,0x18,0x00,0x18,0],[0x36,0x36,0x00,0,0,0,0,0],[0x36,0x7F,0x36,0x36,0x7F,0x36,0,0],
    [0x0C,0x3E,0x03,0x1E,0x30,0x1F,0x0C,0],[0,0x63,0x33,0x18,0x0C,0x66,0x63,0],[0x1C,0x36,0x1C,0x6E,0x3B,0x33,0x6E,0],[0x06,0x06,0x03,0,0,0,0,0],
    [0x18,0x0C,0x06,0x06,0x06,0x0C,0x18,0],[0x06,0x0C,0x18,0x18,0x18,0x0C,0x06,0],[0,0x66,0x3C,0xFF,0x3C,0x66,0,0],[0,0x0C,0x0C,0x3F,0x0C,0x0C,0,0],
    [0,0,0,0,0,0x0C,0x0C,0x06],[0,0,0,0x3F,0,0,0,0],[0,0,0,0,0,0x0C,0x0C,0],[0x60,0x30,0x18,0x0C,0x06,0x03,0x01,0],
    [0x3E,0x63,0x73,0x7B,0x6F,0x67,0x3E,0],[0x0C,0x0E,0x0C,0x0C,0x0C,0x0C,0x3F,0],[0x1E,0x33,0x30,0x1C,0x06,0x33,0x3F,0],[0x1E,0x33,0x30,0x1C,0x30,0x33,0x1E,0],
    [0x38,0x3C,0x36,0x33,0x7F,0x30,0x78,0],[0x3F,0x03,0x1F,0x30,0x30,0x33,0x1E,0],[0x1C,0x06,0x03,0x1F,0x33,0x33,0x1E,0],[0x3F,0x33,0x30,0x18,0x0C,0x0C,0x0C,0],
    [0x1E,0x33,0x33,0x1E,0x33,0x33,0x1E,0],[0x1E,0x33,0x33,0x3E,0x30,0x18,0x0E,0],[0,0x0C,0x0C,0,0,0x0C,0x0C,0],[0,0x0C,0x0C,0,0,0x0C,0x0C,0x06],
    [0x18,0x0C,0x06,0x03,0x06,0x0C,0x18,0],[0,0,0x3F,0,0x3F,0,0,0],[0x06,0x0C,0x18,0x30,0x18,0x0C,0x06,0],[0x1E,0x33,0x30,0x18,0x0C,0,0x0C,0],
    [0x3E,0x63,0x7B,0x7B,0x7B,0x03,0x1E,0],[0x0C,0x1E,0x33,0x33,0x3F,0x33,0x33,0],[0x3F,0x66,0x66,0x3E,0x66,0x66,0x3F,0],[0x3C,0x66,0x03,0x03,0x03,0x66,0x3C,0],
    [0x1F,0x36,0x66,0x66,0x66,0x36,0x1F,0],[0x7F,0x46,0x16,0x1E,0x16,0x46,0x7F,0],[0x7F,0x46,0x16,0x1E,0x16,0x06,0x0F,0],[0x3C,0x66,0x03,0x03,0x73,0x66,0x7C,0],
    [0x33,0x33,0x33,0x3F,0x33,0x33,0x33,0],[0x1E,0x0C,0x0C,0x0C,0x0C,0x0C,0x1E,0],[0x78,0x30,0x30,0x30,0x33,0x33,0x1E,0],[0x67,0x66,0x36,0x1E,0x36,0x66,0x67,0],
    [0x0F,0x06,0x06,0x06,0x46,0x66,0x7F,0],[0x63,0x77,0x7F,0x7F,0x6B,0x63,0x63,0],[0x63,0x67,0x6F,0x7B,0x73,0x63,0x63,0],[0x1C,0x36,0x63,0x63,0x63,0x36,0x1C,0],
    [0x3F,0x66,0x66,0x3E,0x06,0x06,0x0F,0],[0x1E,0x33,0x33,0x33,0x3B,0x1E,0x38,0],[0x3F,0x66,0x66,0x3E,0x36,0x66,0x67,0],[0x1E,0x33,0x07,0x0E,0x38,0x33,0x1E,0],
    [0x3F,0x2D,0x0C,0x0C,0x0C,0x0C,0x1E,0],[0x33,0x33,0x33,0x33,0x33,0x33,0x3F,0],[0x33,0x33,0x33,0x33,0x33,0x1E,0x0C,0],[0x63,0x63,0x63,0x6B,0x7F,0x77,0x63,0],
    [0x63,0x63,0x36,0x1C,0x1C,0x36,0x63,0],[0x33,0x33,0x33,0x1E,0x0C,0x0C,0x1E,0],[0x7F,0x63,0x31,0x18,0x4C,0x66,0x7F,0],[0x1E,0x06,0x06,0x06,0x06,0x06,0x1E,0],
    [0x03,0x06,0x0C,0x18,0x30,0x60,0x40,0],[0x1E,0x18,0x18,0x18,0x18,0x18,0x1E,0],[0x08,0x1C,0x36,0x63,0,0,0,0],[0,0,0,0,0,0,0,0xFF],
    [0x0C,0x0C,0x18,0,0,0,0,0],[0,0,0x1E,0x30,0x3E,0x33,0x6E,0],[0x07,0x06,0x06,0x3E,0x66,0x66,0x3B,0],[0,0,0x1E,0x33,0x03,0x33,0x1E,0],
    [0x38,0x30,0x30,0x3e,0x33,0x33,0x6E,0],[0,0,0x1E,0x33,0x3f,0x03,0x1E,0],[0x1C,0x36,0x06,0x0f,0x06,0x06,0x0F,0],[0,0,0x6E,0x33,0x33,0x3E,0x30,0x1F],
    [0x07,0x06,0x36,0x6E,0x66,0x66,0x67,0],[0x0C,0,0x0E,0x0C,0x0C,0x0C,0x1E,0],[0x30,0,0x30,0x30,0x30,0x33,0x33,0x1E],[0x07,0x06,0x66,0x36,0x1E,0x36,0x67,0],
    [0x0E,0x0C,0x0C,0x0C,0x0C,0x0C,0x1E,0],[0,0,0x33,0x7F,0x7F,0x6B,0x63,0],[0,0,0x1F,0x33,0x33,0x33,0x33,0],[0,0,0x1E,0x33,0x33,0x33,0x1E,0],
    [0,0,0x3B,0x66,0x66,0x3E,0x06,0x0F],[0,0,0x6E,0x33,0x33,0x3E,0x30,0x78],[0,0,0x3B,0x6E,0x66,0x06,0x0F,0],[0,0,0x3E,0x03,0x1E,0x30,0x1F,0],
    [0x08,0x0C,0x3E,0x0C,0x0C,0x2C,0x18,0],[0,0,0x33,0x33,0x33,0x33,0x6E,0],[0,0,0x33,0x33,0x33,0x1E,0x0C,0],[0,0,0x63,0x6B,0x7F,0x7F,0x36,0],
    [0,0,0x63,0x36,0x1C,0x36,0x63,0],[0,0,0x33,0x33,0x33,0x3E,0x30,0x1F],[0,0,0x3F,0x19,0x0C,0x26,0x3F,0],[0x38,0x0C,0x0C,0x07,0x0C,0x0C,0x38,0],
    [0x18,0x18,0x18,0x00,0x18,0x18,0x18,0],[0x07,0x0C,0x0C,0x38,0x0C,0x0C,0x07,0],[0x6E,0x3B,0,0,0,0,0,0],[0,0x0C,0x1E,0x33,0x33,0x1E,0x0C,0],
];

unsafe fn draw_char(fb:&Fb,x:i32,y:i32,ch:u8,fg:Cor,scale:i32){ let idx=if ch>=32 && ch<=127 { (ch-32) as usize } else {0}; let glyph=FONT8X8[idx]; let mut row=0i32; while row<8 { let bits=glyph[row as usize]; let mut col=0i32; while col<8 { let on=(bits & (0x01<<col))!=0; if on { let mut sy=0i32; while sy<scale { let mut sx=0i32; while sx<scale { fb.put_pixel(x+col*scale+sx,y+row*scale+sy,fg); sx+=1;} sy+=1;} } col+=1;} row+=1; } }
unsafe fn draw_text(fb:&Fb,x:i32,y:i32,s:&str,fg:Cor,scale:i32){ let mut cx=x; for &b in s.as_bytes(){ draw_char(fb,cx,y,b,fg,scale); cx+=8*scale; } }
fn text_w(s:&str, scale:i32)->i32 { (s.as_bytes().len() as i32)*8*scale }

#[inline] unsafe fn inb(port:u16)->u8 { let mut v:u8; core::arch::asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags)); v }

fn poll_mouse(x:&mut i32, y:&mut i32, w:i32, h:i32, buttons:&mut u8) -> bool {
    static mut PKT:[u8;3]=[0;3];
    static mut IDX:u8=0;
    let mut changed=false;
    let mut i=0;
    while i<64 {
        let status=unsafe{inb(0x64)}; if (status&0x01)==0 {break;}
        let data=unsafe{inb(0x60)};
        if (status&0x20)!=0 {
            unsafe {
                let idx=IDX; if idx==0 && (data&0x08)==0 { i+=1; continue; }
                PKT[idx as usize]=data; IDX=idx+1;
                if IDX>=3 { IDX=0; let b0=PKT[0]; let b1=PKT[1]; let b2=PKT[2];
                    if (b0 & 0xC0)==0 {
                        let dx = if (b0&0x10)!=0 { (b1 as i16 as i32) | (-256i32) } else { b1 as i32 };
                        let dy = if (b0&0x20)!=0 { (b2 as i16 as i32) | (-256i32) } else { b2 as i32 };
                        *x = (*x + dx*2).clamp(0, w-1);
                        *y = (*y - dy*2).clamp(0, h-1);
                        *buttons = b0 & 0x07;
                        changed=true;
                    }
                }
            }
        } else {
            // tecla
            if data == 0x01 { return true; } // ESC fecha
        }
        i+=1;
    }
    // retorna true apenas para ESC? não, usamos retorno especial via Option seria melhor; mas simples:
    // vamos sinalizar ESC por botão especial? melhor checar fora.
    let _ = changed;
    false
}

fn poll_input(x:&mut i32,y:&mut i32,w:i32,h:i32,buttons:&mut u8) -> (bool,bool,bool) {
    // (changed, esc, nova_janela)
    static mut PKT:[u8;3]=[0;3];
    static mut IDX:u8=0;
    let mut changed=false;
    let mut esc=false;
    let mut nova=false;
    let mut i=0;
    while i<128 {
        let status=unsafe{inb(0x64)}; if (status&0x01)==0 {break;}
        let data=unsafe{inb(0x60)};
        if (status&0x20)!=0 {
            unsafe {
                let idx=IDX; if idx==0 && (data&0x08)==0 { i+=1; continue; }
                PKT[idx as usize]=data; IDX=idx+1;
                if IDX>=3 { IDX=0; let b0=PKT[0]; let b1=PKT[1]; let b2=PKT[2];
                    if (b0 & 0xC0)==0 {
                        let dx = if (b0&0x10)!=0 { (b1 as i16 as i32) | (-256i32) } else { b1 as i32 };
                        let dy = if (b0&0x20)!=0 { (b2 as i16 as i32) | (-256i32) } else { b2 as i32 };
                        *x = (*x + dx*2).clamp(0, w-1);
                        *y = (*y - dy*2).clamp(0, h-1);
                        *buttons = b0 & 0x07;
                        changed=true;
                    }
                }
            }
        } else {
            if data == 0x01 { esc=true; }
            if data == 0x31 { nova=true; } // N
        }
        i+=1;
    }
    (changed, esc, nova)
}

unsafe fn draw_cursor(fb:&Fb, x:i32,y:i32){
    let mut dy=0i32; while dy<12 { let w = if dy < 8 { dy+1 } else { 12-dy }; let mut dx=0i32; while dx<w { fb.put_pixel(x+dx,y+dy,Cor::rgb(255,255,255)); dx+=1;} dy+=1; }
    let mut dy=0i32; while dy<12 { let w = if dy < 8 { dy+1 } else { 12-dy }; fb.put_pixel(x+w, y+dy, Cor::rgb(0,0,0)); dy+=1; }
    fb.put_pixel(x,y+12,Cor::rgb(0,0,0));
}

fn ler_relogio() -> (u8,u8,u8,u8,u8,u16) {
    if let Ok(t) = uefi::runtime::get_time() {
        return (t.hour(), t.minute(), t.second(), t.day(), t.month(), t.year());
    }
    (0,0,0,0,0,0)
}
fn fmt2(buf:&mut [u8], v:u8) -> usize { buf[0]=b'0'+(v/10)%10; buf[1]=b'0'+(v%10); 2 }
fn fmt4(buf:&mut [u8], v:u16) -> usize { buf[0]=b'0'+((v/1000)%10) as u8; buf[1]=b'0'+((v/100)%10) as u8; buf[2]=b'0'+((v/10)%10) as u8; buf[3]=b'0'+(v%10) as u8; 4 }
fn fmt_hms(out:&mut [u8;16], h:u8,m:u8,s:u8) -> usize { let mut n=0; n+=fmt2(&mut out[n..],h); out[n]=b':'; n+=1; n+=fmt2(&mut out[n..],m); out[n]=b':'; n+=1; n+=fmt2(&mut out[n..],s); n }
fn fmt_dmy(out:&mut [u8;16], d:u8,m:u8,y:u16) -> usize { let mut n=0; n+=fmt2(&mut out[n..],d); out[n]=b'/'; n+=1; n+=fmt2(&mut out[n..],m); out[n]=b'/'; n+=1; n+=fmt4(&mut out[n..],y); n }


unsafe fn blit_rect_to_real(real:&Fb, src:&[u8], x:i32,y:i32,w:i32,h:i32) {
    let x0=x.max(0); let y0=y.max(0); let x1=(x+w).min(real.w as i32); let y1=(y+h).min(real.h as i32);
    if x0>=x1||y0>=y1 { return; }
    let mut yy=y0; while yy<y1 {
        let row_off = ((yy as u32 * real.stride) as usize) * (real.bpp as usize);
        let x_off = (x0 as usize) * (real.bpp as usize);
        let bytes = ((x1-x0) as usize) * (real.bpp as usize);
        let src_off = row_off + x_off;
        let dst = real.base.add(src_off);
        if src_off + bytes <= src.len() && src_off + bytes <= real.size {
            core::ptr::copy_nonoverlapping(src.as_ptr().add(src_off), dst, bytes);
        }
        yy+=1;
    }
}
unsafe fn draw_cursor_direct(real:&Fb, x:i32,y:i32){
    let mut dy=0i32; while dy<12 { let w = if dy < 8 { dy+1 } else { 12-dy }; let mut dx=0i32; while dx<w { 
        let px=x+dx; let py=y+dy; if px>=0&&py>=0&&(px as u32)<real.w&&(py as u32)<real.h {
            let off=((py as u32*real.stride+px as u32)*real.bpp) as usize; if off+4<=real.size { let ptr=real.base.add(off); let packed = if real.formato==1 { (255u32<<16)|(255u32<<8)|255u32 } else { 255u32|(255u32<<8)|(255u32<<16) }; core::ptr::write_volatile(ptr as *mut u32, packed); }
        }
        dx+=1;} dy+=1; }
    let mut dy=0i32; while dy<12 { let w = if dy < 8 { dy+1 } else { 12-dy }; let px=x+w; let py=y+dy; if px>=0&&py>=0&&(px as u32)<real.w&&(py as u32)<real.h { let off=((py as u32*real.stride+px as u32)*real.bpp) as usize; if off+4<=real.size { core::ptr::write_volatile(real.base.add(off) as *mut u32, 0u32); } } dy+=1; }
}

unsafe fn draw_icon_scaled(fb:&Fb, icon_ptr:u64, icon_len:u32, iw:u32, ih:u32, x:i32, y:i32, target:i32) {
    if icon_ptr == 0 || iw == 0 || ih == 0 { return; }
    let pixels = core::slice::from_raw_parts(icon_ptr as *const u8, icon_len as usize);
    let target = target.max(1);
    // escala para caber no alvo (reduz ou amplia, nearest-neighbor)
    let mut dw = iw as i32;
    let mut dh = ih as i32;
    // ajusta proporcionalmente para caber em target x target
    if dw > target || dh > target {
        if dw >= dh { dh = (dh * target) / dw; dw = target; } else { dw = (dw * target) / dh; dh = target; }
    } else {
        let mut scale = 1i32;
        while ((iw as i32) * (scale+1)) <= target && ((ih as i32) * (scale+1)) <= target { scale += 1; }
        dw = (iw as i32) * scale; dh = (ih as i32) * scale;
    }
    let ox = x + (target - dw)/2;
    let oy = y + (target - dh)/2;
    let mut dy=0i32; while dy<dh {
        let sy = ((dy as u32) * ih / (dh as u32)).min(ih-1);
        let mut dxp=0i32; while dxp<dw {
            let sx = ((dxp as u32) * iw / (dw as u32)).min(iw-1);
            let i=((sy*iw+sx)*4) as usize;
            if i+3 < pixels.len() {
                let a=pixels[i+3];
                if a>10 {
                    let sr=pixels[i] as u32; let sg=pixels[i+1] as u32; let sb=pixels[i+2] as u32; let a32=a as u32;
                    let px=ox+dxp; let py=oy+dy;
                    if px>=0 && py>=0 && (px as u32)<fb.w && (py as u32)<fb.h {
                        let off=((py as u32*fb.stride + px as u32)*fb.bpp) as usize;
                        let ptr=fb.base.add(off);
                        if fb.bpp==4 {
                            let dv=core::ptr::read_volatile(ptr as *const u32);
                            let (dr,dg,db)= if fb.formato==1 { (((dv>>16)&0xFF) as u32, ((dv>>8)&0xFF) as u32, (dv&0xFF) as u32) } else { ((dv&0xFF) as u32, ((dv>>8)&0xFF) as u32, ((dv>>16)&0xFF) as u32) };
                            let rr=((sr*a32 + dr*(255-a32))/255) as u32; let gg=((sg*a32 + dg*(255-a32))/255) as u32; let bb=((sb*a32 + db*(255-a32))/255) as u32;
                            let packed = if fb.formato==1 { bb|(gg<<8)|(rr<<16) } else { rr|(gg<<8)|(bb<<16) };
                            core::ptr::write_volatile(ptr as *mut u32, packed);
                        }
                    }
                }
            }
            dxp+=1;
        }
        dy+=1;
    }
}

#[repr(C)] #[derive(Clone, Copy)]
struct ImgInfo { magic:u32, largura:u32, altura:u32, pixels_ptr:u64, pixels_len:u32, reserved:u32 }
#[repr(C)] #[derive(Clone, Copy)]
struct LogoInfo { magic:u32, versao:u32, inicializada:u32, imagens_carregadas:u32, largura:u32, altura:u32, formato_rgba:u32, frames:u32, cache_itens:u32, ultima_operacao:u32, pixels_ptr:u64, pixels_len:u32, reserved:u32 }

#[entry]
fn main() -> Status {
    let handoff = unsafe { core::ptr::read_volatile(VIDEO_MAILBOX_ADDR as *const VideoHandoff) };
    if !handoff.valido() { return Status::SUCCESS; }
    let real = Fb::from_handoff(handoff);
    let mut scene = alloc::vec![0u8; real.size];
    let mut bg = alloc::vec![0u8; real.size];
    let fb = Fb::from_buf(&mut scene, real.w, real.h, real.stride, real.bpp, real.formato);

    // posição do mouse compartilhada (não volta pro centro ao abrir app)
    #[repr(C)] #[derive(Clone,Copy)]
    struct MousePos { magic:u32, x:i32, y:i32, buttons:u8, _pad:u8, _pad2:u16 }
    const MOUSE_POS_MAGIC:u32 = 0x4D50_4F53; // MPOS
    let mut mx = (real.w/2) as i32;
    let mut my = (real.h/2) as i32;
    let mut buttons: u8 = 0;
    let mut prev_buttons: u8 = 0;
    unsafe {
        let p = core::ptr::read_volatile(0x0020_F000 as *const MousePos);
        if p.magic == MOUSE_POS_MAGIC { mx = p.x.clamp(0,(real.w as i32)-1); my = p.y.clamp(0,(real.h as i32)-1); }
    }
    let mut tema_claro = false;
    let mut info_ativada = true;

    // janelas (padrão reutilizável) - suporta mais de uma aberta
    #[derive(Clone, Copy)]
    struct Instancia { win: JanelaPadrao }
    fn nova_instancia(offset:i32, real_w:u32, real_h:u32) -> Instancia {
        let ww0 = ((real_w as i32) - 120).max(420).min(760);
        let wh0 = ((real_h as i32) - 140).max(300).min(360);
        let wx0 = (((real_w as i32) - ww0)/2 + offset).clamp(8, (real_w as i32)-120);
        let wy0 = (((real_h as i32) - wh0)/2 + 10 + offset).clamp(44, (real_h as i32)-120);
        Instancia { win: JanelaPadrao::nova(wx0,wy0,ww0,wh0) }
    }
    let mut wins: [Option<Instancia>; 4] = [None,None,None,None];
    wins[0] = Some(nova_instancia(0, real.w, real.h));
    let mut z_order: [usize;4] = [0,1,2,3]; // último = topo

    // cache de fundo (igual aos 3 segundos do usr.esp: preto + logo centralizada 1:1)
    for b in bg.iter_mut() { *b = 0; }
    let bgfb = Fb::from_buf(&mut bg, real.w, real.h, real.stride, real.bpp, real.formato);
    unsafe {
        let il = core::ptr::read_volatile(0x0020_C000 as *const LogoInfo);
        if il.magic == 0x494C_3031 && il.pixels_ptr != 0 && il.largura>0 && il.altura>0 {
            let pixels = core::slice::from_raw_parts(il.pixels_ptr as *const u8, il.pixels_len as usize);
            let dx=((real.w as i32)-(il.largura as i32))/2;
            let dy=((real.h as i32)-(il.altura as i32))/2;
            let mut y=0u32; while y<il.altura { let sy=dy + y as i32; if sy>=0 && (sy as u32)<real.h { let mut x=0u32; while x<il.largura { let sx=dx + x as i32; if sx>=0 && (sx as u32)<real.w { let i=((y*il.largura+x)*4) as usize; if i+3 < pixels.len() { let a=pixels[i+3] as u32; let r=((pixels[i] as u32*a)/255) as u8; let g=((pixels[i+1] as u32*a)/255) as u8; let b=((pixels[i+2] as u32*a)/255) as u8; bgfb.put_pixel(sx,sy,Cor::rgb(r,g,b)); } } x+=1; } } y+=1; }
        }
        // ícone desktop (continua aparecendo) - ícone embutido no próprio .app
        let label = "Configuracoes"; let label_w=(label.as_bytes().len() as i32)*8; let area_x=24i32; let area_y=56i32; let area_w=label_w.max(48);
        let bytes = ICON_BLOB;
        if bytes.len() >= 28 && &bytes[0..16] == b"RAPPICON48RGBA\0\0" {
            let iw = u32::from_le_bytes([bytes[16],bytes[17],bytes[18],bytes[19]]);
            let ih = u32::from_le_bytes([bytes[20],bytes[21],bytes[22],bytes[23]]);
            let len = u32::from_le_bytes([bytes[24],bytes[25],bytes[26],bytes[27]]) as usize;
            if 28+len <= bytes.len() {
                draw_icon_scaled(&bgfb, bytes.as_ptr().add(28) as u64, len as u32, iw, ih, area_x + (area_w-48)/2, area_y, 48);
            }
        }
        let lx = area_x + (area_w - label_w)/2;
        draw_text(&bgfb, lx, area_y+52, label, Cor::rgb(255,235,235), 1);
    }

    let mut last_sec: u8 = 255;
    let mut dirty = true;
    let mut notif_msg: &str = "";
    let mut notif_frames: i32 = 0;
    let mut frame: u32 = 0;
    loop {
        // polling de entrada várias vezes (prioriza resposta do mouse/clique)
        let mut changed_in=false; let mut esc=false;
        for _ in 0..8 {
            let (c,e,_n)=poll_input(&mut mx,&mut my,real.w as i32,real.h as i32,&mut buttons);
            if c { changed_in=true; }
            if e { esc=true; }
        }
        if esc { break; }
        let click = (buttons & 1) != 0 && (prev_buttons & 1) == 0;
        let released = (buttons & 1) == 0 && (prev_buttons & 1) != 0;
        let down = (buttons & 1) != 0;

        // nova janela sempre pela área de trabalho (clique no ícone do desktop)
        let click_desktop_icon = click && mx>=24 && mx<24+104 && my>=56 && my<56+72;
        let mut click_on_window = false;
        for zi in (0..4).rev() {
            let idx=z_order[zi];
            if let Some(w)=wins[idx] { if !w.win.minimizada { let wx=w.win.x; let wy=w.win.y; let ww=w.win.w; let wh=w.win.h; if mx>=wx && mx<wx+ww && my>=wy && my<wy+wh { click_on_window=true; break; } } }
        }
        if click_desktop_icon && !click_on_window {
            let mut slot = None;
            for i in 0..4 { if wins[i].is_none() { slot = Some(i); break; } }
            if let Some(i) = slot {
                let off = (i as i32) * 28;
                wins[i] = Some(nova_instancia(off, real.w, real.h));
                let mut pos=0; while pos<4 { if z_order[pos]==i { for k in pos..3 { z_order[k]=z_order[k+1]; } z_order[3]=i; break; } pos+=1; }
                dirty=true;
            } else {
                notif_msg = MSG_MAX_JANELAS;
                notif_frames = 120; // ~2s
                dirty = true;
            }
        }
        // clique no ícone na barra (quadrado por janela): abre/restaura se fechado, minimiza se aberto (padrão)
        if click && my>=4 && my<=32 {
            let mut slot_i = 0i32;
            let mut wi = 0usize;
            let mut clicked_idx: Option<usize> = None;
            while wi < 4 {
                if wins[wi].is_some() {
                    let ix = 8 + slot_i * 30;
                    if mx>=ix && mx<ix+26 { clicked_idx = Some(wi); break; }
                    slot_i += 1;
                }
                wi += 1;
            }
            if let Some(idx) = clicked_idx {
                if let Some(ref mut w) = wins[idx] {
                    if w.win.minimizada {
                        w.win.minimizada=false;
                        let mut pos=0; while pos<4 { if z_order[pos]==idx { for k in pos..3 { z_order[k]=z_order[k+1]; } z_order[3]=idx; break; } pos+=1; }
                    } else {
                        // se já está no topo e visível, minimiza; se não, traz para frente
                        let top = z_order[3];
                        if top == idx { w.win.minimizada = true; }
                        else { let mut pos=0; while pos<4 { if z_order[pos]==idx { for k in pos..3 { z_order[k]=z_order[k+1]; } z_order[3]=idx; break; } pos+=1; } }
                    }
                    dirty=true;
                }
            }
        }

        // processa janela do topo primeiro para clique
        if click && ! (mx>=8 && mx<=40 && my>=4 && my<=32) {
            let mut handled = false;
            for zi in (0..4).rev() {
                let idx = z_order[zi];
                let Some(w) = wins[idx] else { continue; };
                if w.win.minimizada { continue; }
                let wx=w.win.x; let wy=w.win.y; let ww=w.win.w; let wh=w.win.h;
                if mx>=wx && mx<wx+ww && my>=wy && my<wy+wh {
                    // traz para topo
                    let mut pos=0; while pos<4 { if z_order[pos]==idx { for k in pos..3 { z_order[k]=z_order[k+1]; } z_order[3]=idx; break; } pos+=1; }
                    handled = true;
                    break;
                }
            }
            let _ = handled;
        }

        // aplica input na janela do topo
        let top = z_order[3];
        let mut close_app = false;
        let mut any_open = false;
        if let Some(mut w) = wins[top] {
            let acao = w.win.processar_mouse(mx,my,down,click,released,real.w as i32, real.h as i32, 36);
            if acao.mudou { dirty=true; }
            if acao.fechar {
                wins[top] = None;
                dirty=true;
            } else {
                // (sem controles extras; apenas informações do sistema)
                wins[top] = Some(w);
            }
        }
        // se não há nenhuma janela, sai do app
        for i in 0..4 { if wins[i].is_some() { any_open = true; break; } }
        if !any_open { break; }
        let _ = close_app;

        let (_,_,sec,_,_,_) = ler_relogio();
        let time_changed = sec != last_sec; if time_changed { last_sec = sec; }

        let mouse_moved = changed_in;
        let full_redraw = dirty || time_changed || click || released;
        if full_redraw {
            dirty = false;
            scene.copy_from_slice(&bg);
            unsafe {
                // barra de tarefas
                let thb=36i32;
                fb.fill_rect(0,0,real.w as i32, thb, Cor::rgb(35,12,14));
                fb.fill_rect(0,thb-1,real.w as i32,1,Cor::rgb(140,60,60));
                let (hh,mm,ss,dd,mo,yy) = ler_relogio();
                let mut clock=[0u8;16]; let mut cal=[0u8;16];
                let n1=fmt_hms(&mut clock,hh,mm,ss); let n2=fmt_dmy(&mut cal,dd,mo,yy);
                let clock_s=core::str::from_utf8(&clock[..n1]).unwrap_or("00:00:00");
                let cal_s=core::str::from_utf8(&cal[..n2]).unwrap_or("00/00/0000");
                let tray_w=170i32; let trx=(real.w as i32)-tray_w-6;
                fb.fill_rect(trx,4,tray_w,28,Cor::rgb(50,18,20));
                fb.rect(trx,4,tray_w,28,Cor::rgb(140,60,60));
                draw_text(&fb, trx+8, 8, cal_s, Cor::rgb(235,210,210), 1);
                draw_text(&fb, trx+8, 19, clock_s, Cor::rgb(255,170,150), 1);
                // ícones na barra: um quadrado por janela aberta (padrão)
                let bytes = ICON_BLOB;
                let mut slot_i = 0i32;
                let mut wi = 0usize;
                while wi < 4 {
                    if let Some(w) = wins[wi] {
                        let ix = 8 + slot_i * 30;
                        let iy = 5i32;
                        let sw = 26i32; let sh = 26i32;
                        let bgc = if w.win.minimizada { Cor::rgb(60,20,22) } else { Cor::rgb(95,35,35) };
                        fb.fill_rect(ix,iy,sw,sh,bgc);
                        fb.rect(ix,iy,sw,sh,Cor::rgb(200,120,110));
                        if bytes.len() >= 28 && &bytes[0..16] == b"RAPPICON48RGBA\0\0" {
                            let iw = u32::from_le_bytes([bytes[16],bytes[17],bytes[18],bytes[19]]);
                            let ih = u32::from_le_bytes([bytes[20],bytes[21],bytes[22],bytes[23]]);
                            let len = u32::from_le_bytes([bytes[24],bytes[25],bytes[26],bytes[27]]) as usize;
                            if 28+len <= bytes.len() { draw_icon_scaled(&fb, bytes.as_ptr().add(28) as u64, len as u32, iw, ih, ix+3, iy+3, 20); }
                        } else { fb.fill_rect(ix+3,iy+3,20,20,Cor::rgb(120,35,35)); }
                        slot_i += 1;
                    }
                    wi += 1;
                }

                // desenha janelas em ordem z
                let mut zi=0usize; while zi<4 {
                    let idx = z_order[zi];
                    if let Some(w) = wins[idx] {
                        if !w.win.minimizada {
                            let wx=w.win.x; let wy=w.win.y; let ww=w.win.w; let wh=w.win.h;
                            fb.fill_rect(wx,wy,ww,wh, Cor::rgb(55,20,22));
                            fb.rect(wx,wy,ww,wh,Cor::rgb(200,90,80));
                            fb.fill_rect(wx+1,wy+1,ww-2,34,Cor::rgb(120,35,35));
                            draw_text(&fb, wx+14, wy+12, "Configuracoes", Cor::rgb(255,245,245), 2);
                            let (min_x,max_x,close_x,btn_y,btn_w,btn_h,_) = w.win.btn_layout();
                            fb.fill_rect(min_x,btn_y,btn_w,btn_h,Cor::rgb(90,35,35));
                            fb.rect(min_x,btn_y,btn_w,btn_h,Cor::rgb(255,180,170));
                            draw_text(&fb,min_x+10,btn_y+7,"_",Cor::rgb(255,255,255),1);
                            fb.fill_rect(max_x,btn_y,btn_w,btn_h,Cor::rgb(90,35,35));
                            fb.rect(max_x,btn_y,btn_w,btn_h,Cor::rgb(255,180,170));
                            if w.win.maximizada { draw_text(&fb,max_x+8,btn_y+7,"=",Cor::rgb(255,255,255),1); }
                            else { draw_text(&fb,max_x+9,btn_y+7,"O",Cor::rgb(255,255,255),1); }
                            fb.fill_rect(close_x,btn_y,btn_w,btn_h,Cor::rgb(170,55,45));
                            fb.rect(close_x,btn_y,btn_w,btn_h,Cor::rgb(255,180,170));
                            draw_text(&fb,close_x+10,btn_y+7,"X",Cor::rgb(255,255,255),1);

                            let muted = Cor::rgb(210,170,170);
                            let texto = "Sistema: RustOS Beta v0.2 mai9";
                            // ajusta escala/tamanho ao redimensionar (padrão: conteúdo se adapta à janela)
                            let mut escala = 2i32;
                            let maxw = (ww - 32).max(40);
                            let mut textw = (texto.len() as i32) * 8 * escala;
                            if textw > maxw { escala = 1; textw = (texto.len() as i32) * 8 * escala; }
                            let tx = wx + 16 + ((maxw - textw).max(0) / 2);
                            let ty = wy + 36 + ((wh - 52).max(20) / 2);
                            // desenha só se couber na área interna da janela
                            if ty + 8*escala <= wy + wh - 10 {
                                // clip simples: desenhar caractere a caractere respeitando limites
                                let mut cx = tx;
                                for b in texto.bytes() {
                                    if cx + 8*escala <= wx + ww - 8 && cx >= wx + 8 && ty >= wy + 36 && ty + 8*escala <= wy + wh - 8 {
                                        let mut buf=[0u8;1]; buf[0]=b;
                                        if let Ok(ch)=core::str::from_utf8(&buf) { draw_text(&fb, cx, ty, ch, muted, escala); }
                                    }
                                    cx += 8*escala;
                                }
                            }
                            if !w.win.maximizada {
                                let gx=wx+ww-18; let gy=wy+wh-18;
                                fb.fill_rect(gx,gy,18,18,Cor::rgb(90,35,35));
                                for k in 0..4 { let o=k*4; draw_text(&fb, gx+3+o, gy+6+o, ".", Cor::rgb(255,190,180), 1); }
                            }
                        }
                    }
                    zi+=1;
                }

                // notificação
                if notif_frames > 0 && !notif_msg.is_empty() {
                    let nw=260i32; let nh=34i32;
                    let nx=((real.w as i32)-nw)/2; let ny=46i32;
                    fb.fill_rect(nx,ny,nw,nh,Cor::rgb(55,20,22));
                    fb.rect(nx,ny,nw,nh,Cor::rgb(210,100,90));
                    draw_text(&fb, nx+12, ny+13, notif_msg, Cor::rgb(255,235,235), 1);
                }

                real.blit_from(&scene);
                draw_cursor_direct(&real, mx, my);
                LAST_MX = mx; LAST_MY = my; HAS_CURSOR = true;
            }
        } else if mouse_moved {
            unsafe {
                if HAS_CURSOR { blit_rect_to_real(&real, &scene, LAST_MX, LAST_MY, 16, 16); }
                draw_cursor_direct(&real, mx, my);
                LAST_MX = mx; LAST_MY = my; HAS_CURSOR = true;
            }
        }
        if notif_frames > 0 { notif_frames -= 1; if notif_frames == 0 { dirty=true; } }
        prev_buttons = buttons;
        frame = frame.wrapping_add(1);
        unsafe { core::ptr::write_volatile(0x0020_F000 as *mut MousePos, MousePos { magic:MOUSE_POS_MAGIC, x:mx, y:my, buttons, _pad:0, _pad2:0 }); }
        // stall curto para não travar input
        boot::stall(core::time::Duration::from_millis(4));
    }
    Status::SUCCESS
}
