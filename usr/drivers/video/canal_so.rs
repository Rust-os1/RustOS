// 25. Comunicação com subsistema gráfico do SO
#[derive(Clone, Copy, Debug)] pub enum MensagemGrafica { RegistrarDriver, SolicitarFramebuffer, Apresentar, DefinirModo{largura:u32,altura:u32} }
pub struct CanalSubsistemaGrafico { pub registrado: bool, pub ult_msg: Option<MensagemGrafica> }
impl CanalSubsistemaGrafico { pub const fn novo()->Self{Self{registrado:false,ult_msg:None}} pub fn enviar(&mut self,msg:MensagemGrafica){ self.ult_msg=Some(msg); if matches!(msg, MensagemGrafica::RegistrarDriver) { self.registrado=true; } } }
