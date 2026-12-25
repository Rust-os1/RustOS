// 23. Erros/recuperação
#[derive(Clone, Copy, Debug)] pub enum ErroGpu { Nenhum, HandoffInvalido, FramebufferInvalido, PciSemDispositivo, ComandoInvalido, FalhaDma }
pub struct GerenciadorErrosGpu { pub ultimo_erro: ErroGpu, pub recuperacoes: u32 }
impl GerenciadorErrosGpu { pub const fn novo()->Self{Self{ultimo_erro:ErroGpu::Nenhum,recuperacoes:0}} pub fn registrar(&mut self,e:ErroGpu){self.ultimo_erro=e;} pub fn recuperar(&mut self){ self.ultimo_erro=ErroGpu::Nenhum; self.recuperacoes=self.recuperacoes.saturating_add(1); } }
