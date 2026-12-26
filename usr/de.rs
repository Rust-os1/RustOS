//! Desktop Environment (DE) do RustOS - embutido no usr.esp (mesmo binário).
//!
//! Responsabilidades:
//! 1. Inicialização do ambiente de trabalho.
//! 2. Gerenciamento da área de trabalho.
//! 3. Exibição do papel de parede.
//! 4. Gerenciamento de ícones da área de trabalho (nenhum por enquanto).
//! 5. Gerenciamento de atalhos.
//! 6. Gerenciamento da barra de tarefas.
//! 7. Gerenciamento do menu iniciar.
//! 8. Gerenciamento da bandeja do sistema.
//! 9. Exibição de relógio e calendário.
//! 10. Gerenciamento de notificações visuais.
//! 13. Gerenciamento de sessões gráficas.
//! 14. Gerenciamento de aparência do ambiente.
//! 15. Integração com o Window Manager.
//! 16. Integração com o Input Manager.
//! 17. Integração com o Event Manager.
//! 18. Integração com o UI Framework.
//! 19. Gerenciamento de atalhos globais.
//! 20. Inicialização dos componentes visuais do desktop.

use crate::video;
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone, Copy)]
pub struct Cor { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }
impl Cor {
    pub const fn rgba(r:u8,g:u8,b:u8,a:u8)->Self{Self{r,g,b,a}}
    pub const fn rgb(r:u8,g:u8,b:u8)->Self{Self::rgba(r,g,b,255)}
}

#[derive(Clone, Copy)]
struct Fb {
    base: *mut u8,
    size: usize,
    w: u32,
    h: u32,
    stride: u32,
    bpp: u32,
    formato: u32, // 0=RGB,1=BGR
}

impl Fb {
    fn from_handoff(h: video::VideoHandoff) -> Self {
        Self { base: h.fb_base as *mut u8, size: h.fb_size as usize, w: h.largura, h: h.altura, stride: h.stride_pixels, bpp: h.bytes_por_pixel, formato: h.formato }
    }
    fn from_backbuffer(buf: &mut [u8], w:u32, h:u32, stride:u32, bpp:u32, formato:u32) -> Self {
        Self { base: buf.as_mut_ptr(), size: buf.len(), w, h, stride, bpp, formato }
    }
    #[inline]
    unsafe fn put_pixel(&self, x:i32, y:i32, c:Cor) {
        if x < 0 || y < 0 { return; }
        let (x,y) = (x as u32, y as u32);
        if x >= self.w || y >= self.h { return; }
        let off = ((y * self.stride + x) * self.bpp) as usize;
        if off + (self.bpp as usize) > self.size { return; }
        let ptr = unsafe { self.base.add(off) };
        let (r,g,b) = (c.r as u32, c.g as u32, c.b as u32);
        if self.bpp == 4 {
            let packed = if self.formato == 1 { b | (g<<8) | (r<<16) } else { r | (g<<8) | (b<<16) };
            unsafe { core::ptr::write_volatile(ptr as *mut u32, packed); }
        } else if self.bpp == 3 {
            let (c0,c1,c2) = if self.formato == 1 { (b as u8, g as u8, r as u8) } else { (r as u8, g as u8, b as u8) };
            unsafe {
                core::ptr::write_volatile(ptr, c0);
                core::ptr::write_volatile(ptr.add(1), c1);
                core::ptr::write_volatile(ptr.add(2), c2);
            }
        }
    }
    #[inline]
    unsafe fn get_pixel(&self, x:u32, y:u32) -> Cor {
        if x >= self.w || y >= self.h { return Cor::rgb(0,0,0); }
        let off = ((y * self.stride + x) * self.bpp) as usize;
        if off + (self.bpp as usize) > self.size { return Cor::rgb(0,0,0); }
        let ptr = unsafe { self.base.add(off) };
        if self.bpp == 4 {
            let v = unsafe { core::ptr::read_volatile(ptr as *const u32) };
            if self.formato == 1 { Cor::rgb(((v>>16)&0xFF) as u8, ((v>>8)&0xFF) as u8, (v&0xFF) as u8) }
            else { Cor::rgb((v&0xFF) as u8, ((v>>8)&0xFF) as u8, ((v>>16)&0xFF) as u8) }
        } else if self.bpp == 3 {
            let c0 = unsafe { core::ptr::read_volatile(ptr) } as u32;
            let c1 = unsafe { core::ptr::read_volatile(ptr.add(1)) } as u32;
            let c2 = unsafe { core::ptr::read_volatile(ptr.add(2)) } as u32;
            if self.formato == 1 { Cor::rgb(c2 as u8, c1 as u8, c0 as u8) } else { Cor::rgb(c0 as u8, c1 as u8, c2 as u8) }
        } else { Cor::rgb(0,0,0) }
    }
    unsafe fn fill_rect(&self, x:i32,y:i32,w:i32,h:i32,c:Cor) {
        let x0 = x.max(0); let y0 = y.max(0);
        let x1 = (x+w).min(self.w as i32); let y1 = (y+h).min(self.h as i32);
        if x0>=x1 || y0>=y1 { return; }
        // preenchimento por linha (mais rápido que put_pixel por pixel no backbuffer)
        let mut yy=y0; while yy<y1 {
            let mut xx=x0; while xx<x1 { self.put_pixel(xx,yy,c); xx+=1; }
            yy+=1;
        }
    }
    unsafe fn rect(&self, x:i32,y:i32,w:i32,h:i32,c:Cor) {
        let mut i=0; while i<w { self.put_pixel(x+i,y,c); self.put_pixel(x+i,y+h-1,c); i+=1; }
        let mut j=0; while j<h { self.put_pixel(x,y+j,c); self.put_pixel(x+w-1,y+j,c); j+=1; }
    }
    unsafe fn hline(&self,x:i32,y:i32,w:i32,c:Cor){ let mut i=0; while i<w { self.put_pixel(x+i,y,c); i+=1; } }

    unsafe fn blit_from(&self, src:&[u8]) {
        // copia backbuffer para framebuffer real (uma passada só -> sem flicker)
        let n = core::cmp::min(self.size, src.len());
        unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), self.base, n); }
    }
    unsafe fn copy_from(&self, src:&[u8]) {
        let n = core::cmp::min(self.size, src.len());
        unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), self.base, n); }
    }
}

fn blend(dst: Cor, src: Cor) -> Cor {
    let a = src.a as u32;
    let inv = 255 - a;
    Cor::rgb(((src.r as u32 * a + dst.r as u32 * inv)/255) as u8,
             ((src.g as u32 * a + dst.g as u32 * inv)/255) as u8,
             ((src.b as u32 * a + dst.b as u32 * inv)/255) as u8)
}
// Fonte bitmap 8x8 básica (ASCII 32..126) - compacta para UI do DE.
static FONT8X8: [[u8;8];96] = {
    // Generated minimal glyphs for needed chars; we'll index by (ch-32)
    // We'll define inline as a const block via a function-like macro isn't possible; use literal.
    [
        [0,0,0,0,0,0,0,0], // space
        [0x18,0x3C,0x3C,0x18,0x18,0x00,0x18,0], // !
        [0x36,0x36,0x00,0,0,0,0,0], // "
        [0x36,0x7F,0x36,0x36,0x7F,0x36,0,0], // #
        [0x0C,0x3E,0x03,0x1E,0x30,0x1F,0x0C,0], // $
        [0,0x63,0x33,0x18,0x0C,0x66,0x63,0], // %
        [0x1C,0x36,0x1C,0x6E,0x3B,0x33,0x6E,0], // &
        [0x06,0x06,0x03,0,0,0,0,0], // '
        [0x18,0x0C,0x06,0x06,0x06,0x0C,0x18,0], // (
        [0x06,0x0C,0x18,0x18,0x18,0x0C,0x06,0], // )
        [0,0x66,0x3C,0xFF,0x3C,0x66,0,0], // *
        [0,0x0C,0x0C,0x3F,0x0C,0x0C,0,0], // +
        [0,0,0,0,0,0x0C,0x0C,0x06], // ,
        [0,0,0,0x3F,0,0,0,0], // -
        [0,0,0,0,0,0x0C,0x0C,0], // .
        [0x60,0x30,0x18,0x0C,0x06,0x03,0x01,0], // /
        [0x3E,0x63,0x73,0x7B,0x6F,0x67,0x3E,0], // 0
        [0x0C,0x0E,0x0C,0x0C,0x0C,0x0C,0x3F,0], // 1
        [0x1E,0x33,0x30,0x1C,0x06,0x33,0x3F,0], // 2
        [0x1E,0x33,0x30,0x1C,0x30,0x33,0x1E,0], // 3
        [0x38,0x3C,0x36,0x33,0x7F,0x30,0x78,0], // 4
        [0x3F,0x03,0x1F,0x30,0x30,0x33,0x1E,0], // 5
        [0x1C,0x06,0x03,0x1F,0x33,0x33,0x1E,0], // 6
        [0x3F,0x33,0x30,0x18,0x0C,0x0C,0x0C,0], // 7
        [0x1E,0x33,0x33,0x1E,0x33,0x33,0x1E,0], // 8
        [0x1E,0x33,0x33,0x3E,0x30,0x18,0x0E,0], // 9
        [0,0x0C,0x0C,0,0,0x0C,0x0C,0], // :
        [0,0x0C,0x0C,0,0,0x0C,0x0C,0x06], // ;
        [0x18,0x0C,0x06,0x03,0x06,0x0C,0x18,0], // <
        [0,0,0x3F,0,0x3F,0,0,0], // =
        [0x06,0x0C,0x18,0x30,0x18,0x0C,0x06,0], // >
        [0x1E,0x33,0x30,0x18,0x0C,0,0x0C,0], // ?
        [0x3E,0x63,0x7B,0x7B,0x7B,0x03,0x1E,0], // @
        [0x0C,0x1E,0x33,0x33,0x3F,0x33,0x33,0], // A
        [0x3F,0x66,0x66,0x3E,0x66,0x66,0x3F,0], // B
        [0x3C,0x66,0x03,0x03,0x03,0x66,0x3C,0], // C
        [0x1F,0x36,0x66,0x66,0x66,0x36,0x1F,0], // D
        [0x7F,0x46,0x16,0x1E,0x16,0x46,0x7F,0], // E
        [0x7F,0x46,0x16,0x1E,0x16,0x06,0x0F,0], // F
        [0x3C,0x66,0x03,0x03,0x73,0x66,0x7C,0], // G
        [0x33,0x33,0x33,0x3F,0x33,0x33,0x33,0], // H
        [0x1E,0x0C,0x0C,0x0C,0x0C,0x0C,0x1E,0], // I
        [0x78,0x30,0x30,0x30,0x33,0x33,0x1E,0], // J
        [0x67,0x66,0x36,0x1E,0x36,0x66,0x67,0], // K
        [0x0F,0x06,0x06,0x06,0x46,0x66,0x7F,0], // L
        [0x63,0x77,0x7F,0x7F,0x6B,0x63,0x63,0], // M
        [0x63,0x67,0x6F,0x7B,0x73,0x63,0x63,0], // N
        [0x1C,0x36,0x63,0x63,0x63,0x36,0x1C,0], // O
        [0x3F,0x66,0x66,0x3E,0x06,0x06,0x0F,0], // P
        [0x1E,0x33,0x33,0x33,0x3B,0x1E,0x38,0], // Q
        [0x3F,0x66,0x66,0x3E,0x36,0x66,0x67,0], // R
        [0x1E,0x33,0x07,0x0E,0x38,0x33,0x1E,0], // S
        [0x3F,0x2D,0x0C,0x0C,0x0C,0x0C,0x1E,0], // T
        [0x33,0x33,0x33,0x33,0x33,0x33,0x3F,0], // U
        [0x33,0x33,0x33,0x33,0x33,0x1E,0x0C,0], // V
        [0x63,0x63,0x63,0x6B,0x7F,0x77,0x63,0], // W
        [0x63,0x63,0x36,0x1C,0x1C,0x36,0x63,0], // X
        [0x33,0x33,0x33,0x1E,0x0C,0x0C,0x1E,0], // Y
        [0x7F,0x63,0x31,0x18,0x4C,0x66,0x7F,0], // Z
        [0x1E,0x06,0x06,0x06,0x06,0x06,0x1E,0], // [
        [0x03,0x06,0x0C,0x18,0x30,0x60,0x40,0], // backslash
        [0x1E,0x18,0x18,0x18,0x18,0x18,0x1E,0], // ]
        [0x08,0x1C,0x36,0x63,0,0,0,0], // ^
        [0,0,0,0,0,0,0,0xFF], // _
        [0x0C,0x0C,0x18,0,0,0,0,0], // `
        [0,0,0x1E,0x30,0x3E,0x33,0x6E,0], // a
        [0x07,0x06,0x06,0x3E,0x66,0x66,0x3B,0], // b
        [0,0,0x1E,0x33,0x03,0x33,0x1E,0], // c
        [0x38,0x30,0x30,0x3e,0x33,0x33,0x6E,0], // d
        [0,0,0x1E,0x33,0x3f,0x03,0x1E,0], // e
        [0x1C,0x36,0x06,0x0f,0x06,0x06,0x0F,0], // f
        [0,0,0x6E,0x33,0x33,0x3E,0x30,0x1F], // g
        [0x07,0x06,0x36,0x6E,0x66,0x66,0x67,0], // h
        [0x0C,0,0x0E,0x0C,0x0C,0x0C,0x1E,0], // i
        [0x30,0,0x30,0x30,0x30,0x33,0x33,0x1E], // j
        [0x07,0x06,0x66,0x36,0x1E,0x36,0x67,0], // k
        [0x0E,0x0C,0x0C,0x0C,0x0C,0x0C,0x1E,0], // l
        [0,0,0x33,0x7F,0x7F,0x6B,0x63,0], // m
        [0,0,0x1F,0x33,0x33,0x33,0x33,0], // n
        [0,0,0x1E,0x33,0x33,0x33,0x1E,0], // o
        [0,0,0x3B,0x66,0x66,0x3E,0x06,0x0F], // p
        [0,0,0x6E,0x33,0x33,0x3E,0x30,0x78], // q
        [0,0,0x3B,0x6E,0x66,0x06,0x0F,0], // r
        [0,0,0x3E,0x03,0x1E,0x30,0x1F,0], // s
        [0x08,0x0C,0x3E,0x0C,0x0C,0x2C,0x18,0], // t
        [0,0,0x33,0x33,0x33,0x33,0x6E,0], // u
        [0,0,0x33,0x33,0x33,0x1E,0x0C,0], // v
        [0,0,0x63,0x6B,0x7F,0x7F,0x36,0], // w
        [0,0,0x63,0x36,0x1C,0x36,0x63,0], // x
        [0,0,0x33,0x33,0x33,0x3E,0x30,0x1F], // y
        [0,0,0x3F,0x19,0x0C,0x26,0x3F,0], // z
        [0x38,0x0C,0x0C,0x07,0x0C,0x0C,0x38,0], // {
        [0x18,0x18,0x18,0x00,0x18,0x18,0x18,0], // |
        [0x07,0x0C,0x0C,0x38,0x0C,0x0C,0x07,0], // }
        [0x6E,0x3B,0,0,0,0,0,0], // ~
        [0,0x0C,0x1E,0x33,0x33,0x1E,0x0C,0], // DEL (used as placeholder)
    ]
};

unsafe fn draw_char(fb:&Fb, x:i32, y:i32, ch:u8, fg:Cor, bg:Option<Cor>, scale:i32) {
    let idx = if ch >= 32 && ch <= 127 { (ch - 32) as usize } else { 0usize };
    let glyph = FONT8X8[idx];
    let mut row=0i32; while row<8 {
        let bits = glyph[row as usize];
        let mut col=0i32; while col<8 {
            // bit 0 = coluna esquerda (corrige letras espelhadas)
            let on = (bits & (0x01 << col)) != 0;
            let mut sy=0i32; while sy<scale { let mut sx=0i32; while sx<scale {
                let px=x+col*scale+sx; let py=y+row*scale+sy;
                if on { fb.put_pixel(px,py,fg); } else if let Some(b)=bg { fb.put_pixel(px,py,b); }
                sx+=1;
            } sy+=1; }
            col+=1;
        }
        row+=1;
    }
}

unsafe fn draw_text(fb:&Fb, x:i32, y:i32, s:&str, fg:Cor, bg:Option<Cor>, scale:i32) {
    let mut cx=x;
    for &b in s.as_bytes() {
        if b == b'\n' { /* not needed */ }
        draw_char(fb,cx,y,b,fg,bg,scale);
        cx += 8*scale;
    }
}

fn text_width(s:&str, scale:i32) -> i32 { (s.as_bytes().len() as i32) * 8 * scale }

#[derive(Clone, Copy)]
struct IconeDesktop { nome: &'static str, x:i32, y:i32 } // 4. nenhum por enquanto

#[derive(Clone, Copy)]
struct Atalho { nome: &'static str, comando: &'static str } // 5. atalhos (nenhum por enquanto)

#[derive(Clone, Copy)]
struct Notificacao { msg: &'static str, ativa: bool }

struct EstadoDE {
    fb: Fb,
    mouse_x: i32,
    mouse_y: i32,
    mouse_botoes: u8,
    start_aberto: bool,
    sessao_ativa: bool,
    aparencia_escura: bool,
    notificacoes: [Notificacao; 4],
    qtd_notificacoes: usize,
    icones: [IconeDesktop; 1],
    qtd_icones: usize,
    atalhos: [Atalho; 2],
    qtd_atalhos: usize,
    // integração
    wm_ok: bool,
    im_ok: bool,
    em_ok: bool,
    ui_ok: bool,
    dm_ok: bool,
    ps2_mouse_ok: bool,
    ps2_teclado_ok: bool,
    dirty: bool,
}

impl EstadoDE {
    fn novo(fb:Fb)->Self{
        let mut s = Self{
            fb,
            mouse_x: {
                let p = unsafe { core::ptr::read_volatile(0x0020_F000 as *const MousePos) };
                if p.magic == MOUSE_POS_MAGIC { p.x.clamp(0, fb.w as i32 - 1) } else { (fb.w/2) as i32 }
            },
            mouse_y: {
                let p = unsafe { core::ptr::read_volatile(0x0020_F000 as *const MousePos) };
                if p.magic == MOUSE_POS_MAGIC { p.y.clamp(0, fb.h as i32 - 1) } else { (fb.h/2) as i32 }
            },
            mouse_botoes: 0,
            start_aberto: false,
            sessao_ativa: true,
            aparencia_escura: true,
            notificacoes: [Notificacao{msg:"",ativa:false};4],
            qtd_notificacoes: 0,
            icones: [IconeDesktop{nome:"",x:0,y:0};1],
            qtd_icones: 0, // 4. nenhum por enquanto
            atalhos: [Atalho{nome:"Start",comando:"toggle_start"}, Atalho{nome:"Fechar menu",comando:"close_start"}],
            qtd_atalhos: 2,
            wm_ok:false, im_ok:false, em_ok:false, ui_ok:false, dm_ok:false, ps2_mouse_ok:false, ps2_teclado_ok:false,
            dirty: true,
        };
        // 10. notificação visual inicial
        s.notificacoes[0] = Notificacao{msg:"bem vindo ao RustOS", ativa:true};
        s.qtd_notificacoes = 1;
        s
    }
}

// ---- Integração com bibliotecas (leitura de mailboxes) ----
#[repr(C)] #[derive(Clone, Copy)]
struct GenericInfo { magic:u32, versao:u32, inicializado:u32 }

fn ler_magic(addr: usize) -> Option<GenericInfo> {
    let p = addr as *const GenericInfo;
    let v = unsafe { core::ptr::read_volatile(p) };
    if v.magic != 0 { Some(v) } else { None }
}

fn integrar_bibliotecas(de: &mut EstadoDE) {
    // 15. WM
    if let Some(i) = ler_magic(0x0020_5000) { de.wm_ok = i.magic == 0x574D_4721 && i.inicializado == 1; }
    // 16. IM
    if let Some(i) = ler_magic(0x0020_8000) { de.im_ok = i.magic == 0x494D_3031 && i.inicializado == 1; }
    // 17. EM
    if let Some(i) = ler_magic(0x0020_9000) { de.em_ok = i.magic == 0x454D_3031 && i.inicializado == 1; }
    // 18. UI
    if let Some(i) = ler_magic(0x0020_A000) { de.ui_ok = i.magic == 0x5549_3031 && i.inicializado == 1; }
    // DM
    if let Some(i) = ler_magic(0x0020_4000) { de.dm_ok = i.magic == 0x444D_4721 && i.inicializado == 1; }
    // PS/2
    if let Some(i) = ler_magic(0x0020_6000) { de.ps2_teclado_ok = i.magic == 0x5053_4B21 && i.inicializado == 1; }
    if let Some(i) = ler_magic(0x0020_7000) { de.ps2_mouse_ok = i.magic == 0x5053_4D21 && i.inicializado == 1; }
}

#[repr(C)] #[derive(Clone, Copy)]
struct IlInfo { magic:u32, versao:u32, inicializada:u32, imagens_carregadas:u32, largura:u32, altura:u32, formato_rgba:u32, frames:u32, cache_itens:u32, ultima_operacao:u32, pixels_ptr:u64, pixels_len:u32, reserved:u32 }

unsafe fn desenhar_papel_de_parede(de:&EstadoDE) {
    let fb=&de.fb;
    // igual à tela dos 3 segundos do usr.esp: fundo preto + logo centralizada (1:1)
    fb.fill_rect(0, 0, fb.w as i32, fb.h as i32, Cor::rgb(0,0,0));

    let il = unsafe { core::ptr::read_volatile(0x0020_C000 as *const IlInfo) };
    if il.magic == 0x494C_3031 && il.pixels_ptr != 0 && il.largura > 0 && il.altura > 0 {
        let pixels = unsafe { core::slice::from_raw_parts(il.pixels_ptr as *const u8, il.pixels_len as usize) };
        let dx = ((fb.w as i32) - (il.largura as i32)) / 2;
        let dy = ((fb.h as i32) - (il.altura as i32)) / 2;
        let mut y=0u32;
        while y < il.altura {
            let sy = dy + y as i32;
            if sy >= 0 && (sy as u32) < fb.h {
                let mut x=0u32;
                while x < il.largura {
                    let sx = dx + x as i32;
                    if sx >= 0 && (sx as u32) < fb.w {
                        let i = ((y*il.largura + x) * 4) as usize;
                        if i+3 < pixels.len() {
                            let a = pixels[i+3] as u32;
                            let r = ((pixels[i] as u32 * a) / 255) as u8;
                            let g = ((pixels[i+1] as u32 * a) / 255) as u8;
                            let b = ((pixels[i+2] as u32 * a) / 255) as u8;
                            fb.put_pixel(sx, sy, Cor::rgb(r,g,b));
                        }
                    }
                    x+=1;
                }
            }
            y+=1;
        }
    }
}

unsafe fn desenhar_barra_tarefas(de:&EstadoDE) {
    let fb=&de.fb;
    let th=36i32;
    let y = 0i32; // barra no topo
    // fundo da barra
    fb.fill_rect(0,y,fb.w as i32, th, Cor::rgba(35,12,14,235));
    fb.hline(0,y+th-1,fb.w as i32, Cor::rgb(140,60,60));

    // 8. bandeja do sistema + 9. relógio
    let (hh,mm,ss,dd,mo,yy) = ler_relogio();
    let mut clock = [0u8; 16];
    let mut cal = [0u8; 16];
    let n1 = fmt_hms(&mut clock, hh,mm,ss);
    let n2 = fmt_dmy(&mut cal, dd,mo,yy);
    let clock_s = core::str::from_utf8(&clock[..n1]).unwrap_or("00:00:00");
    let cal_s = core::str::from_utf8(&cal[..n2]).unwrap_or("00/00/0000");
    let tray_w = 170i32;
    let trx = (fb.w as i32) - tray_w - 6;
    fb.fill_rect(trx, y+4, tray_w, 28, Cor::rgb(50,18,20));
    fb.rect(trx, y+4, tray_w, 28, Cor::rgb(140,60,60));
    draw_text(fb, trx+8, y+8, cal_s, Cor::rgb(235,210,210), None, 1);
    draw_text(fb, trx+8, y+19, clock_s, Cor::rgb(255,170,150), None, 1);

}


unsafe fn desenhar_menu_iniciar(_de:&EstadoDE) {
    // Menu iniciar removido.
}

unsafe fn desenhar_notificacoes(de:&EstadoDE) {
    let fb=&de.fb;
    let mut i=0usize; let mut shown=0i32;
    while i<de.qtd_notificacoes && i<4 {
        if de.notificacoes[i].ativa {
            let w=320i32; let h=34i32;
            let x=((fb.w as i32) - w) / 2; // centralizada
            let y=46 + shown*(h+6);        // abaixo da barra de tarefas
            fb.fill_rect(x,y,w,h,Cor::rgba(55,20,22,230));
            fb.rect(x,y,w,h,Cor::rgb(210,100,90));
            draw_text(fb,x+10,y+13,de.notificacoes[i].msg,Cor::rgb(255,235,235),None,1);
            shown+=1;
        }
        i+=1;
    }
}

#[repr(C)] #[derive(Clone, Copy)]
struct IconInfo { magic:u32, largura:u32, altura:u32, pixels_ptr:u64, pixels_len:u32, reserved:u32 }

#[repr(C)] #[derive(Clone,Copy)]
struct MousePos { magic:u32, x:i32, y:i32, buttons:u8, _pad:u8, _pad2:u16 }
const MOUSE_POS_MAGIC:u32 = 0x4D50_4F53;


unsafe fn desenhar_icones(de:&EstadoDE) {
    // 4. ícone do app Configurações (ícone embutido dentro do .app; fallback local)
    let label = "Configuracoes";
    let label_w = (label.as_bytes().len() as i32) * 8;
    let area_x = 24i32;
    let area_y = 56i32; // abaixo da barra superior
    let area_w = label_w.max(48);
    let icon = unsafe { core::ptr::read_volatile(0x0020_E000 as *const IconInfo) };
    let mut pixels_ptr = icon.pixels_ptr;
    let mut pixels_len = icon.pixels_len as usize;
    let mut iw = icon.largura;
    let mut ih = icon.altura;
    let mut ok = icon.magic == 0x4943_4F4E && pixels_ptr != 0 && iw > 0 && ih > 0;
    if !ok {
        // fallback: usa blob embutido (mesma origem do ícone do app)
        static ICON_FALLBACK: &[u8] = include_bytes!("aplicativos/configuracoes/icone48.icon");
        let bytes = ICON_FALLBACK;
        if bytes.len() >= 28 && &bytes[0..16] == b"RAPPICON48RGBA\0\0" {
            iw = u32::from_le_bytes([bytes[16],bytes[17],bytes[18],bytes[19]]);
            ih = u32::from_le_bytes([bytes[20],bytes[21],bytes[22],bytes[23]]);
            let len = u32::from_le_bytes([bytes[24],bytes[25],bytes[26],bytes[27]]) as usize;
            if 28+len <= bytes.len() {
                pixels_ptr = unsafe { bytes.as_ptr().add(28) } as u64;
                pixels_len = len;
                ok = true;
            }
        }
    }
    let mut drawn = false;
    if ok {
        let pixels = unsafe { core::slice::from_raw_parts(pixels_ptr as *const u8, pixels_len) };
        let target = 48i32;
        let mut scale = 1i32;
        while ((iw as i32) * (scale+1)) <= target && ((ih as i32) * (scale+1)) <= target { scale += 1; }
        let dw = (iw as i32) * scale;
        let dh = (ih as i32) * scale;
        let ox = area_x + (area_w - dw)/2;
        let oy = area_y + (48 - dh)/2;
        let mut sy=0u32; while sy<ih {
            let mut sx=0u32; while sx<iw {
                let i=((sy*iw+sx)*4) as usize;
                if i+3 < pixels.len() {
                    let a=pixels[i+3];
                    if a>10 {
                        let src = Cor::rgba(pixels[i],pixels[i+1],pixels[i+2],a);
                        let mut yy=0i32; while yy<scale { let mut xx=0i32; while xx<scale {
                            let px=ox + (sx as i32)*scale + xx;
                            let py=oy + (sy as i32)*scale + yy;
                            if px>=0 && py>=0 && (px as u32)<de.fb.w && (py as u32)<de.fb.h {
                                let dst = de.fb.get_pixel(px as u32, py as u32);
                                let c = blend(dst, src);
                                de.fb.put_pixel(px,py,c);
                            }
                            xx+=1;
                        } yy+=1; }
                    }
                }
                sx+=1;
            }
            sy+=1;
        }
        drawn = true;
    }
    if !drawn {
        let ox = area_x + (area_w - 32)/2;
        de.fb.fill_rect(ox, area_y+8, 32, 32, Cor::rgb(120,35,35));
        de.fb.rect(ox, area_y+8, 32, 32, Cor::rgb(230,140,130));
    }
    // label centralizada sob o ícone
    let lx = area_x + (area_w - label_w)/2;
    draw_text(&de.fb, lx, area_y+52, label, Cor::rgb(255,235,235), None, 1);
}

unsafe fn desenhar_cursor(fb:&Fb, x:i32, y:i32) {
    // cursor simples estilo seta
    let mut dy=0i32; while dy<12 {
        let w = if dy < 8 { dy+1 } else { 12-dy };
        let mut dx=0i32; while dx<w { fb.put_pixel(x+dx,y+dy,Cor::rgb(255,255,255)); dx+=1; }
        dy+=1;
    }
    let mut dy=0i32; while dy<12 {
        let w = if dy < 8 { dy+1 } else { 12-dy };
        fb.put_pixel(x+w, y+dy, Cor::rgb(0,0,0));
        dy+=1;
    }
    fb.put_pixel(x,y+12,Cor::rgb(0,0,0));
}

unsafe fn desenhar_desktop(de:&EstadoDE) {
    unsafe {
        // 2/3 papel de parede + área de trabalho
        desenhar_papel_de_parede(de);
        // 20. componentes visuais do desktop
        desenhar_icones(de);
        // 10. notificações
        desenhar_notificacoes(de);
        // 6. barra de tarefas
        desenhar_barra_tarefas(de);
        // 7. menu iniciar
        desenhar_menu_iniciar(de);
        // cursor do mouse
        desenhar_cursor(&de.fb, de.mouse_x, de.mouse_y);
    }
}

fn ler_relogio() -> (u8,u8,u8,u8,u8,u16) {
    // 9. Exibição de relógio e calendário (via UEFI Runtime Services)
    if let Ok(t) = uefi::runtime::get_time() {
        return (t.hour(), t.minute(), t.second(), t.day(), t.month(), t.year());
    }
    (0,0,0,0,0,0)
}

fn fmt2(buf:&mut [u8], v:u8) -> usize {
    buf[0] = b'0' + (v/10)%10; buf[1] = b'0' + (v%10); 2
}
fn fmt4(buf:&mut [u8], v:u16) -> usize {
    buf[0]=b'0'+((v/1000)%10) as u8; buf[1]=b'0'+((v/100)%10) as u8; buf[2]=b'0'+((v/10)%10) as u8; buf[3]=b'0'+(v%10) as u8; 4
}
fn fmt_hms(out:&mut [u8;16], h:u8,m:u8,s:u8) -> usize {
    let mut n=0; n+=fmt2(&mut out[n..],h); out[n]=b':'; n+=1; n+=fmt2(&mut out[n..],m); out[n]=b':'; n+=1; n+=fmt2(&mut out[n..],s); n
}
fn fmt_dmy(out:&mut [u8;16], d:u8,m:u8,y:u16) -> usize {
    let mut n=0; n+=fmt2(&mut out[n..],d); out[n]=b'/'; n+=1; n+=fmt2(&mut out[n..],m); out[n]=b'/'; n+=1; n+=fmt4(&mut out[n..],y); n
}

// ---- PS/2 polling (integração com Input Manager / drivers) ----
#[inline] unsafe fn inb(port:u16)->u8 { let mut v:u8; unsafe { core::arch::asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags)); } v }

fn poll_ps2(de:&mut EstadoDE) {
    // lê alguns bytes por frame
    let mut i=0;
    static mut MOUSE_PKT:[u8;3]=[0;3];
    static mut MOUSE_IDX:u8=0;
    while i < 64 {
        let status = unsafe { inb(0x64) };
        if (status & 0x01) == 0 { break; }
        let data = unsafe { inb(0x60) };
        if (status & 0x20) != 0 {
            // mouse
            unsafe {
                let idx = MOUSE_IDX;
                if idx == 0 && (data & 0x08) == 0 { /* desalinhado, descarta */ i+=1; continue; }
                MOUSE_PKT[idx as usize] = data;
                MOUSE_IDX = idx + 1;
                if MOUSE_IDX >= 3 {
                    MOUSE_IDX = 0;
                    let b0 = MOUSE_PKT[0];
                    let b1 = MOUSE_PKT[1];
                    let b2 = MOUSE_PKT[2];
                    // ignora overflow
                    if (b0 & 0xC0) == 0 {
                        let dx = if (b0 & 0x10) != 0 { (b1 as i16 as i32) | (-256i32) } else { b1 as i32 };
                        let dy = if (b0 & 0x20) != 0 { (b2 as i16 as i32) | (-256i32) } else { b2 as i32 };
                        // escala para reduzir sensação de travado
                        let dx = dx * 2;
                        let dy = dy * 2;
                        de.mouse_x = (de.mouse_x + dx).clamp(0, (de.fb.w as i32) - 1);
                        de.mouse_y = (de.mouse_y - dy).clamp(0, (de.fb.h as i32) - 1);
                        let new_buttons = b0 & 0x07;
                        // clique esquerdo (menu iniciar removido)
                        let _was_left = (de.mouse_botoes & 0x01) != 0;
                        let _is_left = (new_buttons & 0x01) != 0;
                        de.mouse_botoes = new_buttons;
                    }
                }
            }
        } else {
            // teclado (scancode set 1)
            handle_tecla(de, data);
        }
        i+=1;
    }
}

fn handle_tecla(de:&mut EstadoDE, scancode:u8) {
    // 19. atalhos globais
    match scancode {
        0x01 => { de.start_aberto = false; de.dirty = true; } // ESC
        0x5B | 0x5C | 0x1F => { /* menu iniciar removido */ }
        0x20 => { // 'D' toggle aparencia
            de.aparencia_escura = !de.aparencia_escura; de.dirty = true;
        }
        0x25 => { // 'K' limpa notificacao
            de.qtd_notificacoes = 0;
            for n in de.notificacoes.iter_mut() { n.ativa=false; }
            de.dirty = true;
        }
        _ => {}
    }
}

/// 1. Inicialização do ambiente de trabalho / 13. sessão gráfica / 20. componentes visuais.
pub fn iniciar(volume: &crate::rustfs::Volume) {
    let Some(h) = (unsafe { video::obter() }) else {
        // Sem framebuffer: nada a fazer.
        return;
    };
    let real_fb = Fb::from_handoff(h);
    let mut de = EstadoDE::novo(real_fb);

    // 15-18. Integração com WM/IM/EM/UI (+DM/PS2)
    integrar_bibliotecas(&mut de);
    de.sessao_ativa = true;

    // Backbuffer + cache de fundo (evita flicker e redesenho caro do papel de parede).
    let buf_len = real_fb.size;
    let mut bg_buf: Vec<u8> = vec![0u8; buf_len];
    let mut back_buf: Vec<u8> = vec![0u8; buf_len];

    // Desenha papel de parede uma vez no cache de fundo.
    de.fb = Fb::from_backbuffer(&mut bg_buf, real_fb.w, real_fb.h, real_fb.stride, real_fb.bpp, real_fb.formato);
    unsafe { desenhar_papel_de_parede(&de); }

    // Primeiro frame
    back_buf.copy_from_slice(&bg_buf);
    de.fb = Fb::from_backbuffer(&mut back_buf, real_fb.w, real_fb.h, real_fb.stride, real_fb.bpp, real_fb.formato);
    unsafe {
        desenhar_icones(&de);
        desenhar_notificacoes(&de);
        desenhar_barra_tarefas(&de);
        desenhar_cursor(&de.fb, de.mouse_x, de.mouse_y);
        real_fb.blit_from(&back_buf);
    }

    let mut frame: u32 = 0;
    let mut last_sec: u8 = 255;
    let mut last_aparencia = de.aparencia_escura;
    loop {
        let old_x = de.mouse_x;
        let old_y = de.mouse_y;
        let old_start = de.start_aberto;
        let old_buttons = de.mouse_botoes;

        // Polling de entrada (várias leituras para mouse mais responsivo)
        poll_ps2(&mut de);
        poll_ps2(&mut de);

        if frame % 300 == 0 { integrar_bibliotecas(&mut de); }
        if frame == 400 && de.qtd_notificacoes > 0 { de.notificacoes[0].ativa = false; de.dirty = true; }

        // relógio: redesenha quando o segundo muda
        let (_,_,sec,_,_,_) = ler_relogio();
        let time_changed = sec != last_sec;
        if time_changed { last_sec = sec; }

        // clique no ícone Configurações (desktop)
        let click = (de.mouse_botoes & 1) != 0 && (old_buttons & 1) == 0;
        if click {
            let ix=24i32; let iy=56i32; let iw=104i32; let ih=72i32; // area do icone+nome
            if de.mouse_x >= ix && de.mouse_x < ix+iw && de.mouse_y >= iy && de.mouse_y < iy+ih {
                if let Some(arq) = volume.buscar(b"APLICATIVOS/CONFIGURACOES.APP") {
                    let buf: &[u8] = &arq.dados;
                    if let Ok(image) = boot::load_image(
                        boot::image_handle(),
                        boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
                    ) {
                        unsafe { core::ptr::write_volatile(0x0020_F000 as *mut MousePos, MousePos { magic:MOUSE_POS_MAGIC, x:de.mouse_x, y:de.mouse_y, buttons:de.mouse_botoes, _pad:0, _pad2:0 }); }
                        let _ = boot::start_image(image);
                        unsafe {
                            let p = core::ptr::read_volatile(0x0020_F000 as *const MousePos);
                            if p.magic == MOUSE_POS_MAGIC { de.mouse_x = p.x.clamp(0, de.fb.w as i32 - 1); de.mouse_y = p.y.clamp(0, de.fb.h as i32 - 1); }
                        }
                    }
                }
                // ao voltar do app, recria fundo e força redraw
                de.fb = Fb::from_backbuffer(&mut bg_buf, real_fb.w, real_fb.h, real_fb.stride, real_fb.bpp, real_fb.formato);
                unsafe { desenhar_papel_de_parede(&de); }
                de.dirty = true;
            }
        }

        let changed = de.dirty || time_changed || old_x != de.mouse_x || old_y != de.mouse_y || old_start != de.start_aberto || old_buttons != de.mouse_botoes || last_aparencia != de.aparencia_escura;
        if changed {
            if last_aparencia != de.aparencia_escura {
                last_aparencia = de.aparencia_escura;
                de.fb = Fb::from_backbuffer(&mut bg_buf, real_fb.w, real_fb.h, real_fb.stride, real_fb.bpp, real_fb.formato);
                unsafe { desenhar_papel_de_parede(&de); }
            }
            de.dirty = false;
            back_buf.copy_from_slice(&bg_buf);
            de.fb = Fb::from_backbuffer(&mut back_buf, real_fb.w, real_fb.h, real_fb.stride, real_fb.bpp, real_fb.formato);
            unsafe {
                desenhar_icones(&de);
                desenhar_notificacoes(&de);
                desenhar_barra_tarefas(&de);
                desenhar_menu_iniciar(&de);
                desenhar_cursor(&de.fb, de.mouse_x, de.mouse_y);
                real_fb.blit_from(&back_buf);
            }
        }

        frame = frame.wrapping_add(1);
        unsafe { core::ptr::write_volatile(0x0020_F000 as *mut MousePos, MousePos { magic:MOUSE_POS_MAGIC, x:de.mouse_x, y:de.mouse_y, buttons:de.mouse_botoes, _pad:0, _pad2:0 }); }
        // pequeno yield (mantém mouse responsivo sem busy-loop extremo)
        boot::stall(core::time::Duration::from_millis(4));
    }
}

use uefi::boot;
