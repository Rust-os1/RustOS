// 21. Contextos gráficos
#[derive(Clone, Copy, Debug)] pub struct ContextoGrafico { pub id:u32, pub ativo:bool, pub dono_pid:u32 }
pub struct GerenciadorContextos { pub contextos:[ContextoGrafico;8], pub proximo_id:u32 }
impl GerenciadorContextos { pub const fn novo()->Self{Self{contextos:[ContextoGrafico{id:0,ativo:false,dono_pid:0};8],proximo_id:1}} pub fn criar(&mut self,dono_pid:u32)->Option<u32>{ for c in self.contextos.iter_mut(){ if !c.ativo { c.id=self.proximo_id; self.proximo_id=self.proximo_id.wrapping_add(1); c.ativo=true; c.dono_pid=dono_pid; return Some(c.id);} } None } pub fn destruir(&mut self,id:u32)->bool{ for c in self.contextos.iter_mut(){ if c.ativo && c.id==id { c.ativo=false; return true; } } false } }
