extern crate alloc;

use alloc::vec::Vec;
use rustos::iso;
use uefi::boot;
use uefi::proto::media::block::BlockIO;
use uefi::Identify;

pub fn iniciar_imagem(buf: &[u8]) -> Result<(), &'static str> {
    let image = boot::load_image(
        boot::image_handle(),
        boot::LoadImageSource::FromBuffer { buffer: buf, file_path: None },
    )
    .map_err(|_| "falha ao carregar imagem usr.esp")?;
    boot::start_image(image).map_err(|_| "falha ao iniciar usr.esp")?;
    Ok(())
}

pub fn carregar_usr_da_iso() -> Result<Vec<u8>, &'static str> {
    let handles = boot::locate_handle_buffer(boot::SearchType::ByProtocol(&BlockIO::GUID))
        .map_err(|_| "nenhum BlockIO encontrado")?;

    for handle in handles.iter().copied() {
        if let Ok(mut block) = boot::open_protocol_exclusive::<BlockIO>(handle) {
            if let Ok(buf) = iso::ler_arquivo(&mut block, &[b"USR".as_slice(), b"USR.ESP".as_slice()]) {
                return Ok(buf);
            }
        }
    }
    Err("usr.esp nao encontrado em /usr na ISO9660")
}
