//! Fronteira com a biblioteca `ctrlc`: o resto da bancada só pergunta se foi interrompida.
//!
//! O tratador de SIGINT e SIGTERM apenas liga um indicador. Quem está no meio de um ciclo
//! consulta o indicador, encerra o QEMU e grava o veredito antes de sair.

use std::sync::atomic::{AtomicBool, Ordering};

static INTERROMPIDO: AtomicBool = AtomicBool::new(false);
static SAIR_NA_HORA: AtomicBool = AtomicBool::new(false);

/// Código de saída de uma execução interrompida.
pub const CODIGO_DE_INTERRUPCAO: i32 = 3;

/// Instala o tratador de SIGINT e SIGTERM.
pub fn instalar() -> Result<(), String> {
    ctrlc::set_handler(|| {
        INTERROMPIDO.store(true, Ordering::SeqCst);
        if SAIR_NA_HORA.load(Ordering::SeqCst) {
            std::process::exit(CODIGO_DE_INTERRUPCAO);
        }
    })
    .map_err(|erro| format!("não foi possível instalar o tratador de sinais: {erro}"))
}

/// A bancada recebeu SIGINT ou SIGTERM?
pub fn interrompido() -> bool {
    INTERROMPIDO.load(Ordering::SeqCst)
}

/// Enquanto ligado, uma interrupção encerra a bancada na hora. Só serve para os trechos em
/// que não há QEMU em execução, como a espera pela confirmação digitada.
pub fn sair_na_hora(ligado: bool) {
    SAIR_NA_HORA.store(ligado, Ordering::SeqCst);
}
