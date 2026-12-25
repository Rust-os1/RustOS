use rustos::ipc::{self, PID_USR, PORTA_KERMA, PORTA_USR};

/// Conversa IPC com o kerma via ponte compartilhada (sem mensagens na tela).
pub fn conversar_com_kerma() {
    unsafe {
        if let Some(ponte) = ipc::obter_ponte() {
            if let Some(_msg) = ponte.receber(PORTA_USR, PID_USR) {
                let _ = ponte.enviar(PID_USR, PORTA_KERMA, b"USR->KERMA:OK");
            } else {
                let _ = ponte.enviar(PID_USR, PORTA_KERMA, b"USR->KERMA:ONLINE");
            }
        }
    }
}
