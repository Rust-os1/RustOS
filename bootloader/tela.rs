use rustos::console::Console;
use uefi::boot;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::Result;

pub fn abrir_conso() -> Result<Console> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
    if let Some(mode) = gop
        .modes()
        .find(|m| matches!(m.info().pixel_format(), PixelFormat::Rgb | PixelFormat::Bgr))
    {
        gop.set_mode(&mode)?;
    }
    Ok(Console::novo_a_partir_do_gop(gop))
}
