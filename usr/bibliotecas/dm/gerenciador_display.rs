use alloc::vec::Vec;
use crate::video;
use crate::canal_driver_video::{CanalDriverVideo, MsgDriverVideo};
use crate::canal_graphics_engine::{CanalGraphicsEngine, MsgGraphicsEngine};
use crate::eventos_video::{EventoVideo, TipoEventoVideo};
use crate::modos_video::ModoVideo;
use crate::monitores::{EstadoConexao, Monitor, TipoConexao};
use crate::orientacao::Orientacao;

// --------------------------- Display Manager ---------------------------
pub struct DisplayManager {
    pub monitores: Vec<Monitor>,
    pub modos: Vec<ModoVideo>,
    pub saida_ativa: TipoConexao,
    pub monitor_principal: u8,
    pub orientacao: Orientacao,
    pub eventos: Vec<EventoVideo>,
    pub canal_driver: CanalDriverVideo,
    pub canal_ge: CanalGraphicsEngine,
    pub inicializado: bool,
}

impl DisplayManager {
    pub fn novo() -> Self {
        Self {
            monitores: Vec::new(),
            modos: Vec::new(),
            saida_ativa: TipoConexao::Interna,
            monitor_principal: 0,
            orientacao: Orientacao::Paisagem,
            eventos: Vec::new(),
            canal_driver: CanalDriverVideo::novo(),
            canal_ge: CanalGraphicsEngine::novo(),
            inicializado: false,
        }
    }

    // 1. Detecção de monitores (a partir do handoff do Kerma / framebuffer ativo)
    pub fn detectar_monitores(&mut self) {
        self.monitores.clear();
        if let Some(h) = unsafe { video::obter() } {
            if h.valido() {
                let m = Monitor {
                    id: 0,
                    estado: EstadoConexao::Conectado,
                    conexao: TipoConexao::Interna,
                    largura_nativa: h.largura,
                    altura_nativa: h.altura,
                    taxa_hz: 60,
                    principal: true,
                    nome: [0; 32],
                    nome_len: 0,
                }.com_nome(b"Monitor Principal (handoff)");
                self.monitores.push(m);
                self.monitor_principal = 0;
                return;
            }
        }
        // fallback: monitor genérico
        let m = Monitor {
            id: 0,
            estado: EstadoConexao::Conectado,
            conexao: TipoConexao::Desconhecida,
            largura_nativa: 1024,
            altura_nativa: 768,
            taxa_hz: 60,
            principal: true,
            nome: [0; 32],
            nome_len: 0,
        }.com_nome(b"Monitor Generico");
        self.monitores.push(m);
        self.monitor_principal = 0;
    }

    // 2. Identificação dos monitores conectados
    pub fn identificar_conectados(&self) -> Vec<u8> {
        let mut ids = Vec::new();
        for m in self.monitores.iter() {
            if m.estado == EstadoConexao::Conectado { ids.push(m.id); }
        }
        ids
    }

    // 3. Gerenciamento de múltiplos monitores
    pub fn adicionar_monitor(&mut self, mut monitor: Monitor) {
        // evita ids duplicados
        for m in self.monitores.iter() {
            if m.id == monitor.id { return; }
        }
        if self.monitores.is_empty() { monitor.principal = true; self.monitor_principal = monitor.id; }
        self.monitores.push(monitor);
    }

    pub fn remover_monitor(&mut self, id: u8) {
        self.monitores.retain(|m| m.id != id);
        if self.monitor_principal == id {
            if let Some(m) = self.monitores.first_mut() { m.principal = true; self.monitor_principal = m.id; }
        }
    }

    pub fn listar_monitores(&self) -> &Vec<Monitor> { &self.monitores }

    // 4. Gerenciamento de resoluções
    pub fn definir_resolucao(&mut self, monitor_id: u8, largura: u32, altura: u32) -> bool {
        for m in self.monitores.iter_mut() {
            if m.id == monitor_id {
                m.largura_nativa = largura;
                m.altura_nativa = altura;
                self.emitir_evento(TipoEventoVideo::ModoAlterado, monitor_id);
                return true;
            }
        }
        false
    }

    pub fn resolucao_atual(&self, monitor_id: u8) -> Option<(u32, u32)> {
        for m in self.monitores.iter() {
            if m.id == monitor_id { return Some((m.largura_nativa, m.altura_nativa)); }
        }
        None
    }

    // 5. Gerenciamento de taxas de atualização
    pub fn definir_taxa_atualizacao(&mut self, monitor_id: u8, taxa_hz: u32) -> bool {
        for m in self.monitores.iter_mut() {
            if m.id == monitor_id { m.taxa_hz = taxa_hz; return true; }
        }
        false
    }

    // 6. Gerenciamento de conexões HDMI, DisplayPort e VGA
    pub fn definir_conexao(&mut self, monitor_id: u8, conexao: TipoConexao) -> bool {
        for m in self.monitores.iter_mut() {
            if m.id == monitor_id { m.conexao = conexao; return true; }
        }
        false
    }

    pub fn monitores_por_conexao(&self, conexao: TipoConexao) -> Vec<u8> {
        let mut ids = Vec::new();
        for m in self.monitores.iter() {
            if m.conexao == conexao && m.estado == EstadoConexao::Conectado { ids.push(m.id); }
        }
        ids
    }

    // 7. Seleção da saída de vídeo
    pub fn selecionar_saida(&mut self, conexao: TipoConexao) {
        self.saida_ativa = conexao;
        self.canal_driver.enviar(MsgDriverVideo::SelecionarSaida);
        self.emitir_evento(TipoEventoVideo::SaidaAlterada, self.monitor_principal);
    }

    // 8. Configuração do monitor principal
    pub fn definir_monitor_principal(&mut self, monitor_id: u8) -> bool {
        let mut encontrado = false;
        for m in self.monitores.iter_mut() {
            if m.id == monitor_id { encontrado = true; break; }
        }
        if !encontrado { return false; }
        for m in self.monitores.iter_mut() { m.principal = m.id == monitor_id; }
        self.monitor_principal = monitor_id;
        self.canal_ge.enviar(MsgGraphicsEngine::NotificarMonitorPrincipal);
        self.emitir_evento(TipoEventoVideo::SaidaAlterada, monitor_id);
        true
    }

    // 9. Detecção de conexão e desconexão
    pub fn detectar_hotplug(&mut self) {
        // Por debaixo dos panos: verifica se o handoff ainda é válido (monitor primário)
        let handoff_ok = unsafe { video::obter() }.map(|h| h.valido()).unwrap_or(false);
        let mut mudou = false;
        for m in self.monitores.iter_mut() {
            if m.id == 0 {
                let novo = if handoff_ok { EstadoConexao::Conectado } else { EstadoConexao::Desconectado };
                if novo != m.estado {
                    m.estado = novo;
                    mudou = true;
                    let tipo = if novo == EstadoConexao::Conectado { TipoEventoVideo::MonitorConectado } else { TipoEventoVideo::MonitorDesconectado };
                    self.eventos.push(EventoVideo { tipo, monitor_id: 0 });
                }
            }
        }
        if mudou { self.canal_driver.enviar(MsgDriverVideo::AtualizarHotplug); }
    }

    // 10. Gerenciamento de modos de vídeo
    pub fn carregar_modos(&mut self) {
        self.modos.clear();
        if let Some(h) = unsafe { video::obter() } {
            if h.valido() {
                self.modos.push(ModoVideo::novo(h.largura, h.altura, 60, 32));
            }
        }
        // modos comuns (fallback/lista base)
        let comuns = [
            ModoVideo::novo(1024, 768, 60, 32),
            ModoVideo::novo(1280, 720, 60, 32),
            ModoVideo::novo(1366, 768, 60, 32),
            ModoVideo::novo(1920, 1080, 60, 32),
        ];
        for m in comuns.iter().copied() {
            if !self.modos.iter().any(|x| x.largura == m.largura && x.altura == m.altura && x.taxa_hz == m.taxa_hz) {
                self.modos.push(m);
            }
        }
        self.canal_driver.enviar(MsgDriverVideo::ConsultarModos);
    }

    pub fn selecionar_modo(&mut self, modo: ModoVideo) -> bool {
        let suportado = self.modos.iter().any(|m| *m == modo);
        if !suportado { return false; }
        self.canal_driver.solicitar_modo(modo);
        let _ = self.definir_resolucao(self.monitor_principal, modo.largura, modo.altura);
        let _ = self.definir_taxa_atualizacao(self.monitor_principal, modo.taxa_hz);
        self.canal_ge.enviar(MsgGraphicsEngine::NotificarResolucao);
        true
    }

    // 11. Configuração de orientação da tela
    pub fn definir_orientacao(&mut self, orientacao: Orientacao) {
        self.orientacao = orientacao;
        self.canal_ge.enviar(MsgGraphicsEngine::NotificarOrientacao);
        self.emitir_evento(TipoEventoVideo::OrientacaoAlterada, self.monitor_principal);
    }

    // 12. Comunicação com o driver de vídeo
    pub fn sincronizar_driver_video(&mut self) {
        // por debaixo dos panos: canal pronto para falar com video.dr
        self.canal_driver.conectado = true;
        self.canal_driver.enviar(MsgDriverVideo::ConsultarModos);
    }

    // 13. Comunicação com o Graphics Engine
    pub fn sincronizar_graphics_engine(&mut self) {
        self.canal_ge.sincronizar_rge();
        if self.canal_ge.conectado {
            self.canal_ge.enviar(MsgGraphicsEngine::NotificarResolucao);
        }
    }

    // 14. Notificação de eventos de vídeo
    pub fn emitir_evento(&mut self, tipo: TipoEventoVideo, monitor_id: u8) {
        self.eventos.push(EventoVideo { tipo, monitor_id });
    }

    pub fn drenar_eventos(&mut self) -> Vec<EventoVideo> {
        let mut out = Vec::new();
        core::mem::swap(&mut out, &mut self.eventos);
        out
    }
}
