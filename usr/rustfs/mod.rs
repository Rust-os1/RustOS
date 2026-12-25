//! RustFS - sistema de arquivos simples do RustOS, montado em RAM.

extern crate alloc;

pub mod arquivo;
pub mod volume;

pub use arquivo::Arquivo;
pub use volume::Volume;

/// Inicializa e monta um volume RustFS vazio em RAM.
pub fn inicializar_em_ram() -> Volume {
    let mut v = Volume::novo();
    v.montar();
    v
}
