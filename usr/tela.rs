use rustos::console::{Console, FormatoPixel};
use rustos::video;

/// Cria o console a partir do handoff de vídeo publicado pelo Kerma.
/// Não usa GOP: o GOP pertence ao microkernel.
pub fn abrir_conso_do_handoff() -> Option<Console> {
    let h = unsafe { video::obter() }?;
    Some(Console::novo_a_partir_de_framebuffer(
        h.fb_base,
        h.fb_size as usize,
        h.largura as usize,
        h.altura as usize,
        h.stride_pixels as usize,
        FormatoPixel::de_u32(h.formato),
    ))
}
