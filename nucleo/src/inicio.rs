//! A sequência de início do núcleo, do primeiro byte no diário à marca de sucesso.
//!
//! Tudo aqui recebe a porta serial e a tela de fora. Assim a sequência inteira roda nos
//! testes, com porta e quadro de vídeo de mentira.

use crate::serial::{Portas, Serial};
use crate::tela::{self, Tela};
use crate::texto::TextoFixo;
use core::fmt::{self, Write};
use passagem::{ErroDePassagem, MOTIVO_PASSAGEM_INVALIDA, PassagemDeBoot, TipoDeRegiao, VERSAO};

/// O que o iagOS escreve na tela ao ligar.
pub const NOME: &str = "iagOS";

/// A marca que a bancada espera. Só [`concluir`] a escreve.
const MARCA_DE_SUCESSO: &str = "IAGOS:BOOT:OK";

/// Começo de toda marca de falha. O motivo vem logo depois, sem espaço.
pub const PREFIXO_DE_FALHA: &str = "IAGOS:BOOT:FALHA:";

/// Margem, em pixels, da mensagem de pânico até o canto superior esquerdo da tela.
const MARGEM_DO_PANICO: usize = 8;

/// Escreve a primeira linha do diário e confere a passagem de boot antes de usar qualquer
/// campo dela. Com a passagem em ordem, registra o vídeo e a memória recebidos e devolve a
/// passagem. Com defeito, registra a falha e devolve `None`: quem chamou deve parar, sem
/// desenhar nada.
///
/// # Safety
///
/// Se não for nulo, `ponteiro` precisa apontar para memória legível do tamanho de uma
/// [`PassagemDeBoot`]. Se a passagem for válida, o mapa de memória que ela descreve
/// precisa ser legível.
pub unsafe fn validar<'a, P: Portas>(
    serial: &mut Serial<P>,
    ponteiro: *const PassagemDeBoot,
    ponteiro_de_pilha: u64,
) -> Option<&'a PassagemDeBoot> {
    serial.linha("IAGOS:NUCLEO:INICIO");

    let passagem = match unsafe { PassagemDeBoot::de_ponteiro(ponteiro) } {
        Ok(passagem) => passagem,
        Err(erro) => {
            let _ = match erro {
                ErroDePassagem::Nula => falha(serial, format_args!("ponteiro nulo")),
                ErroDePassagem::Assinatura => falha(serial, format_args!("assinatura")),
                ErroDePassagem::Versao(recebida) => {
                    falha(serial, format_args!("versao {recebida} (esperada {VERSAO})"))
                }
                ErroDePassagem::Tamanho(recebido) => {
                    falha(serial, format_args!("tamanho {recebido} (esperado {})", PassagemDeBoot::TAMANHO))
                }
            };
            return None;
        }
    };

    if !passagem.pilha_contem(ponteiro_de_pilha) {
        let _ = falha(serial, format_args!("pilha fora da faixa informada"));
        return None;
    }

    let video = &passagem.video;
    let Some(formato) = video.formato().filter(|_| unsafe { Tela::do_quadro(video) }.is_some()) else {
        let _ = falha(serial, format_args!("quadro de video incoerente"));
        return None;
    };
    let _ = writeln!(serial, "IAGOS:NUCLEO:VIDEO {}x{} {}", video.largura, video.altura, formato.nome());

    let regioes = unsafe { passagem.regioes() };
    let livres = regioes
        .iter()
        .filter(|regiao| regiao.tipo() == Some(TipoDeRegiao::Livre))
        .fold(0u64, |soma, regiao| soma.saturating_add(regiao.tamanho));
    let _ = writeln!(serial, "IAGOS:NUCLEO:MEMORIA {} regioes {} KiB livres", regioes.len(), livres / 1024);
    if livres == 0 {
        // O marco 1 não aloca memória: o núcleo avisa e segue.
        serial.linha("IAGOS:NUCLEO:AVISO sem-memoria-livre");
    }

    Some(passagem)
}

fn falha<P: Portas>(serial: &mut Serial<P>, detalhe: fmt::Arguments) -> fmt::Result {
    writeln!(serial, "{PREFIXO_DE_FALHA}{MOTIVO_PASSAGEM_INVALIDA} {detalhe}")
}

/// Pinta o fundo e escreve o nome do sistema no centro da tela.
pub fn desenhar<P: Portas>(serial: &mut Serial<P>, tela: &mut Tela) {
    tela.preencher(tela::FUNDO);
    match tela::centralizar(tela.largura(), tela.altura(), NOME.len()) {
        Some(posicao) => tela.texto(posicao.x, posicao.y, posicao.fator, NOME, tela::TEXTO),
        None => serial.linha("IAGOS:NUCLEO:AVISO tela-pequena"),
    }
}

/// Fim do caminho feliz: a última linha do diário.
pub fn concluir<P: Portas>(serial: &mut Serial<P>) {
    serial.linha(MARCA_DE_SUCESSO);
}

/// Registra um pânico no diário e, se houver tela, mostra a mesma linha nela, na cor de
/// erro, sobre o fundo.
pub fn relatar_panico<P: Portas>(
    serial: &mut Serial<P>,
    tela: Option<&mut Tela>,
    mensagem: &dyn fmt::Display,
    local: Option<(&str, u32)>,
) {
    let mut linha = TextoFixo::<512>::novo();
    let _ = write!(linha, "{PREFIXO_DE_FALHA}panico {mensagem}");
    if let Some((arquivo, numero)) = local {
        let _ = write!(linha, " em {arquivo}:{numero}");
    }
    serial.linha(linha.como_str());
    if let Some(tela) = tela {
        tela.preencher(tela::FUNDO);
        tela.texto_em_linhas(MARGEM_DO_PANICO, MARGEM_DO_PANICO, 1, linha.como_str(), tela::ERRO);
    }
}

/// Pânico dentro do tratador de pânico: só a serial, sem formatar nada.
pub fn relatar_panico_duplo<P: Portas>(serial: &mut Serial<P>) {
    serial.linha("IAGOS:BOOT:FALHA:panico-duplo");
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::fonte;
    use crate::serial::falsa::{PortasFalsas, serial};
    use crate::tela::falsa::Quadro;
    use passagem::{FormatoDePixel, QuadroDeVideo, RegiaoDeMemoria};
    use std::format;
    use std::string::String;
    use std::vec::Vec;

    const PILHA_INICIO: u64 = 0x10_0000;
    const PILHA_TAMANHO: u64 = 0x1_0000;
    const NA_PILHA: u64 = PILHA_INICIO + PILHA_TAMANHO - 8;

    fn regioes() -> Vec<RegiaoDeMemoria> {
        Vec::from([
            RegiaoDeMemoria::nova(0, 0x8_0000, TipoDeRegiao::Livre),
            RegiaoDeMemoria::nova(0x8_0000, 0x2_0000, TipoDeRegiao::Reservada),
            RegiaoDeMemoria::nova(0x10_0000, 0x8_0000, TipoDeRegiao::Livre),
        ])
    }

    fn passagem(quadro: &mut Quadro, regioes: &[RegiaoDeMemoria]) -> PassagemDeBoot {
        let video = QuadroDeVideo {
            endereco: quadro.pixels.as_mut_ptr() as u64,
            largura: quadro.largura as u32,
            altura: quadro.altura as u32,
            passo: quadro.passo as u32,
            formato: quadro.formato as u32,
        };
        PassagemDeBoot::nova(video, regioes.as_ptr() as u64, regioes.len() as u64, PILHA_INICIO, PILHA_TAMANHO)
    }

    fn diario(serial: &mut Serial<PortasFalsas>) -> String {
        String::from(serial.portas().texto())
    }

    /// Roda a validação sobre uma passagem montada pelo teste e devolve o diário e se a
    /// passagem foi aceita.
    fn validar_com(alterar: impl FnOnce(&mut PassagemDeBoot), ponteiro_de_pilha: u64) -> (String, bool) {
        let mut quadro = Quadro::novo(200, 80, 208, FormatoDePixel::Bgr8);
        let regioes = regioes();
        let mut passagem = passagem(&mut quadro, &regioes);
        alterar(&mut passagem);
        let mut serial = serial();
        let aceita = unsafe { validar(&mut serial, &passagem, ponteiro_de_pilha) }.is_some();
        (diario(&mut serial), aceita)
    }

    fn falha_esperada(detalhe: &str) -> String {
        format!("IAGOS:NUCLEO:INICIO\nIAGOS:BOOT:FALHA:passagem-invalida {detalhe}\n")
    }

    #[test]
    fn caminho_feliz_registra_video_e_memoria() {
        let (diario, aceita) = validar_com(|_| {}, NA_PILHA);
        assert!(aceita);
        assert_eq!(
            diario,
            "IAGOS:NUCLEO:INICIO\nIAGOS:NUCLEO:VIDEO 200x80 Bgr8\nIAGOS:NUCLEO:MEMORIA 3 regioes 1024 KiB livres\n"
        );
    }

    #[test]
    fn ponteiro_nulo_e_falha() {
        let mut serial = serial();
        assert!(unsafe { validar(&mut serial, core::ptr::null(), NA_PILHA) }.is_none());
        assert_eq!(diario(&mut serial), falha_esperada("ponteiro nulo"));
    }

    #[test]
    fn assinatura_errada_e_falha() {
        let (diario, aceita) = validar_com(|passagem| passagem.assinatura[0] = b'X', NA_PILHA);
        assert!(!aceita);
        assert_eq!(diario, falha_esperada("assinatura"));
    }

    #[test]
    fn versao_diferente_e_falha_e_fica_no_diario() {
        let (diario, aceita) = validar_com(|passagem| passagem.versao = 7, NA_PILHA);
        assert!(!aceita);
        assert_eq!(diario, falha_esperada("versao 7 (esperada 1)"));
    }

    #[test]
    fn tamanho_errado_e_falha() {
        let (diario, aceita) = validar_com(|passagem| passagem.tamanho = 80, NA_PILHA);
        assert!(!aceita);
        assert_eq!(diario, falha_esperada("tamanho 80 (esperado 72)"));
    }

    #[test]
    fn pilha_fora_da_faixa_e_falha() {
        for ponteiro_de_pilha in [PILHA_INICIO, PILHA_INICIO + PILHA_TAMANHO + 8, 0] {
            let (diario, aceita) = validar_com(|_| {}, ponteiro_de_pilha);
            assert!(!aceita);
            assert_eq!(diario, falha_esperada("pilha fora da faixa informada"));
        }
    }

    #[test]
    fn o_topo_da_pilha_esta_na_faixa() {
        assert!(validar_com(|_| {}, PILHA_INICIO + PILHA_TAMANHO).1);
    }

    #[test]
    fn video_incoerente_e_falha() {
        for alterar in [
            (|passagem: &mut PassagemDeBoot| passagem.video.formato = 9) as fn(&mut PassagemDeBoot),
            |passagem| passagem.video.endereco = 0,
            |passagem| passagem.video.passo = 10,
        ] {
            let (diario, aceita) = validar_com(alterar, NA_PILHA);
            assert!(!aceita);
            assert_eq!(diario, falha_esperada("quadro de video incoerente"));
        }
    }

    #[test]
    fn sem_memoria_livre_avisa_e_continua() {
        let (diario, aceita) = validar_com(|passagem| passagem.memoria_quantidade = 0, NA_PILHA);
        assert!(aceita);
        assert!(diario.ends_with("IAGOS:NUCLEO:MEMORIA 0 regioes 0 KiB livres\nIAGOS:NUCLEO:AVISO sem-memoria-livre\n"));
    }

    /// Pixels acesos do nome, antes da ampliação.
    fn pixels_do_nome() -> usize {
        NOME.chars().map(|c| fonte::glifo(c).iter().map(|linha| linha.count_ones() as usize).sum::<usize>()).sum()
    }

    #[test]
    fn nome_no_centro_com_ampliacao_normal() {
        for formato in [FormatoDePixel::Rgb8, FormatoDePixel::Bgr8] {
            let mut quadro = Quadro::novo(320, 200, 336, formato);
            let mut serial = serial();
            desenhar(&mut serial, &mut quadro.tela());
            assert_eq!(diario(&mut serial), "");
            assert_eq!(quadro.contar(tela::TEXTO), pixels_do_nome() * 16);
            assert_eq!(quadro.contar(tela::FUNDO), 320 * 200 - pixels_do_nome() * 16);
            assert!(quadro.sobra_intocada());
            // A caixa do texto vai de (80, 68) a (240, 132); os glifos têm margem de um
            // pixel de fonte de cada lado. O `i` e o `O` encostam no alto da caixa e a
            // perna do `g` encosta embaixo.
            assert_eq!(quadro.limites(tela::TEXTO), Some((80 + 2 * 4, 68, 240 - 4 - 1, 132 - 1)));
        }
    }

    #[test]
    fn tela_estreita_recebe_o_nome_no_tamanho_natural() {
        let mut quadro = Quadro::novo(100, 20, 100, FormatoDePixel::Rgb8);
        let mut serial = serial();
        desenhar(&mut serial, &mut quadro.tela());
        assert_eq!(diario(&mut serial), "");
        assert_eq!(quadro.contar(tela::TEXTO), pixels_do_nome());
    }

    #[test]
    fn tela_pequena_demais_so_recebe_o_fundo_e_o_aviso() {
        let mut quadro = Quadro::novo(30, 10, 32, FormatoDePixel::Rgb8);
        let mut serial = serial();
        desenhar(&mut serial, &mut quadro.tela());
        concluir(&mut serial);
        assert_eq!(diario(&mut serial), format!("IAGOS:NUCLEO:AVISO tela-pequena\n{MARCA_DE_SUCESSO}\n"));
        assert_eq!(quadro.contar(tela::FUNDO), 300);
    }

    #[test]
    fn a_marca_de_sucesso_fecha_o_caminho_feliz() {
        let mut quadro = Quadro::novo(200, 80, 200, FormatoDePixel::Bgr8);
        let regioes = regioes();
        let passagem = passagem(&mut quadro, &regioes);
        let mut serial = serial();
        assert!(unsafe { validar(&mut serial, &passagem, NA_PILHA) }.is_some());
        desenhar(&mut serial, &mut quadro.tela());
        concluir(&mut serial);
        let diario = diario(&mut serial);
        assert_eq!(diario.lines().last(), Some(MARCA_DE_SUCESSO));
        assert_eq!(diario.matches(MARCA_DE_SUCESSO).count(), 1);
        assert!(!diario.contains(PREFIXO_DE_FALHA));
    }

    #[test]
    fn panico_vai_para_o_diario_e_para_a_tela() {
        let mut quadro = Quadro::novo(400, 60, 400, FormatoDePixel::Bgr8);
        let mut serial = serial();
        relatar_panico(&mut serial, Some(&mut quadro.tela()), &"deu ruim", Some(("nucleo/src/main.rs", 42)));
        assert_eq!(diario(&mut serial), "IAGOS:BOOT:FALHA:panico deu ruim em nucleo/src/main.rs:42\n");
        assert_eq!(quadro.contar(tela::TEXTO), 0);
        let (x0, y0, _, y1) = quadro.limites(tela::ERRO).unwrap();
        assert!(x0 >= MARGEM_DO_PANICO && y0 >= MARGEM_DO_PANICO && y1 < 60);
        assert_eq!(quadro.contar(tela::ERRO) + quadro.contar(tela::FUNDO), 400 * 60);
    }

    #[test]
    fn panico_sem_tela_so_escreve_no_diario() {
        let mut serial = serial();
        relatar_panico(&mut serial, None, &format_args!("valor {}", 3), None);
        assert_eq!(diario(&mut serial), "IAGOS:BOOT:FALHA:panico valor 3\n");
    }

    #[test]
    fn panico_duplo_tem_marca_propria() {
        let mut serial = serial();
        relatar_panico_duplo(&mut serial);
        assert_eq!(diario(&mut serial), "IAGOS:BOOT:FALHA:panico-duplo\n");
    }
}
