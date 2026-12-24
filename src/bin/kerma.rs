//! Kerma - microkernel 100% Rust (RustOS Beta v0.1 mai2).
//!
//! Responsabilidades (microkernel):
//! - Gerenciar memoria.
//! - Agendar processos/threads.
//! - Mediar a comunicacao entre componentes.
//!
//! O que NAO faz (por definicao):
//! - Drivers de dispositivo (rede, video, armazenamento).
//! - Sistemas de arquivos e pilhas de protocolo.
//! - Servicos de alto nivel de criacao/gerencia de processos e politicas complexas.
//!
//! Este binario e carregado pelo bootloader (EFI/BOOT/BOOTX64.EFI) e recebe
//! o controle total apos 3 segundos.

#![no_main]
#![no_std]

extern crate alloc;

use rustos::console::Console;
use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};

const VERSAO: &str = "Kerma Microkernel v0.1 (RustOS Beta v0.1 mai2)";
const MAX_TAREFAS: usize = 4;
const MAX_MSGS: usize = 8;
const TAM_MSG: usize = 64;
const MEM_POOL_BYTES: usize = 64 * 1024; // 64 KiB de pool gerenciado pelo kerma

static mut MEM_POOL: [u8; MEM_POOL_BYTES] = [0; MEM_POOL_BYTES];

/// Estados de tarefa (escalonamento simples).
#[derive(Clone, Copy, PartialEq, Eq)]
enum EstadoTarefa {
    Livre,
    Pronta,
    Rodando,
}

impl EstadoTarefa {
    fn nome(self) -> &'static str {
        match self {
            EstadoTarefa::Livre => "LIVRE",
            EstadoTarefa::Pronta => "PRONTA",
            EstadoTarefa::Rodando => "RODANDO",
        }
    }
}

/// TCB (Thread Control Block) minimalista.
#[derive(Clone, Copy)]
struct Tarefa {
    nome: &'static str,
    estado: EstadoTarefa,
    ticks: u32,
    entry: fn(&mut Kernel),
}

impl Tarefa {
    const fn vazia() -> Self {
        Self {
            nome: "-",
            estado: EstadoTarefa::Livre,
            ticks: 0,
            entry: tarefa_nula,
        }
    }
}

fn tarefa_nula(_k: &mut Kernel) {}

/// Mensagem de IPC.
#[derive(Clone, Copy)]
struct Mensagem {
    de: usize,
    para: usize,
    tamanho: usize,
    dados: [u8; TAM_MSG],
    usada: bool,
}

impl Mensagem {
    const fn vazia() -> Self {
        Self {
            de: 0,
            para: 0,
            tamanho: 0,
            dados: [0u8; TAM_MSG],
            usada: false,
        }
    }
}

/// Porta/caixa de mensagens simples para IPC.
struct Ipc {
    mensagens: [Mensagem; MAX_MSGS],
    enviadas: usize,
    recebidas: usize,
}

impl Ipc {
    const fn novo() -> Self {
        Self {
            mensagens: [Mensagem::vazia(); MAX_MSGS],
            enviadas: 0,
            recebidas: 0,
        }
    }

    fn enviar(&mut self, de: usize, para: usize, dados: &[u8]) -> Result<(), &'static str> {
        for slot in self.mensagens.iter_mut() {
            if !slot.usada {
                slot.usada = true;
                slot.de = de;
                slot.para = para;
                slot.tamanho = core::cmp::min(dados.len(), TAM_MSG);
                slot.dados[..slot.tamanho].copy_from_slice(&dados[..slot.tamanho]);
                self.enviadas += 1;
                return Ok(());
            }
        }
        Err("fila IPC cheia")
    }

    fn receber(&mut self, para: usize, out: &mut [u8; TAM_MSG]) -> Option<(usize, usize)> {
        for slot in self.mensagens.iter_mut() {
            if slot.usada && slot.para == para {
                let de = slot.de;
                let tamanho = slot.tamanho;
                out[..tamanho].copy_from_slice(&slot.dados[..tamanho]);
                slot.usada = false;
                self.recebidas += 1;
                return Some((de, tamanho));
            }
        }
        None
    }
}

/// Gerenciador de memoria simples (bump allocator).
struct GerenciadorMemoria {
    base: usize,
    tamanho: usize,
    usado: usize,
    alocacoes: usize,
}

impl GerenciadorMemoria {
    const fn novo() -> Self {
        Self {
            base: 0,
            tamanho: 0,
            usado: 0,
            alocacoes: 0,
        }
    }

    fn iniciar(&mut self, base: usize, tamanho: usize) {
        self.base = base;
        self.tamanho = tamanho;
        self.usado = 0;
        self.alocacoes = 0;
    }

    fn alocar(&mut self, bytes: usize, align: usize) -> Option<usize> {
        let align = if align == 0 { 1 } else { align };
        let atual = self.base + self.usado;
        let alinhado = (atual + align - 1) & !(align - 1);
        let novo_usado = alinhado + bytes - self.base;
        if novo_usado > self.tamanho {
            return None;
        }
        self.usado = novo_usado;
        self.alocacoes += 1;
        Some(alinhado)
    }

    fn livre(&self) -> usize {
        self.tamanho.saturating_sub(self.usado)
    }
}

/// Escalonador round-robin simples.
struct Escalonador {
    tarefas: [Tarefa; MAX_TAREFAS],
    atual: usize,
    total: usize,
}

impl Escalonador {
    const fn novo() -> Self {
        Self {
            tarefas: [Tarefa::vazia(); MAX_TAREFAS],
            atual: 0,
            total: 0,
        }
    }

    fn adicionar(&mut self, nome: &'static str, entry: fn(&mut Kernel)) -> Option<usize> {
        for (i, slot) in self.tarefas.iter_mut().enumerate() {
            if slot.estado == EstadoTarefa::Livre {
                *slot = Tarefa {
                    nome,
                    estado: EstadoTarefa::Pronta,
                    ticks: 0,
                    entry,
                };
                self.total += 1;
                return Some(i);
            }
        }
        None
    }

    fn proxima(&mut self) -> Option<usize> {
        if self.total == 0 {
            return None;
        }
        for passo in 0..MAX_TAREFAS {
            let idx = (self.atual + passo) % MAX_TAREFAS;
            if self.tarefas[idx].estado == EstadoTarefa::Pronta {
                self.atual = (idx + 1) % MAX_TAREFAS;
                return Some(idx);
            }
        }
        None
    }
}

/// Estado global do microkernel.
struct Kernel {
    memoria: GerenciadorMemoria,
    escalonador: Escalonador,
    ipc: Ipc,
    ciclo: u64,
}

impl Kernel {
    const fn novo() -> Self {
        Self {
            memoria: GerenciadorMemoria::novo(),
            escalonador: Escalonador::novo(),
            ipc: Ipc::novo(),
            ciclo: 0,
        }
    }
}

struct Tela {
    linha: i32,
}

impl Tela {
    fn nova() -> Self {
        Self { linha: 0 }
    }

    fn log(&mut self, console: &mut Console, msg: &str) {
        let y = 10 + self.linha * 12;
        let _ = console.escrever(msg, 10, y);
        self.linha += 1;
    }

    fn log_num(&mut self, console: &mut Console, prefix: &str, valor: usize) {
        let mut buf = [0u8; 96];
        let mut i = 0;
        for b in prefix.as_bytes().iter().take(70) {
            buf[i] = *b;
            i += 1;
        }
        i += fmt_dec(valor, &mut buf[i..]);
        if let Ok(s) = core::str::from_utf8(&buf[..i]) {
            self.log(console, s);
        }
    }
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    let mut console = abrir_conso().expect("falha ao abrir GOP");
    let mut tela = Tela::nova();
    let mut kernel = Kernel::novo();

    tela.log(&mut console, VERSAO);
    tela.log(&mut console, "[BOOT] Controle recebido do EFI/BOOT/BOOTX64.EFI.");
    tela.log(&mut console, "[BOOT] Inicializando microkernel (sem drivers, sem FS)...");

    // 1) Gerenciamento de memoria
    tela.log(&mut console, "[MEM] Iniciando gerenciador de memoria...");
    let base = core::ptr::addr_of!(MEM_POOL) as usize;
    kernel.memoria.iniciar(base, MEM_POOL_BYTES);
    tela.log_num(&mut console, "[MEM] Pool base (bytes addr): ", base);
    tela.log_num(&mut console, "[MEM] Pool tamanho (bytes): ", MEM_POOL_BYTES);
    let a1 = kernel.memoria.alocar(1024, 8);
    let a2 = kernel.memoria.alocar(2048, 16);
    let a3 = kernel.memoria.alocar(4096, 64);
    if let Some(v) = a1 { tela.log_num(&mut console, "[MEM] Alocacao 1 (1KB) @ ", v); }
    if let Some(v) = a2 { tela.log_num(&mut console, "[MEM] Alocacao 2 (2KB) @ ", v); }
    if let Some(v) = a3 { tela.log_num(&mut console, "[MEM] Alocacao 3 (4KB) @ ", v); }
    tela.log_num(&mut console, "[MEM] Alocacoes feitas: ", kernel.memoria.alocacoes);
    tela.log_num(&mut console, "[MEM] Bytes livres: ", kernel.memoria.livre());
    tela.log(&mut console, "[MEM] OK.");

    // 2) IPC
    tela.log(&mut console, "[IPC] Iniciando mediador de comunicacao...");
    let _ = kernel.ipc.enviar(0, 1, b"ola da tarefa0");
    let _ = kernel.ipc.enviar(1, 2, b"ping");
    tela.log_num(&mut console, "[IPC] Mensagens na fila: ", kernel.ipc.enviadas - kernel.ipc.recebidas);
    tela.log(&mut console, "[IPC] Portas/mensagens prontas (sem protocolo de rede). OK.");

    // 3) Escalonador / tarefas
    tela.log(&mut console, "[SCH] Iniciando escalonador de processos/threads...");
    kernel.escalonador.adicionar("idle", tarefa_idle);
    kernel.escalonador.adicionar("svc.mem", tarefa_servico_mem);
    kernel.escalonador.adicionar("svc.ipc", tarefa_servico_ipc);
    tela.log_num(&mut console, "[SCH] Tarefas registradas: ", kernel.escalonador.total);
    tela.log(&mut console, "[SCH] Politica: round-robin simples. OK.");

    // 4) Tomar controle total
    tela.log(&mut console, "[KRN] Saindo dos Boot Services (controle total)...");
    // O console guarda apenas o framebuffer bruto, entao e seguro apos exit.
    let _mm = unsafe { boot::exit_boot_services(None) };
    // Apos exit_boot_services, nao usar servicos de boot/UEFI.
    tela.log(&mut console, "[KRN] Boot Services finalizados. Controle total do kerma.");
    tela.log(&mut console, "[KRN] Sistema rodando. Escalonador ativo.");

    // Loop do microkernel: escalona e executa tarefas para sempre.
    loop {
        kernel.ciclo = kernel.ciclo.wrapping_add(1);
        if let Some(idx) = kernel.escalonador.proxima() {
            kernel.escalonador.tarefas[idx].estado = EstadoTarefa::Rodando;
            let entry = kernel.escalonador.tarefas[idx].entry;
            entry(&mut kernel);
            kernel.escalonador.tarefas[idx].ticks = kernel.escalonador.tarefas[idx].ticks.wrapping_add(1);
            kernel.escalonador.tarefas[idx].estado = EstadoTarefa::Pronta;
        }

        // Atualiza status periodicamente na tela (escrita direta no framebuffer).
        if kernel.ciclo % 2_000_000 == 0 {
            desenhar_status(&mut console, &kernel);
        }
        core::hint::spin_loop();
    }
}

fn desenhar_status(console: &mut Console, k: &Kernel) {
    // Limpa a area de status para evitar sobreposicao/lixo visual.
    console.limpar_faixa(418, 90);

    let mut buf = [b' '; 78];
    let prefix = b"[RUN] ciclo=";
    let mut i = 0;
    for &b in prefix.iter() { buf[i] = b; i += 1; }
    i += fmt_dec(u64_to_usize(k.ciclo), &mut buf[i..]);
    let mid = b" tarefas=";
    for &b in mid.iter() { if i < buf.len() { buf[i]=b; i+=1; } }
    i += fmt_dec(k.escalonador.total, &mut buf[i..]);
    let mid2 = b" ipc(rx/tx)=";
    for &b in mid2.iter() { if i < buf.len() { buf[i]=b; i+=1; } }
    i += fmt_dec(k.ipc.recebidas, &mut buf[i..]);
    if i < buf.len() { buf[i]=b'/'; i+=1; }
    i += fmt_dec(k.ipc.enviadas, &mut buf[i..]);
    let mid3 = b" memlivre=";
    for &b in mid3.iter() { if i < buf.len() { buf[i]=b; i+=1; } }
    i += fmt_dec(k.memoria.livre(), &mut buf[i..]);
    if let Ok(s) = core::str::from_utf8(&buf[..i]) {
        let _ = console.escrever(s, 10, 430);
    }

    let mut y = 446i32;
    let mut idx = 0usize;
    while idx < MAX_TAREFAS {
        let t = k.escalonador.tarefas[idx];
        if t.estado != EstadoTarefa::Livre {
            let mut line = [b' '; 78];
            let mut p = 0usize;
            let tag = b" - ";
            for &b in tag.iter() { line[p]=b; p+=1; }
            for &b in t.nome.as_bytes().iter().take(10) { if p < line.len() { line[p]=b; p+=1; } }
            let sep = b" : ";
            for &b in sep.iter() { if p < line.len() { line[p]=b; p+=1; } }
            for &b in t.estado.nome().as_bytes().iter() { if p < line.len() { line[p]=b; p+=1; } }
            let sep2 = b" ticks=";
            for &b in sep2.iter() { if p < line.len() { line[p]=b; p+=1; } }
            p += fmt_dec(t.ticks as usize, &mut line[p..]);
            if let Ok(s) = core::str::from_utf8(&line[..p]) {
                let _ = console.escrever(s, 10, y);
            }
            y += 12;
        }
        idx += 1;
    }
}

fn u64_to_usize(v: u64) -> usize {
    if v > usize::MAX as u64 { usize::MAX } else { v as usize }
}

fn fmt_dec(mut n: usize, out: &mut [u8]) -> usize {
    let mut tmp = [0u8; 20];
    let mut t = 0;
    if n == 0 {
        tmp[0] = b'0';
        t = 1;
    } else {
        while n > 0 && t < tmp.len() {
            tmp[t] = b'0' + (n % 10) as u8;
            n /= 10;
            t += 1;
        }
    }
    let mut i = 0;
    while t > 0 && i < out.len() {
        out[i] = tmp[t - 1];
        i += 1;
        t -= 1;
    }
    i
}

/// Tarefa idle do kernel.
fn tarefa_idle(_k: &mut Kernel) {
    core::hint::spin_loop();
}

/// Tarefa de servico: demonstra gerenciamento de memoria (consulta).
fn tarefa_servico_mem(k: &mut Kernel) {
    let _livre = k.memoria.livre();
    let _aloc = k.memoria.alocacoes;
}

/// Tarefa de servico: demonstra IPC (consome/encaminha mensagens).
fn tarefa_servico_ipc(k: &mut Kernel) {
    let mut buf = [0u8; TAM_MSG];
    if k.ipc.receber(1, &mut buf).is_some() {
        let _ = k.ipc.enviar(1, 0, b"ack");
    } else if k.ipc.receber(2, &mut buf).is_some() {
        let _ = k.ipc.enviar(2, 0, b"pong");
    } else if k.ciclo % 5_000_000 == 0 {
        let _ = k.ipc.enviar(2, 1, b"heartbeat");
    }
}

/// Abre o protocolo GOP e retorna o console baseado nele.
fn abrir_conso() -> uefi::Result<Console> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
    if let Some(mode) = gop
        .modes()
        .find(|m| matches!(m.info().pixel_format(), PixelFormat::Rgb | PixelFormat::Bgr))
    {
        gop.set_mode(&mode)?;
    }
    Ok(Console::novo_a_partir_do_gop(gop))
}
