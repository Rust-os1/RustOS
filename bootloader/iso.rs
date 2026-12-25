//! Leitor ISO9660 minimalista via protocolo BlockIO (UEFI).
//! Usado para carregar arquivos da ISO do RustOS.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use uefi::proto::media::block::BlockIO;

/// Lê um arquivo da ISO9660 pelo caminho (segmentos). Ex: &["USR", "USR.ESP"]
pub fn ler_arquivo(block: &mut BlockIO, caminho: &[&[u8]]) -> Result<Vec<u8>, &'static str> {
    let media = block.media();
    let block_size = media.block_size() as usize;
    let media_id = media.media_id();
    if block_size == 0 {
        return Err("block size invalido");
    }

    let pvd = ler_extent(block, media_id, block_size, 16, 2048)?;
    if pvd.len() < 256 || &pvd[1..6] != b"CD001" || pvd[0] != 1 {
        return Err("sem PVD ISO9660");
    }

    let rr = &pvd[156..156 + 34];
    let mut dir_extent = le_u32(rr, 2) as u64;
    let mut dir_size = le_u32(rr, 10) as usize;

    if caminho.is_empty() {
        return Err("caminho vazio");
    }

    for (idx, segmento) in caminho.iter().enumerate() {
        let dir = ler_extent(block, media_id, block_size, dir_extent, dir_size)?;
        let entrada = encontrar_entrada(&dir, segmento)?.ok_or("entrada nao encontrada no ISO9660")?;
        let is_dir = (entrada.flags & 0x02) != 0;
        let ultimo = idx + 1 == caminho.len();
        if ultimo {
            if is_dir {
                return Err("caminho aponta para diretorio");
            }
            return ler_extent(block, media_id, block_size, entrada.extent, entrada.size);
        } else {
            if !is_dir {
                return Err("segmento intermediario nao e diretorio");
            }
            dir_extent = entrada.extent;
            dir_size = entrada.size;
        }
    }

    Err("caminho invalido")
}

/// Lista nomes de arquivos (não-diretórios) em um diretório da ISO.
pub fn listar_arquivos(block: &mut BlockIO, caminho_dir: &[&[u8]]) -> Result<Vec<NomeEntrada>, &'static str> {
    let media = block.media();
    let block_size = media.block_size() as usize;
    let media_id = media.media_id();
    if block_size == 0 {
        return Err("block size invalido");
    }
    let pvd = ler_extent(block, media_id, block_size, 16, 2048)?;
    if pvd.len() < 256 || &pvd[1..6] != b"CD001" || pvd[0] != 1 {
        return Err("sem PVD ISO9660");
    }
    let rr = &pvd[156..156 + 34];
    let mut dir_extent = le_u32(rr, 2) as u64;
    let mut dir_size = le_u32(rr, 10) as usize;

    for segmento in caminho_dir.iter() {
        let dir = ler_extent(block, media_id, block_size, dir_extent, dir_size)?;
        let entrada = encontrar_entrada(&dir, segmento)?.ok_or("diretorio nao encontrado")?;
        if (entrada.flags & 0x02) == 0 {
            return Err("nao e diretorio");
        }
        dir_extent = entrada.extent;
        dir_size = entrada.size;
    }

    let dir = ler_extent(block, media_id, block_size, dir_extent, dir_size)?;
    let mut out: Vec<NomeEntrada> = Vec::new();
    for_each_entrada(&dir, |e| {
        // ignora "." e ".." (nomes \0 e \x01)
        if e.name_len == 1 && (e.name[0] == 0 || e.name[0] == 1) {
            return;
        }
        let mut nome = [0u8; 64];
        let n = core::cmp::min(e.name_len, 64);
        nome[..n].copy_from_slice(&e.name[..n]);
        out.push(NomeEntrada {
            nome,
            nome_len: n,
            flags: e.flags,
            extent: e.extent,
            size: e.size,
        });
    })?;
    Ok(out)
}

#[derive(Clone, Copy)]
pub struct NomeEntrada {
    pub nome: [u8; 64],
    pub nome_len: usize,
    pub flags: u8,
    pub extent: u64,
    pub size: usize,
}

impl NomeEntrada {
    pub fn nome_ascii_upper(&self) -> ([u8; 64], usize) {
        let mut out = [0u8; 64];
        let mut n = 0usize;
        let base_len = match self.nome[..self.nome_len].iter().position(|&b| b == b';') {
            Some(p) => p,
            None => self.nome_len,
        };
        let mut end = base_len;
        if end > 0 && self.nome[end - 1] == b'.' {
            end -= 1;
        }
        for i in 0..end {
            if n >= 64 { break; }
            let b = self.nome[i];
            out[n] = if b >= b'a' && b <= b'z' { b - 32 } else { b };
            n += 1;
        }
        (out, n)
    }

    pub fn eh_dir(&self) -> bool {
        (self.flags & 0x02) != 0
    }
}

struct EntradaRaw<'a> {
    extent: u64,
    size: usize,
    flags: u8,
    name_len: usize,
    name: &'a [u8],
}

fn encontrar_entrada<'a>(dir: &'a [u8], nome: &[u8]) -> Result<Option<EntradaRaw<'a>>, &'static str> {
    let mut found: Option<EntradaRaw<'a>> = None;
    for_each_entrada(dir, |e| {
        if found.is_none() && nome_igual(e.name, nome) {
            found = Some(e);
        }
    })?;
    Ok(found)
}

fn for_each_entrada<'a, F: FnMut(EntradaRaw<'a>)>(dir: &'a [u8], mut f: F) -> Result<(), &'static str> {
    let mut i: usize = 0;
    while i < dir.len() {
        let len = dir[i] as usize;
        if len == 0 {
            let next = ((i / 2048) + 1) * 2048;
            if next <= i {
                break;
            }
            i = next;
            continue;
        }
        if i + len > dir.len() {
            break;
        }
        let rec = &dir[i..i + len];
        let name_len = rec[32] as usize;
        if 33 + name_len <= rec.len() {
            let name = &rec[33..33 + name_len];
            let extent = le_u32(rec, 2) as u64;
            let size = le_u32(rec, 10) as usize;
            let flags = rec[25];
            f(EntradaRaw { extent, size, flags, name_len, name });
        }
        i += len;
    }
    Ok(())
}

fn nome_igual(nome_registro: &[u8], esperado: &[u8]) -> bool {
    let base = match nome_registro.iter().position(|&b| b == b';') {
        Some(p) => &nome_registro[..p],
        None => nome_registro,
    };
    let base = if !base.is_empty() && base[base.len() - 1] == b'.' {
        &base[..base.len() - 1]
    } else {
        base
    };
    // trata "." e ".." especiais
    if base.len() == 1 && esperado.len() == 1 && base[0] == esperado[0] {
        return true;
    }
    if base.len() != esperado.len() {
        return false;
    }
    for (a, b) in base.iter().zip(esperado.iter()) {
        let aa = if *a >= b'a' && *a <= b'z' { *a - 32 } else { *a };
        let bb = if *b >= b'a' && *b <= b'z' { *b - 32 } else { *b };
        if aa != bb {
            return false;
        }
    }
    true
}

pub fn ler_extent(block: &mut BlockIO, media_id: u32, block_size: usize, lba_iso: u64, size: usize) -> Result<Vec<u8>, &'static str> {
    let iso_block = 2048usize;
    let start_byte = (lba_iso as usize) * iso_block;
    let mut out = vec![0u8; size];
    let mut done = 0usize;
    while done < size {
        let abs = start_byte + done;
        let dev_lba = (abs / block_size) as u64;
        let off = abs % block_size;
        let mut dev_buf = vec![0u8; block_size];
        block.read_blocks(media_id, dev_lba, &mut dev_buf).map_err(|_| "erro lendo bloco")?;
        let take = core::cmp::min(size - done, block_size - off);
        out[done..done + take].copy_from_slice(&dev_buf[off..off + take]);
        done += take;
    }
    Ok(out)
}

fn le_u32(rec: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([rec[off], rec[off + 1], rec[off + 2], rec[off + 3]])
}
