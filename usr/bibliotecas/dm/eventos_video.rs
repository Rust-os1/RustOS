// --------------------------- 14. Eventos de vídeo ---------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TipoEventoVideo {
    Nenhum = 0,
    MonitorConectado = 1,
    MonitorDesconectado = 2,
    ModoAlterado = 3,
    SaidaAlterada = 4,
    OrientacaoAlterada = 5,
}

#[derive(Clone, Copy, Debug)]
pub struct EventoVideo {
    pub tipo: TipoEventoVideo,
    pub monitor_id: u8,
}
