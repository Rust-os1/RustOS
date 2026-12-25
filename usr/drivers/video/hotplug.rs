use crate::portas_pci::DispositivoPci;

// 24. Hotplug
#[derive(Clone, Copy, Debug)] pub struct EventoHotplug { pub conectado: bool, pub dispositivo: Option<DispositivoPci> }
pub struct GerenciadorHotplug { pub ultimo_scan: usize }
impl GerenciadorHotplug { pub const fn novo()->Self{Self{ultimo_scan:0}} pub fn verificar(&mut self, atuais:&[DispositivoPci])->EventoHotplug{ let atual=atuais.len(); let ev = if atual>self.ultimo_scan { EventoHotplug{conectado:true, dispositivo:atuais.last().copied()} } else { EventoHotplug{conectado:false, dispositivo:None} }; self.ultimo_scan=atual; ev } }
