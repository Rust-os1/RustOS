// Padrão de janela para apps RustOS (.app)
// Fornece: barra de título, botões minimizar/maximizar/fechar e redimensionamento.

#[derive(Clone, Copy)]
pub struct JanelaPadrao {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub min_w: i32,
    pub min_h: i32,
    pub maximizada: bool,
    pub minimizada: bool,
    pub arrastando: bool,
    pub redimensionando: bool,
    drag_dx: i32,
    drag_dy: i32,
    resize_sx: i32,
    resize_sy: i32,
    resize_sw: i32,
    resize_sh: i32,
    restore_x: i32,
    restore_y: i32,
    restore_w: i32,
    restore_h: i32,
}

pub struct AcaoJanela {
    pub fechar: bool,
    pub alternou_minimizar: bool,
    pub alternou_maximizar: bool,
    pub mudou: bool,
}

impl JanelaPadrao {
    pub fn nova(x:i32,y:i32,w:i32,h:i32) -> Self {
        Self { x,y,w,h,min_w:420,min_h:300,maximizada:false,minimizada:false,arrastando:false,redimensionando:false,drag_dx:0,drag_dy:0,resize_sx:0,resize_sy:0,resize_sw:0,resize_sh:0,restore_x:x,restore_y:y,restore_w:w,restore_h:h }
    }

    pub fn btn_layout(&self) -> (i32,i32,i32,i32,i32,i32,i32) {
        let btn_w = 28i32; let btn_h = 22i32; let btn_y = self.y + 6;
        let close_x = self.x + self.w - 36;
        let max_x = close_x - (btn_w + 4);
        let min_x = max_x - (btn_w + 4);
        (min_x,max_x,close_x,btn_y,btn_w,btn_h,18)
    }

    pub fn processar_mouse(&mut self, mx:i32,my:i32,down:bool,click:bool,released:bool,screen_w:i32,screen_h:i32,taskbar_h:i32) -> AcaoJanela {
        let mut acao = AcaoJanela { fechar:false, alternou_minimizar:false, alternou_maximizar:false, mudou:false };
        if self.minimizada { return acao; }

        let (min_x,max_x,close_x,btn_y,btn_w,btn_h,grip) = self.btn_layout();
        if click && mx>=close_x && mx<close_x+btn_w && my>=btn_y && my<btn_y+btn_h { acao.fechar=true; return acao; }
        if click && mx>=max_x && mx<max_x+btn_w && my>=btn_y && my<btn_y+btn_h {
            if self.maximizada {
                self.x=self.restore_x; self.y=self.restore_y; self.w=self.restore_w; self.h=self.restore_h; self.maximizada=false;
            } else {
                self.restore_x=self.x; self.restore_y=self.y; self.restore_w=self.w; self.restore_h=self.h;
                self.x=8; self.y=taskbar_h+8; self.w=screen_w-16; self.h=screen_h-taskbar_h-20; self.maximizada=true;
            }
            acao.alternou_maximizar=true; acao.mudou=true; return acao;
        }
        if click && mx>=min_x && mx<min_x+btn_w && my>=btn_y && my<btn_y+btn_h { self.minimizada=true; acao.alternou_minimizar=true; acao.mudou=true; return acao; }

        // redimensionar
        if !self.maximizada && click && mx>=self.x+self.w-grip && mx<self.x+self.w && my>=self.y+self.h-grip && my<self.y+self.h {
            self.redimensionando=true; self.resize_sx=mx; self.resize_sy=my; self.resize_sw=self.w; self.resize_sh=self.h;
        }
        if self.redimensionando && down {
            self.w=(self.resize_sw + (mx-self.resize_sx)).max(self.min_w).min(screen_w-20);
            self.h=(self.resize_sh + (my-self.resize_sy)).max(self.min_h).min(screen_h-taskbar_h-20);
            acao.mudou=true;
        }
        if released { self.redimensionando=false; }

        // arrastar
        if click && !self.redimensionando && mx>=self.x && mx<self.x+self.w-(btn_w*3+20) && my>=self.y && my<self.y+36 {
            if self.maximizada {
                self.maximizada=false; self.x=self.restore_x; self.y=self.restore_y; self.w=self.restore_w; self.h=self.restore_h;
            }
            self.arrastando=true; self.drag_dx=mx-self.x; self.drag_dy=my-self.y;
        }
        if self.arrastando && down {
            self.x=(mx-self.drag_dx).clamp(0, screen_w-80);
            self.y=(my-self.drag_dy).clamp(taskbar_h, screen_h-60);
            acao.mudou=true;
        }
        if released { self.arrastando=false; }
        acao
    }
}

// Gerenciador padrão de múltiplas janelas para apps (.app)
// Permite abrir mais de uma janela do mesmo app (padrão para futuros apps).
pub const MAX_JANELAS_APP: usize = 4;
pub const MSG_MAX_JANELAS: &str = "NO MAXIMO 4 JANELAS";

pub struct GerenciadorJanelas<T: Copy> {
    pub janelas: [Option<(JanelaPadrao, T)>; MAX_JANELAS_APP],
    pub z_order: [usize; MAX_JANELAS_APP],
}

impl<T: Copy> GerenciadorJanelas<T> {
    pub fn novo() -> Self {
        Self { janelas: [None; MAX_JANELAS_APP], z_order: [0,1,2,3] }
    }

    pub fn abrir(&mut self, win: JanelaPadrao, estado: T) -> bool {
        let mut slot = None;
        for i in 0..MAX_JANELAS_APP { if self.janelas[i].is_none() { slot = Some(i); break; } }
        let Some(i) = slot else { return false; };
        self.janelas[i] = Some((win, estado));
        self.trazer_para_frente(i);
        true
    }

    pub fn trazer_para_frente(&mut self, idx: usize) {
        let mut pos=0; while pos<MAX_JANELAS_APP { if self.z_order[pos]==idx { for k in pos..(MAX_JANELAS_APP-1) { self.z_order[k]=self.z_order[k+1]; } self.z_order[MAX_JANELAS_APP-1]=idx; break; } pos+=1; }
    }

    pub fn topo(&self) -> usize { self.z_order[MAX_JANELAS_APP-1] }

    pub fn alguma_aberta(&self) -> bool {
        for i in 0..MAX_JANELAS_APP { if self.janelas[i].is_some() { return true; } }
        false
    }

    pub fn restaurar_ou_abrir<F: FnOnce(i32)->(JanelaPadrao,T)>(&mut self, nova: F) -> bool {
        for zi in (0..MAX_JANELAS_APP).rev() {
            let idx = self.z_order[zi];
            if let Some((ref mut w, _)) = self.janelas[idx] { if w.minimizada { w.minimizada=false; self.trazer_para_frente(idx); return true; } }
        }
        let mut count = 0i32; for i in 0..MAX_JANELAS_APP { if self.janelas[i].is_some() { count+=1; } }
        let (win, estado) = nova(count*28);
        self.abrir(win, estado)
    }

    pub fn fechar(&mut self, idx: usize) { self.janelas[idx] = None; }
}

// Padrão da barra de tarefas para janelas/apps:
// - cada janela aberta = 1 quadrado/slot na barra
// - clique no slot: se minimizada -> restaura; se visível/no topo -> minimiza; se visível atrás -> traz pra frente
pub const TASKBAR_SLOT_X: i32 = 8;
pub const TASKBAR_SLOT_Y: i32 = 5;
pub const TASKBAR_SLOT_W: i32 = 26;
pub const TASKBAR_SLOT_H: i32 = 26;
pub const TASKBAR_SLOT_GAP: i32 = 30;

pub fn slot_taskbar_x(index: i32) -> i32 { TASKBAR_SLOT_X + index * TASKBAR_SLOT_GAP }
pub fn slot_taskbar_hit(mx:i32,my:i32,index:i32) -> bool {
    let x = slot_taskbar_x(index);
    mx>=x && mx < x+TASKBAR_SLOT_W && my>=TASKBAR_SLOT_Y && my < TASKBAR_SLOT_Y+TASKBAR_SLOT_H
}

// Helpers de layout de conteúdo (padrão): mantém conteúdo dentro da janela ao redimensionar.
pub fn escala_texto_para_largura(texto_len: usize, largura_disponivel: i32, escala_preferida: i32) -> i32 {
    let mut escala = if escala_preferida < 1 { 1 } else { escala_preferida };
    let mut w = (texto_len as i32) * 8 * escala;
    while escala > 1 && w > largura_disponivel {
        escala -= 1;
        w = (texto_len as i32) * 8 * escala;
    }
    escala
}

pub fn ponto_centralizado_texto(win_x:i32, win_y:i32, win_w:i32, win_h:i32, texto_len:usize, escala:i32, top_offset:i32) -> (i32,i32) {
    let textw = (texto_len as i32) * 8 * escala;
    let maxw = (win_w - 32).max(20);
    let tx = win_x + 16 + ((maxw - textw).max(0) / 2);
    let area_h = (win_h - top_offset - 16).max(20);
    let ty = win_y + top_offset + ((area_h - 8*escala).max(0) / 2);
    (tx, ty)
}

pub fn texto_cabe_na_janela(win_x:i32, win_y:i32, win_w:i32, win_h:i32, tx:i32, ty:i32, escala:i32) -> bool {
    tx >= win_x+8 && ty >= win_y+36 && (ty + 8*escala) <= (win_y + win_h - 8) && (tx + 8*escala) <= (win_x + win_w - 8)
}
