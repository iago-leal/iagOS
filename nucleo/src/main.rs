//! Núcleo mínimo do iagOS: recebe o controle do carregador, confere a passagem de boot,
//! escreve o nome do sistema na tela e avisa pelo diário que ligou.

#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[cfg(target_os = "none")]
mod real {
    use core::arch::asm;
    use core::cell::UnsafeCell;
    use core::panic::PanicInfo;
    use core::sync::atomic::{AtomicBool, Ordering};
    use nucleo::inicio;
    use nucleo::serial::{COM1, PortasDoProcessador, Serial};
    use nucleo::tela::Tela;
    use passagem::{PassagemDeBoot, QuadroDeVideo};

    /// Guarda um valor que o tratador de pânico precisa achar sem receber argumentos. O
    /// núcleo roda num processador só, com as interrupções desligadas: não há acesso
    /// simultâneo.
    struct Global<T>(UnsafeCell<T>);

    unsafe impl<T> Sync for Global<T> {}

    /// O quadro de vídeo, depois de conferido. Antes disso, o pânico não desenha.
    static VIDEO: Global<Option<QuadroDeVideo>> = Global(UnsafeCell::new(None));

    static EM_PANICO: AtomicBool = AtomicBool::new(false);

    fn serial() -> Serial<PortasDoProcessador> {
        Serial::nova(PortasDoProcessador, COM1)
    }

    /// Para o processador para sempre.
    fn parar() -> ! {
        loop {
            unsafe { asm!("cli", "hlt", options(nomem, nostack)) };
        }
    }

    /// Entrada do núcleo. O carregador salta para cá com a passagem de boot no primeiro
    /// argumento, já na pilha do núcleo.
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".text._start")]
    // Um modo de quebra interrompe a função no meio de propósito.
    #[cfg_attr(
        any(feature = "quebra-panico", feature = "quebra-trava"),
        allow(unreachable_code, unused_variables, unused_assignments)
    )]
    pub extern "sysv64" fn _start(passagem: *const PassagemDeBoot) -> ! {
        let ponteiro_de_pilha: u64;
        unsafe { asm!("cli", "mov {}, rsp", out(reg) ponteiro_de_pilha, options(nomem, nostack)) };

        #[cfg(feature = "quebra-trava")]
        parar();

        let mut serial = serial();
        serial.iniciar();

        let Some(passagem) = (unsafe { inicio::validar(&mut serial, passagem, ponteiro_de_pilha) }) else {
            parar();
        };
        unsafe { *VIDEO.0.get() = Some(passagem.video) };

        #[cfg(feature = "quebra-panico")]
        panic!("quebra pedida pela bancada");

        // A validação já montou esta tela uma vez: o quadro é coerente.
        if let Some(mut tela) = unsafe { Tela::do_quadro(&passagem.video) } {
            inicio::desenhar(&mut serial, &mut tela);
        }
        inicio::concluir(&mut serial);
        parar();
    }

    #[panic_handler]
    fn panico(informacao: &PanicInfo) -> ! {
        let mut serial = serial();
        if EM_PANICO.swap(true, Ordering::SeqCst) {
            inicio::relatar_panico_duplo(&mut serial);
            parar();
        }
        let mut tela = unsafe { (*VIDEO.0.get()).as_ref().and_then(|video| Tela::do_quadro(video)) };
        let local = informacao.location().map(|local| (local.file(), local.line()));
        inicio::relatar_panico(&mut serial, tela.as_mut(), &informacao.message(), local);
        parar();
    }
}

#[cfg(not(target_os = "none"))]
fn main() {
    eprintln!("O núcleo do iagOS só roda na máquina real ou na virtual. Use `cargo bancada ligar`.");
    std::process::exit(2);
}
