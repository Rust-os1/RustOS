// 16. Interrupções GPU
#[derive(Clone, Copy, Debug)] pub struct GerenciadorInterrupcoesGpu { pub habilitadas: bool, pub tratadas: u64, pub pendentes: u32 }
impl GerenciadorInterrupcoesGpu { pub const fn novo()->Self{Self{habilitadas:false,tratadas:0,pendentes:0}} pub fn habilitar(&mut self){self.habilitadas=true;} pub fn desabilitar(&mut self){self.habilitadas=false;} pub fn registrar(&mut self){ if self.habilitadas { self.pendentes=self.pendentes.saturating_add(1); } } pub fn tratar_pendentes(&mut self){ self.tratadas+=self.pendentes as u64; self.pendentes=0; } }
