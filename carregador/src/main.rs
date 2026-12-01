//! Carregador do iagOS: o aplicativo que o firmware lança. Põe o núcleo na memória,
//! descobre a tela e a memória da máquina, sai dos serviços do firmware e salta para o
//! núcleo.

#![cfg_attr(target_os = "uefi", no_std)]
#![cfg_attr(target_os = "uefi", no_main)]

#[cfg(target_os = "uefi")]
mod firmware;

#[cfg(target_os = "uefi")]
pub use real::principal;

#[cfg(target_os = "uefi")]
mod real {
    use core::arch::asm;
    use core::fmt::{self, Write};
    use core::panic::PanicInfo;
    use core::slice;
    use core::sync::atomic::{AtomicBool, Ordering};

    use carregador::elf::{Elf, PAGINA};
    use carregador::memoria::{self, MapaCheio};
    use carregador::serial::Com1;
    use carregador::video;
    use passagem::{PassagemDeBoot, RegiaoDeMemoria, TipoDeRegiao};

    use crate::firmware::{self, ErroDeLeitura};

    /// Pilha inicial do núcleo: 64 KiB.
    const PAGINAS_DA_PILHA: usize = 16;
    const BYTES_DA_PILHA: u64 = PAGINAS_DA_PILHA as u64 * PAGINA;

    /// Descritores a mais no espaço do mapa cru: reservar esse próprio espaço muda o mapa.
    const FOLGA_DE_DESCRITORES: usize = 16;

    /// Regiões a mais na lista da passagem. Marcar o núcleo e a pilha parte até quatro.
    const FOLGA_DE_REGIOES: usize = 8;

    /// Tempo com a mensagem de falha na tela antes de voltar ao firmware.
    const SEGUNDOS_DE_ESPERA_NA_FALHA: u64 = 10;

    const PREFIXO_DE_FALHA: &str = "IAGOS:BOOT:FALHA:";

    /// Enquanto vale `true`, a saída de texto do firmware ainda pode ser usada.
    static CONSOLE_DO_FIRMWARE: AtomicBool = AtomicBool::new(true);

    /// A saída de texto do firmware, para as macros de formatação.
    struct Console;

    impl Write for Console {
        fn write_str(&mut self, texto: &str) -> fmt::Result {
            firmware::escrever(texto);
            Ok(())
        }
    }

    fn parar() -> ! {
        loop {
            unsafe { asm!("cli", "hlt", options(nomem, nostack)) };
        }
    }

    /// Falha antes da saída dos serviços de boot: avisa pela saída de texto do firmware,
    /// espera para a mensagem poder ser lida e deixa o firmware retomar.
    fn falhar(motivo: &str, detalhe: fmt::Arguments) {
        let _ = writeln!(Console, "{PREFIXO_DE_FALHA}{motivo} {detalhe}");
        firmware::esperar_segundos(SEGUNDOS_DE_ESPERA_NA_FALHA);
    }

    /// Falha depois da saída: o firmware não existe mais. Avisa pela porta serial e para.
    fn falhar_sem_firmware(motivo: &str, detalhe: fmt::Arguments) -> ! {
        let mut serial = Com1;
        serial.iniciar();
        let _ = writeln!(serial, "{PREFIXO_DE_FALHA}{motivo} {detalhe}");
        parar()
    }

    /// Entrega a máquina ao núcleo: troca para a pilha dele e chama o ponto de entrada.
    unsafe fn saltar(entrada: u64, topo_da_pilha: u64, passagem: *const PassagemDeBoot) -> ! {
        unsafe {
            asm!(
                "cli",
                "mov rsp, {topo}",
                "xor ebp, ebp",
                "call {entrada}",
                "ud2",
                topo = in(reg) topo_da_pilha,
                entrada = in(reg) entrada,
                in("rdi") passagem,
                options(noreturn),
            )
        }
    }

    /// A sequência inteira do carregador. Só retorna se falhar antes de sair dos serviços
    /// de boot; nesse caso a mensagem já foi escrita.
    pub fn principal() {
        let _ = writeln!(Console, "IAGOS:CARREGADOR:INICIO {}", env!("CARGO_PKG_VERSION"));

        let arquivo = match firmware::ler_nucleo() {
            Ok(arquivo) => arquivo,
            Err(ErroDeLeitura::Ausente) => return falhar("nucleo-ausente", format_args!("nucleo.elf")),
            Err(ErroDeLeitura::Falhou(status)) => {
                return falhar("leitura-do-nucleo-falhou", format_args!("status {status:#x}"));
            }
        };
        let elf = match Elf::ler(arquivo) {
            Ok(elf) => elf,
            Err(erro) => return falhar("nucleo-invalido", format_args!("{}", erro.nome())),
        };

        let (inicio, fim) = elf.faixa();
        if !firmware::reservar_em(inicio, elf.paginas() as usize) {
            return falhar("endereco-do-nucleo-ocupado", format_args!("{inicio:#x}"));
        }
        elf.copiar(unsafe { slice::from_raw_parts_mut(inicio as *mut u8, (fim - inicio) as usize) });

        let Some(video) = firmware::video() else {
            return falhar("video-indisponivel", format_args!("sem saida grafica"));
        };
        let Some(quadro) = video::quadro(&video) else {
            return falhar("formato-de-video-nao-suportado", format_args!("{}x{}", video.largura, video.altura));
        };
        let formato = quadro.formato().map_or("?", |formato| formato.nome());
        let _ = writeln!(Console, "IAGOS:CARREGADOR:VIDEO {}x{} {formato}", quadro.largura, quadro.altura);

        let Some(pilha) = firmware::reservar(PAGINAS_DA_PILHA) else {
            return falhar("memoria-insuficiente", format_args!("pilha"));
        };
        let pilha = pilha.as_ptr() as u64;

        // Um bloco só para a passagem, a lista de regiões e o mapa cru do firmware.
        let Some(tamanho) = firmware::tamanho_do_mapa() else {
            return falhar("memoria-insuficiente", format_args!("mapa"));
        };
        let capacidade_do_mapa = tamanho.bytes + FOLGA_DE_DESCRITORES * tamanho.descritor;
        let capacidade_de_regioes = capacidade_do_mapa / tamanho.descritor + FOLGA_DE_REGIOES;
        let bytes_das_regioes = capacidade_de_regioes * size_of::<RegiaoDeMemoria>();
        let bytes_do_bloco = PAGINA as usize + bytes_das_regioes + capacidade_do_mapa;
        let Some(bloco) = firmware::reservar(bytes_do_bloco.div_ceil(PAGINA as usize)) else {
            return falhar("memoria-insuficiente", format_args!("mapa"));
        };
        let passagem = bloco.as_ptr().cast::<PassagemDeBoot>();
        let regioes = unsafe { bloco.as_ptr().add(PAGINA as usize) }.cast::<RegiaoDeMemoria>();
        let mapa = unsafe { bloco.as_ptr().add(PAGINA as usize + bytes_das_regioes) };

        // Daqui em diante, nada mais é escrito pelo firmware: o texto cairia sobre o fundo.
        CONSOLE_DO_FIRMWARE.store(false, Ordering::SeqCst);
        unsafe { video::pintar_fundo(&quadro) };

        let Some(saida) = (unsafe { firmware::sair(mapa, capacidade_do_mapa) }) else {
            falhar_sem_firmware(
                "saida-dos-servicos-falhou",
                format_args!("{} tentativas", firmware::TENTATIVAS_DE_SAIDA),
            );
        };

        let lista = unsafe { slice::from_raw_parts_mut(regioes, capacidade_de_regioes) };
        lista.fill(RegiaoDeMemoria::VAZIA);
        let cru = unsafe { slice::from_raw_parts(mapa, saida.bytes) };
        let quantidade = memoria::montar(cru, saida.descritor, lista)
            .and_then(|quantidade| memoria::sobrepor(lista, quantidade, inicio, fim - inicio, TipoDeRegiao::Nucleo))
            .and_then(|quantidade| {
                memoria::sobrepor(lista, quantidade, pilha, BYTES_DA_PILHA, TipoDeRegiao::PilhaNucleo)
            });
        let Ok(quantidade) = quantidade else {
            let MapaCheio = quantidade.unwrap_err();
            falhar_sem_firmware("mapa-de-memoria-cheio", format_args!("{capacidade_de_regioes} regioes"));
        };

        let mut serial = Com1;
        serial.iniciar();
        let _ = writeln!(serial, "IAGOS:CARREGADOR:SAIDA {} tentativa(s)", saida.tentativas);

        unsafe {
            passagem.write(PassagemDeBoot::nova(quadro, regioes as u64, quantidade as u64, pilha, BYTES_DA_PILHA));
        }
        serial.esvaziar();
        unsafe { saltar(elf.entrada(), pilha + BYTES_DA_PILHA, passagem) }
    }

    #[panic_handler]
    fn panico(informacao: &PanicInfo) -> ! {
        let mut serial = Com1;
        let _ = writeln!(serial, "{PREFIXO_DE_FALHA}panico-do-carregador {}", informacao.message());
        // Na máquina sem porta serial, a tela é o único lugar onde o aviso aparece.
        if CONSOLE_DO_FIRMWARE.swap(false, Ordering::SeqCst) {
            let _ = writeln!(Console, "{PREFIXO_DE_FALHA}panico-do-carregador {}", informacao.message());
        }
        parar()
    }
}

#[cfg(not(target_os = "uefi"))]
fn main() {
    eprintln!("O carregador do iagOS só roda sobre o firmware UEFI. Use `cargo bancada ligar`.");
    std::process::exit(2);
}
