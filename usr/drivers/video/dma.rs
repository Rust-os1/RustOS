// 17. DMA
#[derive(Clone, Copy, Debug)] pub struct TransferenciaDma { pub origem:u64, pub destino:u64, pub tamanho:u64, pub concluida:bool }
pub struct GerenciadorDma { pub ativo: bool, pub transferencias: u64 }
impl GerenciadorDma { pub const fn novo()->Self{Self{ativo:true,transferencias:0}} pub fn iniciar(&mut self, origem:u64,destino:u64,tamanho:u64)->TransferenciaDma { if self.ativo && tamanho>0 && origem!=0 && destino!=0 { unsafe{ core::ptr::copy_nonoverlapping(origem as *const u8, destino as *mut u8, tamanho as usize); } self.transferencias+=1; TransferenciaDma{origem,destino,tamanho,concluida:true} } else { TransferenciaDma{origem,destino,tamanho,concluida:false} } } }
