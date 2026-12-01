//! Leitura do diário (a porta serial gravada em arquivo) e decisão a partir das marcas.
//!
//! Tudo aqui é puro: recebe bytes, devolve a decisão. Quem lê o arquivo é o ciclo.

/// Marca que o núcleo escreve no fim do caminho feliz.
pub const MARCA_DE_SUCESSO: &str = "IAGOS:BOOT:OK";
/// Começo da marca de falha; o motivo vem colado depois dos dois-pontos.
pub const MARCA_DE_FALHA: &str = "IAGOS:BOOT:FALHA:";

/// Motivo usado quando a marca de falha vem sem motivo.
pub const MOTIVO_DESCONHECIDO: &str = "desconhecido";

/// O que o diário decidiu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decisao {
    Sucesso,
    Falha { motivo: String, detalhe: Option<String> },
}

/// Procura uma marca dentro de uma linha. O que vem antes da marca é ignorado, porque o
/// firmware escreve sequências de controle no mesmo canal.
pub fn analisar(linha: &str) -> Option<Decisao> {
    let sucesso = linha.find(MARCA_DE_SUCESSO);
    let falha = linha.find(MARCA_DE_FALHA);
    match (sucesso, falha) {
        (Some(s), Some(f)) if s < f => Some(Decisao::Sucesso),
        (_, Some(f)) => Some(falha_de(&linha[f + MARCA_DE_FALHA.len()..])),
        (Some(_), None) => Some(Decisao::Sucesso),
        (None, None) => None,
    }
}

fn falha_de(resto: &str) -> Decisao {
    let fim = resto.find(|c: char| c.is_whitespace() || c.is_control()).unwrap_or(resto.len());
    let motivo = if fim == 0 { MOTIVO_DESCONHECIDO.to_string() } else { resto[..fim].to_string() };
    let detalhe = limpar(&resto[fim..]).trim().to_string();
    Decisao::Falha { motivo, detalhe: if detalhe.is_empty() { None } else { Some(detalhe) } }
}

/// Acumula os bytes do diário e decide na primeira marca que aparecer numa linha completa.
#[derive(Default)]
pub struct Leitor {
    pendente: Vec<u8>,
    decisao: Option<Decisao>,
}

impl Leitor {
    pub fn novo() -> Leitor {
        Leitor::default()
    }

    /// Recebe mais bytes do diário. Só linhas terminadas em `\n` são analisadas; o resto
    /// espera a próxima leitura. Depois da primeira decisão, nada mais muda.
    pub fn alimentar(&mut self, bytes: &[u8]) {
        if self.decisao.is_some() {
            return;
        }
        self.pendente.extend_from_slice(bytes);
        while let Some(fim) = self.pendente.iter().position(|byte| *byte == b'\n') {
            let linha: Vec<u8> = self.pendente.drain(..=fim).collect();
            if let Some(decisao) = analisar(&String::from_utf8_lossy(&linha)) {
                self.decisao = Some(decisao);
                self.pendente.clear();
                return;
            }
        }
    }

    pub fn decisao(&self) -> Option<&Decisao> {
        self.decisao.as_ref()
    }
}

/// Tira de um texto as sequências de controle de terminal e os outros caracteres de controle.
pub fn limpar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut caracteres = texto.chars().peekable();
    while let Some(caractere) = caracteres.next() {
        if caractere == '\u{1b}' {
            if caracteres.peek() == Some(&'[') {
                caracteres.next();
                // Parâmetros até o byte final, que fica entre `@` e `~`.
                for seguinte in caracteres.by_ref() {
                    if ('@'..='~').contains(&seguinte) {
                        break;
                    }
                }
            } else {
                caracteres.next();
            }
        } else if caractere == '\t' || !caractere.is_control() {
            saida.push(caractere);
        }
    }
    saida
}

/// As últimas linhas não vazias do diário, já limpas, para mostrar ao agente.
pub fn ultimas_linhas(texto: &str, quantidade: usize) -> Vec<String> {
    let linhas: Vec<String> =
        texto.lines().map(|linha| limpar(linha).trim_end().to_string()).filter(|linha| !linha.trim().is_empty()).collect();
    let inicio = linhas.len().saturating_sub(quantidade);
    linhas[inicio..].to_vec()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn falha(motivo: &str, detalhe: Option<&str>) -> Decisao {
        Decisao::Falha { motivo: motivo.to_string(), detalhe: detalhe.map(str::to_string) }
    }

    fn decidir(pedacos: &[&str]) -> Option<Decisao> {
        let mut leitor = Leitor::novo();
        for pedaco in pedacos {
            leitor.alimentar(pedaco.as_bytes());
        }
        leitor.decisao().cloned()
    }

    #[test]
    fn marca_de_sucesso_decide_sucesso() {
        assert_eq!(decidir(&["IAGOS:NUCLEO:INICIO\nIAGOS:BOOT:OK\n"]), Some(Decisao::Sucesso));
    }

    #[test]
    fn marca_de_falha_traz_motivo_e_detalhe() {
        assert_eq!(decidir(&["IAGOS:BOOT:FALHA:nucleo-ausente nucleo.elf\r\n"]), Some(falha("nucleo-ausente", Some("nucleo.elf"))));
        assert_eq!(decidir(&["IAGOS:BOOT:FALHA:panico\n"]), Some(falha("panico", None)));
        assert_eq!(
            decidir(&["IAGOS:BOOT:FALHA:panico quebra de propósito em nucleo/src/inicio.rs:10\n"]),
            Some(falha("panico", Some("quebra de propósito em nucleo/src/inicio.rs:10")))
        );
    }

    #[test]
    fn falha_sem_motivo_fica_desconhecida() {
        assert_eq!(decidir(&["IAGOS:BOOT:FALHA:\n"]), Some(falha(MOTIVO_DESCONHECIDO, None)));
        assert_eq!(decidir(&["IAGOS:BOOT:FALHA: algo\n"]), Some(falha(MOTIVO_DESCONHECIDO, Some("algo"))));
    }

    #[test]
    fn sem_marca_nao_ha_decisao() {
        assert_eq!(decidir(&["IAGOS:CARREGADOR:INICIO 0.1.0\nIAGOS:NUCLEO:INICIO\n"]), None);
        assert_eq!(decidir(&[""]), None);
    }

    #[test]
    fn vale_a_primeira_marca() {
        // EC-01: falha antes do sucesso vence, e vice-versa.
        assert_eq!(decidir(&["IAGOS:BOOT:FALHA:panico\nIAGOS:BOOT:OK\n"]), Some(falha("panico", None)));
        assert_eq!(decidir(&["IAGOS:BOOT:OK\nIAGOS:BOOT:FALHA:panico\n"]), Some(Decisao::Sucesso));
        assert_eq!(decidir(&["IAGOS:BOOT:OK\n", "IAGOS:BOOT:FALHA:panico\n"]), Some(Decisao::Sucesso));
        assert_eq!(analisar("IAGOS:BOOT:FALHA:panico IAGOS:BOOT:OK"), Some(falha("panico", Some("IAGOS:BOOT:OK"))));
        assert_eq!(analisar("IAGOS:BOOT:OK IAGOS:BOOT:FALHA:panico"), Some(Decisao::Sucesso));
    }

    #[test]
    fn so_linha_completa_e_analisada() {
        // EC-02: a marca partida entre duas leituras só vale quando a linha fecha.
        let mut leitor = Leitor::novo();
        leitor.alimentar(b"IAGOS:BOOT:O");
        assert_eq!(leitor.decisao(), None);
        leitor.alimentar(b"K");
        assert_eq!(leitor.decisao(), None);
        leitor.alimentar(b"\n");
        assert_eq!(leitor.decisao(), Some(&Decisao::Sucesso));
        // Motivo cortado no meio não pode virar um motivo mais curto.
        assert_eq!(decidir(&["IAGOS:BOOT:FALHA:nucleo-", "ausente\n"]), Some(falha("nucleo-ausente", None)));
        assert_eq!(decidir(&["IAGOS:BOOT:FALHA:nucleo-"]), None);
    }

    #[test]
    fn sequencias_de_controle_antes_da_marca_sao_ignoradas() {
        // EC-03: o OVMF escreve códigos de terminal na mesma linha.
        assert_eq!(decidir(&["\u{1b}[2J\u{1b}[01;01H\u{1b}[0m\u{1b}[37mIAGOS:BOOT:OK\r\n"]), Some(Decisao::Sucesso));
        assert_eq!(
            decidir(&["\u{1b}[2J\u{1b}[01;01HIAGOS:BOOT:FALHA:nucleo-invalido magica\u{1b}[0m\r\n"]),
            Some(falha("nucleo-invalido", Some("magica")))
        );
    }

    #[test]
    fn bytes_invalidos_nao_derrubam_a_leitura() {
        let mut leitor = Leitor::novo();
        leitor.alimentar(&[0xff, 0xfe, b'\n']);
        leitor.alimentar(b"\xc3IAGOS:BOOT:OK\n");
        assert_eq!(leitor.decisao(), Some(&Decisao::Sucesso));
    }

    #[test]
    fn limpar_tira_controles_e_mantem_o_texto() {
        assert_eq!(limpar("\u{1b}[2J\u{1b}[01;01Holá\r"), "olá");
        assert_eq!(limpar("a\tb\u{7}c"), "a\tbc");
        assert_eq!(limpar("fim\u{1b}"), "fim");
    }

    #[test]
    fn ultimas_linhas_respeita_a_quantidade() {
        let texto = "um\r\n\r\ndois\n\u{1b}[0m\ntrês\n";
        assert_eq!(ultimas_linhas(texto, 2), vec!["dois".to_string(), "três".to_string()]);
        assert_eq!(ultimas_linhas(texto, 20), vec!["um".to_string(), "dois".to_string(), "três".to_string()]);
        assert!(ultimas_linhas("", 20).is_empty());
    }
}
