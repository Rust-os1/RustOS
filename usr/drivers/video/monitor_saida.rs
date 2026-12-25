// 10/11. monitor/saída
#[derive(Clone, Copy, Debug)]
pub struct Monitor { pub id: u8, pub conectado: bool, pub largura_nativa: u32, pub altura_nativa: u32, pub nome: &'static str }
#[derive(Clone, Copy, Debug)]
pub enum TipoSaida { FramebufferInterno, DisplayPort, Hdmi, Vga, Desconhecida }
#[derive(Clone, Copy, Debug)]
pub struct SaidaVideo { pub tipo: TipoSaida, pub ativa: bool, pub monitor: Monitor }
