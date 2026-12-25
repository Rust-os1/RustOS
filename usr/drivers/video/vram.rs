// 5/6. VRAM / mapeamento
#[derive(Clone, Copy, Debug)]
pub struct RegiaoVram { pub base: u64, pub tamanho: u64, pub mapeada: bool }
pub struct GerenciadorVram { pub regiao: RegiaoVram, pub cursor: u64 }
impl GerenciadorVram {
    pub fn novo(base: u64, tamanho: u64) -> Self { Self { regiao: RegiaoVram { base, tamanho, mapeada: true }, cursor: 0 } }
    pub fn alocar(&mut self, bytes: u64, alinhamento: u64) -> Option<u64> { let a = if alinhamento==0 {1} else {alinhamento}; let inicio=(self.cursor+(a-1))&!(a-1); let fim=inicio.checked_add(bytes)?; if fim>self.regiao.tamanho {return None;} self.cursor=fim; Some(self.regiao.base+inicio) }
}
