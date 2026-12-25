// 15. VSync
#[derive(Clone, Copy, Debug)] pub struct Vsync { pub habilitado: bool, pub intervalos: u64 }
impl Vsync { pub const fn novo()->Self{Self{habilitado:false,intervalos:0}} pub fn habilitar(&mut self){self.habilitado=true;} pub fn desabilitar(&mut self){self.habilitado=false;} pub fn aguardar(&mut self){ if !self.habilitado {return;} for _ in 0..200_000 { core::hint::spin_loop(); } self.intervalos+=1; } }
