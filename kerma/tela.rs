use rustos::console::{Console, FormatoPixel};
use rustos::video;
use uefi::boot;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::Result;

/// Abre o GOP (exclusivo do Kerma) e cria o console.
/// O Kerma é o dono do GOP; o espaço de usuário recebe apenas o handoff do framebuffer.
pub fn abrir_conso() -> Result<Console> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
    let total_modos = gop.modes().count() as u32;

    if let Some(mode) = gop
        .modes()
        .find(|m| matches!(m.info().pixel_format(), PixelFormat::Rgb | PixelFormat::Bgr))
    {
        gop.set_mode(&mode)?;
    }

    let modo = gop.current_mode_info();
    let modo_atual: u32 = 0;
    let (largura, altura) = modo.resolution();
    let stride = modo.stride();
    let formato = FormatoPixel::from_gop(modo.pixel_format());
    let mut framebuffer = gop.frame_buffer();
    let fbptr = framebuffer.as_mut_ptr() as u64;
    let fbsize = framebuffer.size();

    // GOP foi usado apenas pelo Kerma para obter o framebuffer.
    // Mantemos o protocolo aberto enquanto o Kerma estiver vivo (owner do GOP).
    // Para evitar complexidade de lifetime estático, vazamos o handle aqui.
    core::mem::forget(gop);

    let handoff = video::VideoHandoff {
        magic: video::VIDEO_MAGIC,
        versao: video::VIDEO_VERSAO,
        fb_base: fbptr,
        fb_size: fbsize as u64,
        largura: largura as u32,
        altura: altura as u32,
        stride_pixels: stride as u32,
        bytes_por_pixel: 4,
        formato: formato.para_u32(),
        modo_atual,
        total_modos,
    };
    unsafe { video::publicar(&handoff); }

    Ok(Console::novo_a_partir_de_framebuffer(
        fbptr,
        fbsize,
        largura,
        altura,
        stride,
        formato,
    ))
}
