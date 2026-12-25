use rustos::iso;
use rustos::rustfs::{self, Arquivo};
use uefi::boot;
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

/// Carrega arquivos do RustFS a partir da ISO (/usr/rustfs) e monta em RAM.
/// Também carrega subdiretórios (ex.: /usr/rustfs/drivers) como arquivos nomeados "DIR/ARQ".
pub fn carregar_e_montar() -> rustfs::Volume {
    let mut volume = rustos::rustfs::inicializar_em_ram();

    let handles = match boot::locate_handle_buffer(boot::SearchType::ByProtocol(&BlockIO::GUID)) {
        Ok(h) => h,
        Err(_) => return volume,
    };

    for handle in handles.iter().copied() {
        if let Ok(mut block) = boot::open_protocol_exclusive::<BlockIO>(handle) {
            // Lista entradas em /usr/rustfs
            if let Ok(entries) = iso::listar_arquivos(&mut block, &[b"USR".as_slice(), b"RUSTFS".as_slice()]) {
                for e in entries.iter() {
                    let (nome_upper, nome_len) = e.nome_ascii_upper();
                    let nome = &nome_upper[..nome_len];

                    if e.eh_dir() {
                        // Carrega arquivos de um nível de subdiretório (ex.: drivers/)
                        if let Ok(subs) = iso::listar_arquivos(&mut block, &[b"USR".as_slice(), b"RUSTFS".as_slice(), nome]) {
                            for se in subs.iter() {
                                if se.eh_dir() { continue; }
                                let (sn_u, sn_len) = se.nome_ascii_upper();
                                let sn = &sn_u[..sn_len];
                                if let Ok(dados) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"RUSTFS".as_slice(), nome, sn]) {
                                    // armazena como "DRIVERS/VIDEO.DR" (nome composto)
                                    let mut composto = [0u8; 64];
                                    let mut n = 0;
                                    for &b in nome.iter().take(32) { composto[n] = b; n += 1; }
                                    if n < composto.len() { composto[n] = b'/'; n += 1; }
                                    for &b in sn.iter().take(31) { if n < composto.len() { composto[n] = b; n += 1; } }
                                    let nome_final = &composto[..n];
                                    volume.adicionar(Arquivo::novo(nome_final, dados));
                                }
                            }
                        }
                        continue;
                    }

                    // Arquivo direto em /usr/rustfs
                    if let Ok(dados) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"RUSTFS".as_slice(), nome]) {
                        volume.adicionar(Arquivo::novo(nome, dados));
                    }
                }
                return volume;
            }
        }
    }

    volume
}
