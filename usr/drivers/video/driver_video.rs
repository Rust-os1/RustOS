use alloc::vec::Vec;
use crate::console::Console;
use crate::video::{self, VideoHandoff};
use crate::buffers_graficos::{BuffersGraficos, ModoBuffer};
use crate::canal_so::{CanalSubsistemaGrafico, MensagemGrafica};
use crate::comandos_gpu::{Aceleracao2D, ComandoGpu, EntradaFilaGpu, FilaComandosGpu};
use crate::contextos_graficos::GerenciadorContextos;
use crate::dma::GerenciadorDma;
use crate::energia_gpu::{EstadoEnergiaGpu, GerenciadorEnergiaGpu};
use crate::erros_gpu::{ErroGpu, GerenciadorErrosGpu};
use crate::formato_pixel::FormatoPixelDrv;
use crate::hotplug::{EventoHotplug, GerenciadorHotplug};
use crate::interrupcoes_gpu::GerenciadorInterrupcoesGpu;
use crate::modo_video::ModoVideo;
use crate::monitor_saida::{Monitor, SaidaVideo, TipoSaida};
use crate::portas_pci::{detectar_gpus_pci, pci_ler_config, DispositivoPci};
use crate::vram::GerenciadorVram;
use crate::vsync::Vsync;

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
        drv.contextos.criar(crate::ipc::PID_USR);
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
