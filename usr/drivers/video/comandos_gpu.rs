// 18/19/20. Aceleração / comandos / fila
#[derive(Clone, Copy, Debug)] pub enum ComandoGpu { Nop, LimparTela{cor:u32}, Blit{src:u64,dst:u64,bytes:u64}, ApresentarFrame }
#[derive(Clone, Copy, Debug)] pub struct EntradaFilaGpu { pub comando: ComandoGpu, pub contexto_id: u32 }
pub struct FilaComandosGpu { pub fila:[Option<EntradaFilaGpu>;64], pub inicio:usize, pub fim:usize, pub qtd:usize }
impl FilaComandosGpu { pub const fn nova()->Self{Self{fila:[None;64],inicio:0,fim:0,qtd:0}} pub fn enfileirar(&mut self,cmd:EntradaFilaGpu)->bool{ if self.qtd>=self.fila.len(){return false;} self.fila[self.fim]=Some(cmd); self.fim=(self.fim+1)%self.fila.len(); self.qtd+=1; true } pub fn desenfileirar(&mut self)->Option<EntradaFilaGpu>{ if self.qtd==0{return None;} let v=self.fila[self.inicio].take(); self.inicio=(self.inicio+1)%self.fila.len(); self.qtd-=1; v } }
pub struct Aceleracao2D { pub habilitada: bool, pub blits: u64, pub limpezas: u64 }
impl Aceleracao2D { pub const fn nova()->Self{Self{habilitada:true,blits:0,limpezas:0}} }
