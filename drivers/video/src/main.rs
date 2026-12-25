//! Driver de vídeo do RustOS (video.dr) - binário separado (NÃO embutido no usr.esp).
//!
//! O GOP pertence ao Kerma (microkernel). O Kerma publica o handoff de framebuffer.
//! Este driver é carregado pelo usr.esp a partir de /usr/rustfs/drivers/video.dr e
//! executado como binário separado para desenhar na tela.

#![no_main]
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use rustos::console::{Console, FormatoPixel};
use rustos::video::{self, VideoHandoff};
use uefi::prelude::*;

const VERSAO: &str = "RustOS Beta v0.1 mai5";

// ------------------------- util: portas x86 (PCI) -------------------------
#[inline(always)]
unsafe fn outl(port: u16, val: u32) {
    unsafe { core::arch::asm!("out dx, eax", in("dx") port, in("eax") val, options(nomem, nostack, preserves_flags)); }
}
#[inline(always)]
unsafe fn inl(port: u16) -> u32 {
    let val: u32;
    unsafe { core::arch::asm!("in eax, dx", in("dx") port, out("eax") val, options(nomem, nostack, preserves_flags)); }
    val
}

// 1/2. PCI / identificação GPU
#[derive(Clone, Copy, Debug)]
pub struct DispositivoPci { pub bus: u8, pub device: u8, pub function: u8, pub vendor_id: u16, pub device_id: u16, pub class_code: u8, pub subclass: u8, pub prog_if: u8 }
pub fn pci_ler_config(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    let addr = (1u32 << 31) | ((bus as u32) << 16) | ((device as u32) << 11) | ((function as u32) << 8) | ((offset as u32) & 0xFC);
    unsafe { outl(0xCF8, addr); inl(0xCFC) }
}
pub fn detectar_gpus_pci() -> Vec<DispositivoPci> {
    let mut gpus = Vec::new();
    for bus in 0u16..64u16 {
        for dev in 0u8..32u8 {
            let vend_dev = pci_ler_config(bus as u8, dev, 0, 0x00);
            let vendor = (vend_dev & 0xFFFF) as u16;
            if vendor == 0xFFFF { continue; }
            let header = ((pci_ler_config(bus as u8, dev, 0, 0x0C) >> 16) & 0xFF) as u8;
            let max_func: u8 = if (header & 0x80) != 0 { 8 } else { 1 };
            for func in 0u8..max_func {
                let vd = pci_ler_config(bus as u8, dev, func, 0x00);
                let vendor_id = (vd & 0xFFFF) as u16;
                if vendor_id == 0xFFFF { continue; }
                let device_id = ((vd >> 16) & 0xFFFF) as u16;
                let class_rev = pci_ler_config(bus as u8, dev, func, 0x08);
                let class_code = ((class_rev >> 24) & 0xFF) as u8;
                let subclass = ((class_rev >> 16) & 0xFF) as u8;
                let prog_if = ((class_rev >> 8) & 0xFF) as u8;
                if class_code == 0x03 { gpus.push(DispositivoPci { bus: bus as u8, device: dev, function: func, vendor_id, device_id, class_code, subclass, prog_if }); }
            }
        }
    }
    gpus
}
pub fn nome_fabricante(vendor_id: u16) -> &'static str { match vendor_id { 0x1234=>"QEMU/Bochs",0x15AD=>"VMware",0x1AF4=>"Red Hat (virtio)",0x8086=>"Intel",0x10DE=>"NVIDIA",0x1002=>"AMD/ATI",0x80EE=>"VirtualBox", _=>"Desconhecido" } }
pub fn nome_modelo(vendor_id: u16, device_id: u16) -> &'static str { match (vendor_id, device_id) { (0x1234,0x1111)=>"QEMU VGA",(0x15AD,0x0405)=>"VMware SVGA II",(0x1AF4,0x1050)=>"Virtio GPU",(0x80EE,0xBEEF)=>"VirtualBox VGA", _=>"GPU genérica" } }

// 5/6. VRAM / mapeamento
#[derive(Clone, Copy, Debug)]
pub struct RegiaoVram { pub base: u64, pub tamanho: u64, pub mapeada: bool }
pub struct GerenciadorVram { pub regiao: RegiaoVram, pub cursor: u64 }
impl GerenciadorVram {
    pub fn novo(base: u64, tamanho: u64) -> Self { Self { regiao: RegiaoVram { base, tamanho, mapeada: true }, cursor: 0 } }
    pub fn alocar(&mut self, bytes: u64, alinhamento: u64) -> Option<u64> { let a = if alinhamento==0 {1} else {alinhamento}; let inicio=(self.cursor+(a-1))&!(a-1); let fim=inicio.checked_add(bytes)?; if fim>self.regiao.tamanho {return None;} self.cursor=fim; Some(self.regiao.base+inicio) }
}

// 8. formatos de pixel
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatoPixelDrv { Rgb, Bgr, Bitmask, BltOnly }
impl FormatoPixelDrv {
    pub fn de_handoff(f: u32) -> Self { match FormatoPixel::de_u32(f) { FormatoPixel::Rgb=>Self::Rgb, FormatoPixel::Bgr=>Self::Bgr, FormatoPixel::Bitmask=>Self::Bitmask, FormatoPixel::BltOnly=>Self::BltOnly } }
    pub fn para_console(self) -> FormatoPixel { match self { Self::Rgb=>FormatoPixel::Rgb, Self::Bgr=>FormatoPixel::Bgr, Self::Bitmask=>FormatoPixel::Bitmask, Self::BltOnly=>FormatoPixel::BltOnly } }
    pub fn bytes_por_pixel(&self) -> usize { 4 }
}

// 9. modos
#[derive(Clone, Copy, Debug)]
pub struct ModoVideo { pub largura: u32, pub altura: u32, pub stride_pixels: u32, pub formato: FormatoPixelDrv }

// 10/11. monitor/saída
#[derive(Clone, Copy, Debug)]
pub struct Monitor { pub id: u8, pub conectado: bool, pub largura_nativa: u32, pub altura_nativa: u32, pub nome: &'static str }
#[derive(Clone, Copy, Debug)]
pub enum TipoSaida { FramebufferInterno, DisplayPort, Hdmi, Vga, Desconhecida }
#[derive(Clone, Copy, Debug)]
pub struct SaidaVideo { pub tipo: TipoSaida, pub ativa: bool, pub monitor: Monitor }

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

// 15. VSync
#[derive(Clone, Copy, Debug)] pub struct Vsync { pub habilitado: bool, pub intervalos: u64 }
impl Vsync { pub const fn novo()->Self{Self{habilitado:false,intervalos:0}} pub fn habilitar(&mut self){self.habilitado=true;} pub fn desabilitar(&mut self){self.habilitado=false;} pub fn aguardar(&mut self){ if !self.habilitado {return;} for _ in 0..200_000 { core::hint::spin_loop(); } self.intervalos+=1; } }

// 16. Interrupções GPU
#[derive(Clone, Copy, Debug)] pub struct GerenciadorInterrupcoesGpu { pub habilitadas: bool, pub tratadas: u64, pub pendentes: u32 }
impl GerenciadorInterrupcoesGpu { pub const fn novo()->Self{Self{habilitadas:false,tratadas:0,pendentes:0}} pub fn habilitar(&mut self){self.habilitadas=true;} pub fn desabilitar(&mut self){self.habilitadas=false;} pub fn registrar(&mut self){ if self.habilitadas { self.pendentes=self.pendentes.saturating_add(1); } } pub fn tratar_pendentes(&mut self){ self.tratadas+=self.pendentes as u64; self.pendentes=0; } }

// 17. DMA
#[derive(Clone, Copy, Debug)] pub struct TransferenciaDma { pub origem:u64, pub destino:u64, pub tamanho:u64, pub concluida:bool }
pub struct GerenciadorDma { pub ativo: bool, pub transferencias: u64 }
impl GerenciadorDma { pub const fn novo()->Self{Self{ativo:true,transferencias:0}} pub fn iniciar(&mut self, origem:u64,destino:u64,tamanho:u64)->TransferenciaDma { if self.ativo && tamanho>0 && origem!=0 && destino!=0 { unsafe{ core::ptr::copy_nonoverlapping(origem as *const u8, destino as *mut u8, tamanho as usize); } self.transferencias+=1; TransferenciaDma{origem,destino,tamanho,concluida:true} } else { TransferenciaDma{origem,destino,tamanho,concluida:false} } } }

// 18/19/20. Aceleração / comandos / fila
#[derive(Clone, Copy, Debug)] pub enum ComandoGpu { Nop, LimparTela{cor:u32}, Blit{src:u64,dst:u64,bytes:u64}, ApresentarFrame }
#[derive(Clone, Copy, Debug)] pub struct EntradaFilaGpu { pub comando: ComandoGpu, pub contexto_id: u32 }
pub struct FilaComandosGpu { pub fila:[Option<EntradaFilaGpu>;64], pub inicio:usize, pub fim:usize, pub qtd:usize }
impl FilaComandosGpu { pub const fn nova()->Self{Self{fila:[None;64],inicio:0,fim:0,qtd:0}} pub fn enfileirar(&mut self,cmd:EntradaFilaGpu)->bool{ if self.qtd>=self.fila.len(){return false;} self.fila[self.fim]=Some(cmd); self.fim=(self.fim+1)%self.fila.len(); self.qtd+=1; true } pub fn desenfileirar(&mut self)->Option<EntradaFilaGpu>{ if self.qtd==0{return None;} let v=self.fila[self.inicio].take(); self.inicio=(self.inicio+1)%self.fila.len(); self.qtd-=1; v } }
pub struct Aceleracao2D { pub habilitada: bool, pub blits: u64, pub limpezas: u64 }
impl Aceleracao2D { pub const fn nova()->Self{Self{habilitada:true,blits:0,limpezas:0}} }

// 21. Contextos gráficos
#[derive(Clone, Copy, Debug)] pub struct ContextoGrafico { pub id:u32, pub ativo:bool, pub dono_pid:u32 }
pub struct GerenciadorContextos { pub contextos:[ContextoGrafico;8], pub proximo_id:u32 }
impl GerenciadorContextos { pub const fn novo()->Self{Self{contextos:[ContextoGrafico{id:0,ativo:false,dono_pid:0};8],proximo_id:1}} pub fn criar(&mut self,dono_pid:u32)->Option<u32>{ for c in self.contextos.iter_mut(){ if !c.ativo { c.id=self.proximo_id; self.proximo_id=self.proximo_id.wrapping_add(1); c.ativo=true; c.dono_pid=dono_pid; return Some(c.id);} } None } pub fn destruir(&mut self,id:u32)->bool{ for c in self.contextos.iter_mut(){ if c.ativo && c.id==id { c.ativo=false; return true; } } false } }

// 22. Energia
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum EstadoEnergiaGpu { D0Ativo, D1Ocioso, D2Suspenso, D3Desligado }
pub struct GerenciadorEnergiaGpu { pub estado: EstadoEnergiaGpu }
impl GerenciadorEnergiaGpu { pub const fn novo()->Self{Self{estado:EstadoEnergiaGpu::D0Ativo}} pub fn definir(&mut self,e:EstadoEnergiaGpu){ self.estado=e; } }

// 23. Erros/recuperação
#[derive(Clone, Copy, Debug)] pub enum ErroGpu { Nenhum, HandoffInvalido, FramebufferInvalido, PciSemDispositivo, ComandoInvalido, FalhaDma }
pub struct GerenciadorErrosGpu { pub ultimo_erro: ErroGpu, pub recuperacoes: u32 }
impl GerenciadorErrosGpu { pub const fn novo()->Self{Self{ultimo_erro:ErroGpu::Nenhum,recuperacoes:0}} pub fn registrar(&mut self,e:ErroGpu){self.ultimo_erro=e;} pub fn recuperar(&mut self){ self.ultimo_erro=ErroGpu::Nenhum; self.recuperacoes=self.recuperacoes.saturating_add(1); } }

// 24. Hotplug
#[derive(Clone, Copy, Debug)] pub struct EventoHotplug { pub conectado: bool, pub dispositivo: Option<DispositivoPci> }
pub struct GerenciadorHotplug { pub ultimo_scan: usize }
impl GerenciadorHotplug { pub const fn novo()->Self{Self{ultimo_scan:0}} pub fn verificar(&mut self, atuais:&[DispositivoPci])->EventoHotplug{ let atual=atuais.len(); let ev = if atual>self.ultimo_scan { EventoHotplug{conectado:true, dispositivo:atuais.last().copied()} } else { EventoHotplug{conectado:false, dispositivo:None} }; self.ultimo_scan=atual; ev } }

// 25. Comunicação com subsistema gráfico do SO
#[derive(Clone, Copy, Debug)] pub enum MensagemGrafica { RegistrarDriver, SolicitarFramebuffer, Apresentar, DefinirModo{largura:u32,altura:u32} }
pub struct CanalSubsistemaGrafico { pub registrado: bool, pub ult_msg: Option<MensagemGrafica> }
impl CanalSubsistemaGrafico { pub const fn novo()->Self{Self{registrado:false,ult_msg:None}} pub fn enviar(&mut self,msg:MensagemGrafica){ self.ult_msg=Some(msg); if matches!(msg, MensagemGrafica::RegistrarDriver) { self.registrado=true; } } }

// Driver principal
pub struct DriverVideo {
    pub nome: &'static str,
    pub inicializado: bool,
    pub gpu: Option<DispositivoPci>,
    pub gpus: Vec<DispositivoPci>,
    pub vram: GerenciadorVram,
    pub modo: ModoVideo,
    pub monitor: Monitor,
    pub saida: SaidaVideo,
    pub buffers: BuffersGraficos,
    pub vsync: Vsync,
    pub interrupcoes: GerenciadorInterrupcoesGpu,
    pub dma: GerenciadorDma,
    pub aceleracao: Aceleracao2D,
    pub fila: FilaComandosGpu,
    pub contextos: GerenciadorContextos,
    pub energia: GerenciadorEnergiaGpu,
    pub erros: GerenciadorErrosGpu,
    pub hotplug: GerenciadorHotplug,
    pub canal_so: CanalSubsistemaGrafico,
    pub console: Console,
    pub handoff: VideoHandoff,
}
impl DriverVideo {
    pub fn inicializar_do_handoff() -> Result<Self, ErroGpu> {
        let handoff = unsafe { video::obter() }.ok_or(ErroGpu::HandoffInvalido)?;
        if !handoff.valido() || handoff.fb_base == 0 { return Err(ErroGpu::FramebufferInvalido); }
        let gpus = detectar_gpus_pci();
        let gpu = gpus.first().copied();
        let formato = FormatoPixelDrv::de_handoff(handoff.formato);
        let modo = ModoVideo { largura: handoff.largura, altura: handoff.altura, stride_pixels: handoff.stride_pixels, formato };
        let vram = GerenciadorVram::novo(handoff.fb_base, handoff.fb_size);
        let monitor = Monitor { id:0, conectado:true, largura_nativa:handoff.largura, altura_nativa:handoff.altura, nome:"Display Primário (handoff Kerma/GOP)" };
        let saida = SaidaVideo { tipo: TipoSaida::FramebufferInterno, ativa:true, monitor };
        let buffers = BuffersGraficos::novo_single(handoff.fb_base as *mut u8, handoff.largura, handoff.altura, handoff.stride_pixels, formato.bytes_por_pixel());
        let console = Console::novo_a_partir_de_framebuffer(handoff.fb_base, handoff.fb_size as usize, handoff.largura as usize, handoff.altura as usize, handoff.stride_pixels as usize, formato.para_console());
        let mut drv = Self { nome:"RustOS Video Driver (video.dr)", inicializado:true, gpu, gpus, vram, modo, monitor, saida, buffers, vsync:Vsync::novo(), interrupcoes:GerenciadorInterrupcoesGpu::novo(), dma:GerenciadorDma::novo(), aceleracao:Aceleracao2D::nova(), fila:FilaComandosGpu::nova(), contextos:GerenciadorContextos::novo(), energia:GerenciadorEnergiaGpu::novo(), erros:GerenciadorErrosGpu::novo(), hotplug:GerenciadorHotplug::novo(), canal_so:CanalSubsistemaGrafico::novo(), console, handoff };
        drv.interrupcoes.habilitar();
        drv.contextos.criar(rustos::ipc::PID_USR);
        drv.hotplug.ultimo_scan = drv.gpus.len();
        drv.canal_so.enviar(MensagemGrafica::RegistrarDriver);
        drv.canal_so.enviar(MensagemGrafica::SolicitarFramebuffer);
        Ok(drv)
    }
    pub fn ler_registro_gpu(&self, offset:u8)->Option<u32>{ let g=self.gpu?; Some(pci_ler_config(g.bus,g.device,g.function,offset)) }
    pub fn modo_atual(&self)->ModoVideo{ self.modo }
    pub fn listar_modos(&self)->[ModoVideo;1]{ [self.modo] }
    pub fn configurar_saida(&mut self,tipo:TipoSaida){ self.saida.tipo=tipo; self.saida.ativa=true; }
    pub fn ativar_double_buffer(&mut self){ self.buffers.configurar_double(); }
    pub fn ativar_triple_buffer(&mut self){ self.buffers.configurar_triple(); }
    pub fn usar_single_buffer(&mut self){ self.buffers.modo=ModoBuffer::Single; self.buffers.back.clear(); self.buffers.back2.clear(); }
    pub fn definir_vsync(&mut self, habilitado:bool){ if habilitado { self.vsync.habilitar(); } else { self.vsync.desabilitar(); } }
    pub fn submeter_comando(&mut self, comando:ComandoGpu)->bool{ let ctx=self.contextos.contextos.iter().find(|c|c.ativo).map(|c|c.id).unwrap_or(0); self.fila.enfileirar(EntradaFilaGpu{comando, contexto_id:ctx}) }
    pub fn processar_fila(&mut self){ while let Some(e)=self.fila.desenfileirar(){ self.executar_comando(e.comando); } }
    fn executar_comando(&mut self, cmd:ComandoGpu){ match cmd { ComandoGpu::Nop=>{}, ComandoGpu::LimparTela{cor}=>{ if self.aceleracao.habilitada { let (ptr,len)=self.buffers.buffer_desenho(); let fb=unsafe{core::slice::from_raw_parts_mut(ptr,len)}; let b=[(cor&0xFF) as u8, ((cor>>8)&0xFF) as u8, ((cor>>16)&0xFF) as u8, ((cor>>24)&0xFF) as u8]; let mut i=0; while i+3<fb.len(){ fb[i]=b[0]; fb[i+1]=b[1]; fb[i+2]=b[2]; fb[i+3]=b[3]; i+=4; } self.aceleracao.limpezas+=1; } }, ComandoGpu::Blit{src,dst,bytes}=>{ if self.aceleracao.habilitada { let _=self.dma.iniciar(src,dst,bytes); self.aceleracao.blits+=1; } }, ComandoGpu::ApresentarFrame=>{ self.apresentar(); } } }
    pub fn apresentar(&mut self){ self.vsync.aguardar(); self.buffers.swap(); self.canal_so.enviar(MensagemGrafica::Apresentar); }
    pub fn recuperar_de_erro(&mut self){ self.fila=FilaComandosGpu::nova(); self.dma.ativo=true; self.erros.recuperar(); }
    pub fn verificar_hotplug(&mut self)->EventoHotplug{ let atuais=detectar_gpus_pci(); let ev=self.hotplug.verificar(&atuais); self.gpus=atuais; self.gpu=self.gpus.first().copied(); ev }
    pub fn definir_energia(&mut self, estado:EstadoEnergiaGpu){ self.energia.definir(estado); }
    pub fn limpar_tela(&mut self){ self.console.limpar(); }
    pub fn escrever(&mut self, texto:&str, x:i32, y:i32){ let _ = self.console.escrever(texto,x,y); }
}

#[entry]
fn main() -> Status {
    // Não reinicializa serviços UEFI: o usr.esp (maestro) já inicializou.
    // O driver usa apenas o handoff de framebuffer + I/O de portas.

    let mut video = match DriverVideo::inicializar_do_handoff() {
        Ok(v) => v,
        Err(_) => { loop { core::hint::spin_loop(); } }
    };

    // Desenho final via driver de vídeo (separado do usr.esp).
    video.limpar_tela();
    video.escrever(VERSAO, 10, 10);

    loop {
        video.processar_fila();
        core::hint::spin_loop();
    }
}
