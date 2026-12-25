use rustos::ipc::{self, PonteIpc, PID_KERMA, PID_USR, PORTA_KERMA, PORTA_USR};
use uefi::boot;

static mut PONTE: PonteIpc = PonteIpc::nova();

/// Inicializa a ponte IPC do lado do Kerma (portas, PIDs, permissões) e publica no mailbox.
pub fn inicializar_e_publicar() {
    unsafe {
        // Reserva a página do mailbox (2MB) para compartilhar o ponteiro da ponte.
        let _ = boot::allocate_pages(
            boot::AllocateType::Address(ipc::MAILBOX_ADDR as u64),
            boot::MemoryType::LOADER_DATA,
            1,
        );
        let ponte = core::ptr::addr_of_mut!(PONTE);
        (*ponte).criar_porta(PORTA_KERMA, PID_KERMA);
        (*ponte).criar_porta(PORTA_USR, PID_USR);
        (*ponte).definir_permissao(PID_KERMA, PORTA_USR, true);
        (*ponte).definir_permissao(PID_USR, PORTA_KERMA, true);
        let _ = (*ponte).enviar(PID_KERMA, PORTA_USR, b"KERMA->USR:OLA");
        ipc::publicar_ponte(ponte);
    }
}

/// Recebe resposta do USR (se houver) após o retorno do usr.esp.
pub fn receber_resposta() {
    unsafe {
        let ponte = core::ptr::addr_of_mut!(PONTE);
        let _ = (*ponte).receber(PORTA_KERMA, PID_KERMA);
    }
}
