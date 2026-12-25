extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;
use crate::imagem::{Imagem, Rgba};

fn read_u32_be(b:&[u8], o:usize)->Option<u32>{ if o+4>b.len(){None}else{Some(u32::from_be_bytes([b[o],b[o+1],b[o+2],b[o+3]]))} }

fn paeth(a:i32,b:i32,c:i32)->i32{ let p=a+b-c; let pa=(p-a).abs(); let pb=(p-b).abs(); let pc=(p-c).abs(); if pa<=pb && pa<=pc {a} else if pb<=pc {b} else {c} }

// Decompressão zlib/deflate: suporta blocos stored (BTYPE=00), suficiente para PNGs gerados sem compressão.
fn inflate_stored_zlib(data:&[u8]) -> Option<Vec<u8>> {
    if data.len() < 6 { return None; }
    // zlib header
    let cmf = data[0];
    let _flg = data[1];
    if (cmf & 0x0F) != 8 { return None; } // deflate
    // if FDICT set, not supported
    if (_flg & 0x20) != 0 { return None; }
    let mut pos = 2usize;
    let mut out: Vec<u8> = Vec::new();
    let end = data.len().saturating_sub(4); // adler32 at end
    loop {
        if pos >= end { break; }
        let header = data[pos]; pos+=1;
        let bfinal = (header & 1) != 0;
        let btype = (header >> 1) & 0x3;
        if btype == 0 {
            // align to byte boundary (we already consumed 1 byte header; stored blocks start at next byte boundary conceptually,
            // but since we read bytes sequentially this is a simplification; for our generated file it aligns)
            // Our encoder emits header byte then LEN/NLEN/data directly (byte aligned).
            if pos+4 > data.len() { return None; }
            let len = u16::from_le_bytes([data[pos], data[pos+1]]) as usize; pos+=2;
            let _nlen = u16::from_le_bytes([data[pos], data[pos+1]]); pos+=2;
            if pos+len > data.len() { return None; }
            out.extend_from_slice(&data[pos..pos+len]);
            pos += len;
        } else {
            // outros tipos não suportados neste decoder compacto
            return None;
        }
        if bfinal { break; }
    }
    Some(out)
}

fn unfilter(width:u32, height:u32, bpp:usize, raw:&[u8]) -> Option<Vec<u8>> {
    let row_bytes = (width as usize) * bpp;
    let expected = (row_bytes + 1) * (height as usize);
    if raw.len() < expected { return None; }
    let mut out = vec![0u8; row_bytes * (height as usize)];
    let mut y=0usize;
    while y < (height as usize) {
        let filter = raw[y*(row_bytes+1)];
        let src = y*(row_bytes+1)+1;
        let dst = y*row_bytes;
        let mut x=0usize;
        while x < row_bytes {
            let a = if x>=bpp { out[dst+x-bpp] as i32 } else { 0 };
            let b = if y>0 { out[dst-row_bytes+x] as i32 } else { 0 };
            let c = if y>0 && x>=bpp { out[dst-row_bytes+x-bpp] as i32 } else { 0 };
            let val = raw[src+x] as i32;
            let dec = match filter {
                0 => val,
                1 => (val + a) & 0xFF, // Sub
                2 => (val + b) & 0xFF, // Up
                3 => (val + ((a+b)/2)) & 0xFF, // Average
                4 => (val + paeth(a,b,c)) & 0xFF,
                _ => val,
            } as u8;
            out[dst+x]=dec;
            x+=1;
        }
        y+=1;
    }
    Some(out)
}

pub fn decodificar_png(bytes:&[u8]) -> Option<Imagem> {
    if bytes.len() < 8 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" { return None; }
    let mut pos = 8usize;
    let mut w=0u32; let mut h=0u32; let mut bit_depth=0u8; let mut color_type=0u8;
    let mut idat: Vec<u8> = Vec::new();
    let mut paleta: Vec<Rgba> = Vec::new();
    let mut trns_alpha: Vec<u8> = Vec::new();

    while pos + 8 <= bytes.len() {
        let len = read_u32_be(bytes,pos)? as usize; pos+=4;
        if pos+4 > bytes.len() { break; }
        let ctype = &bytes[pos..pos+4]; pos+=4;
        if pos+len+4 > bytes.len() { break; }
        let data = &bytes[pos..pos+len]; pos+=len;
        let _crc = read_u32_be(bytes,pos); pos+=4;

        if ctype == b"IHDR" && data.len() >= 13 {
            w = read_u32_be(data,0)?;
            h = read_u32_be(data,4)?;
            bit_depth = data[8];
            color_type = data[9];
        } else if ctype == b"PLTE" {
            let mut i=0usize;
            while i+2 < data.len() { paleta.push(Rgba::new(data[i],data[i+1],data[i+2],255)); i+=3; }
        } else if ctype == b"tRNS" {
            trns_alpha.extend_from_slice(data);
        } else if ctype == b"IDAT" {
            idat.extend_from_slice(data);
        } else if ctype == b"IEND" {
            break;
        }
    }
    if w==0 || h==0 || bit_depth!=8 { return None; }
    let bpp = match color_type { 2=>3, 6=>4, 0=>1, 3=>1, 4=>2, _=>return None };
    let decompressed = inflate_stored_zlib(&idat)?;
    let raw = unfilter(w,h,bpp,&decompressed)?;

    let mut img = Imagem::nova_rgba(w,h);
    let mut y=0u32;
    while y < h {
        let mut x=0u32;
        while x < w {
            let idx = ((y*w + x) as usize) * bpp;
            let c = match color_type {
                6 => Rgba::new(raw[idx],raw[idx+1],raw[idx+2],raw[idx+3]),
                2 => Rgba::new(raw[idx],raw[idx+1],raw[idx+2],255),
                0 => { let v=raw[idx]; Rgba::new(v,v,v,255) },
                4 => { let v=raw[idx]; Rgba::new(v,v,v,raw[idx+1]) },
                3 => {
                    let p = raw[idx] as usize;
                    let mut c = if p < paleta.len() { paleta[p] } else { Rgba::new(0,0,0,255) };
                    if p < trns_alpha.len() { c.a = trns_alpha[p]; }
                    c
                },
                _ => Rgba::new(0,0,0,255),
            };
            img.set_pixel(x,y,c);
            x+=1;
        }
        y+=1;
    }
    img.formato = if color_type==3 { crate::imagem::FormatoImagem::Indexada } else if color_type==2 { crate::imagem::FormatoImagem::Rgb } else { crate::imagem::FormatoImagem::Rgba };
    img.metadados.canais = if color_type==6 {4} else if color_type==2 {3} else {1};
    img.paleta = paleta;
    Some(img)
}
