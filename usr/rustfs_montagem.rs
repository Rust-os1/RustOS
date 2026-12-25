use rustos::iso;
use rustos::rustfs::{self, Arquivo};
use uefi::boot;
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

/// Carrega arquivos do RustFS a partir da ISO (/usr/rustfs) e monta em RAM.
pub fn carregar_e_montar() -> rustfs::Volume {
    let mut volume = rustos::rustfs::inicializar_em_ram();

    let handles = match boot::locate_handle_buffer(boot::SearchType::ByProtocol(&BlockIO::GUID)) {
        Ok(h) => h,
        Err(_) => return volume,
    };

    for handle in handles.iter().copied() {
        if let Ok(mut block) = boot::open_protocol_exclusive::<BlockIO>(handle) {
            // Lista arquivos separados do RustFS em /usr/rustfs na ISO.
            if let Ok(entries) = iso::listar_arquivos(&mut block, &[b"USR".as_slice(), b"RUSTFS".as_slice()]) {
                for e in entries.iter() {
                    if e.eh_dir() {
                        continue;
                    }
                    let (nome_upper, nome_len) = e.nome_ascii_upper();
                    let nome = &nome_upper[..nome_len];
                    // Lê o arquivo pelo caminho /usr/rustfs/<nome>
                    if let Ok(dados) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"RUSTFS".as_slice(), nome]) {
                        volume.adicionar(Arquivo::novo(nome, dados));
                    }
                }
                // Se conseguiu ler o diretório (mesmo vazio), considera montado.
                return volume;
            }
        }
    }

    volume
}
