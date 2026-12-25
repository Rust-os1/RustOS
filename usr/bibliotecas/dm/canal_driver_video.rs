use crate::modos_video::ModoVideo;

// --------------------------- 12. Comunicação com driver de vídeo ---------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MsgDriverVideo {
    Nenhuma = 0,
    ConsultarModos = 1,
    DefinirModo = 2,
    SelecionarSaida = 3,
    AtualizarHotplug = 4,
}

#[derive(Clone, Copy, Debug)]
pub struct CanalDriverVideo {
    pub conectado: bool,
    pub ultima_msg: MsgDriverVideo,
    pub ultimo_modo: Option<ModoVideo>,
}

impl CanalDriverVideo {
    pub const fn novo() -> Self { Self { conectado: false, ultima_msg: MsgDriverVideo::Nenhuma, ultimo_modo: None } }
    pub fn enviar(&mut self, msg: MsgDriverVideo) { self.ultima_msg = msg; self.conectado = true; }
    pub fn solicitar_modo(&mut self, modo: ModoVideo) { self.ultimo_modo = Some(modo); self.enviar(MsgDriverVideo::DefinirModo); }
}
