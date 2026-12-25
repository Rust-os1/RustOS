use alloc::vec;
use alloc::vec::Vec;

// 12/13/14. buffers
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModoBuffer { Single, Double, Triple }
pub struct BuffersGraficos { pub modo: ModoBuffer, pub largura: u32, pub altura: u32, pub stride_pixels: u32, pub bpp: usize, pub front: *mut u8, pub back: Vec<u8>, pub back2: Vec<u8> }
impl BuffersGraficos {
    pub fn novo_single(front:*mut u8, largura:u32, altura:u32, stride_pixels:u32, bpp:usize)->Self{ Self{ modo:ModoBuffer::Single, largura, altura, stride_pixels, bpp, front, back:Vec::new(), back2:Vec::new() } }
    pub fn configurar_double(&mut self){ let bytes=(self.stride_pixels as usize)*(self.altura as usize)*self.bpp; self.back=vec![0u8;bytes]; self.back2.clear(); self.modo=ModoBuffer::Double; }
    pub fn configurar_triple(&mut self){ let bytes=(self.stride_pixels as usize)*(self.altura as usize)*self.bpp; self.back=vec![0u8;bytes]; self.back2=vec![0u8;bytes]; self.modo=ModoBuffer::Triple; }
    pub fn buffer_desenho(&mut self)->(*mut u8, usize){ match self.modo { ModoBuffer::Single=>{ let bytes=(self.stride_pixels as usize)*(self.altura as usize)*self.bpp; (self.front,bytes) }, ModoBuffer::Double=>{ let len=self.back.len(); (self.back.as_mut_ptr(),len) }, ModoBuffer::Triple=>{ let len=self.back2.len(); (self.back2.as_mut_ptr(),len) } } }
    pub fn swap(&mut self){ match self.modo { ModoBuffer::Single=>{}, ModoBuffer::Double=>{ let bytes=self.back.len(); let front=unsafe{core::slice::from_raw_parts_mut(self.front,bytes)}; front.copy_from_slice(&self.back); }, ModoBuffer::Triple=>{ let bytes=self.back.len().min(self.back2.len()); if bytes>0 { self.back[..bytes].copy_from_slice(&self.back2[..bytes]); let front=unsafe{core::slice::from_raw_parts_mut(self.front,bytes)}; front.copy_from_slice(&self.back); } } } }
}
