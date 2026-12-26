use crate::iso;
use crate::rustfs::{self, Arquivo};
use uefi::boot;
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

/// Carrega arquivos do sistema a partir da ISO e monta em RAM.
/// - /usr/drivers  -> "DRIVERS/ARQ"
/// - /usr/bibliotecas -> "BIBLIOTECAS/ARQ"
pub fn carregar_e_montar() -> rustfs::Volume {
    let mut volume = crate::rustfs::inicializar_em_ram();

    let handles = match boot::locate_handle_buffer(boot::SearchType::ByProtocol(&BlockIO::GUID)) {
        Ok(h) => h,
        Err(_) => return volume,
    };

    for handle in handles.iter().copied() {
        if let Ok(mut block) = boot::open_protocol_exclusive::<BlockIO>(handle) {
            let mut achou = false;

            // Carrega drivers de /usr/drivers (ex.: video.dr)
            if let Ok(entries) = iso::listar_arquivos(&mut block, &[b"USR".as_slice(), b"DRIVERS".as_slice()]) {
                achou = true;
                for e in entries.iter() {
                    if e.eh_dir() { continue; }
                    let (nome_upper, nome_len) = e.nome_ascii_upper();
                    let nome = &nome_upper[..nome_len];
                    if let Ok(dados) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"DRIVERS".as_slice(), nome]) {
                        let mut composto = [0u8; 64];
                        let mut n = 0;
                        let prefix = b"DRIVERS";
                        for &b in prefix.iter() { composto[n] = b; n += 1; }
                        composto[n] = b'/'; n += 1;
                        for &b in nome.iter().take(31) { if n < composto.len() { composto[n] = b; n += 1; } }
                        let nome_final = &composto[..n];
                        volume.adicionar(Arquivo::novo(nome_final, dados));
                    }
                }
            }

            // Carrega bibliotecas de /usr/bibliotecas (ex.: rge.bib, dm.bib)
            if let Ok(entries) = iso::listar_arquivos(&mut block, &[b"USR".as_slice(), b"BIBLIOTECAS".as_slice()]) {
                achou = true;
                for e in entries.iter() {
                    if e.eh_dir() { continue; }
                    let (nome_upper, nome_len) = e.nome_ascii_upper();
                    let nome = &nome_upper[..nome_len];
                    if let Ok(dados) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"BIBLIOTECAS".as_slice(), nome]) {
                        let mut composto = [0u8; 64];
                        let mut n = 0;
                        let prefix = b"BIBLIOTECAS";
                        for &b in prefix.iter() { composto[n] = b; n += 1; }
                        composto[n] = b'/'; n += 1;
                        for &b in nome.iter().take(31) { if n < composto.len() { composto[n] = b; n += 1; } }
                        let nome_final = &composto[..n];
                        volume.adicionar(Arquivo::novo(nome_final, dados));
                    }
                }
            }

            // Carrega imagens de /usr/imagens (ex.: logo.png)
            if let Ok(entries) = iso::listar_arquivos(&mut block, &[b"USR".as_slice(), b"IMAGENS".as_slice()]) {
                achou = true;
                for e in entries.iter() {
                    if e.eh_dir() { continue; }
                    let (nome_upper, nome_len) = e.nome_ascii_upper();
                    let nome = &nome_upper[..nome_len];
                    if let Ok(dados) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"IMAGENS".as_slice(), nome]) {
                        let mut composto = [0u8; 64];
                        let mut n = 0;
                        let prefix = b"IMAGENS";
                        for &b in prefix.iter() { composto[n] = b; n += 1; }
                        composto[n] = b'/'; n += 1;
                        for &b in nome.iter().take(31) { if n < composto.len() { composto[n] = b; n += 1; } }
                        let nome_final = &composto[..n];
                        volume.adicionar(Arquivo::novo(nome_final, dados));
                    }
                }
            }

            // Carrega aplicativos de /usr/aplicativos (ex.: configuracoes.app)
            if let Ok(entries) = iso::listar_arquivos(&mut block, &[b"USR".as_slice(), b"APLICATIVOS".as_slice()]) {
                achou = true;
                for e in entries.iter() {
                    if e.eh_dir() { continue; }
                    let (nome_upper, nome_len) = e.nome_ascii_upper();
                    let nome = &nome_upper[..nome_len];
                    if let Ok(dados) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"APLICATIVOS".as_slice(), nome]) {
                        let mut composto = [0u8; 64];
                        let mut n = 0;
                        let prefix = b"APLICATIVOS";
                        for &b in prefix.iter() { composto[n] = b; n += 1; }
                        composto[n] = b'/'; n += 1;
                        for &b in nome.iter().take(31) { if n < composto.len() { composto[n] = b; n += 1; } }
                        let nome_final = &composto[..n];
                        volume.adicionar(Arquivo::novo(nome_final, dados));
                    }
                }
            }

            if achou { return volume; }
        }
    }

    volume
}
