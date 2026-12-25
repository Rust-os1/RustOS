// 22. Energia
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum EstadoEnergiaGpu { D0Ativo, D1Ocioso, D2Suspenso, D3Desligado }
pub struct GerenciadorEnergiaGpu { pub estado: EstadoEnergiaGpu }
impl GerenciadorEnergiaGpu { pub const fn novo()->Self{Self{estado:EstadoEnergiaGpu::D0Ativo}} pub fn definir(&mut self,e:EstadoEnergiaGpu){ self.estado=e; } }
