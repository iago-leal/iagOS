//! `testar-falhas`: prova que a bancada distingue um iagOS quebrado de um iagOS que ligou.
//!
//! Cada modo quebra o sistema de um jeito conhecido. A bancada é aprovada quando dá, para
//! cada um, o veredito esperado; aceitar um modo quebrado como sucesso é o pior erro possível.

use crate::ambiente::Ambiente;
use crate::ciclo::{self, Pedido};
use crate::compilacao::Quebra;
use crate::sinais;
use crate::veredito::Resultado;

/// Os modos de quebra, na ordem em que rodam.
pub const MODOS: [Quebra; 3] = [Quebra::Panico, Quebra::Trava, Quebra::SemNucleo];

/// O veredito que cada modo de quebra tem de produzir.
pub fn esperado(quebra: Quebra) -> (Resultado, Option<&'static str>) {
    match quebra {
        Quebra::Nenhuma => (Resultado::Sucesso, None),
        Quebra::Panico => (Resultado::Falha, Some("panico")),
        Quebra::Trava => (Resultado::TempoEsgotado, None),
        Quebra::SemNucleo => (Resultado::Falha, Some("nucleo-ausente")),
    }
}

/// O que se observou num modo de quebra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observado {
    pub quebra: Quebra,
    pub resultado: Resultado,
    pub motivo: Option<String>,
}

impl Observado {
    pub fn confere(&self) -> bool {
        (self.resultado, self.motivo.as_deref()) == esperado(self.quebra)
    }
}

/// Código de saída do conjunto: 0 quando todos os modos deram o veredito esperado.
///
/// Um modo aceito como sucesso reprova (1), assim como qualquer veredito trocado. Se a única
/// coisa errada for um erro de ambiente, o código é 3: a bancada não chegou a ser testada.
pub fn codigo(observados: &[Observado]) -> i32 {
    let errados: Vec<&Observado> = observados.iter().filter(|observado| !observado.confere()).collect();
    if errados.is_empty() && observados.len() == MODOS.len() {
        0
    } else if errados.iter().all(|observado| observado.resultado == Resultado::ErroDeAmbiente) {
        3
    } else {
        1
    }
}

fn descrever(resultado: Resultado, motivo: Option<&str>) -> String {
    match motivo {
        Some(motivo) => format!("{} {motivo}", resultado.nome()),
        None => resultado.nome().to_string(),
    }
}

/// Roda o ciclo uma vez por modo de quebra e confere os vereditos.
pub fn rodar(ambiente: &Ambiente) -> i32 {
    let mut observados = Vec::new();
    for quebra in MODOS {
        println!("== modo de quebra: {} ==", quebra.nome());
        let execucao = match ciclo::executar(ambiente, Pedido { quebra, comparar: false }) {
            Ok(execucao) => execucao,
            Err(erro) => {
                eprintln!("erro: {erro}");
                return 3;
            }
        };
        let observado = Observado { quebra, resultado: execucao.veredito.resultado, motivo: execucao.veredito.motivo };
        observados.push(observado);
        if sinais::interrompido() {
            break;
        }
    }

    println!("== resumo ==");
    for observado in &observados {
        let (resultado, motivo) = esperado(observado.quebra);
        println!(
            "{}: esperado «{}», obtido «{}»: {}",
            observado.quebra.nome(),
            descrever(resultado, motivo),
            descrever(observado.resultado, observado.motivo.as_deref()),
            if observado.confere() { "ok" } else { "ERRO" }
        );
    }
    let codigo = codigo(&observados);
    println!("TESTAR-FALHAS: {}", if codigo == 0 { "aprovado" } else { "reprovado" });
    codigo
}

#[cfg(test)]
mod testes {
    use super::*;

    fn observado(quebra: Quebra, resultado: Resultado, motivo: Option<&str>) -> Observado {
        Observado { quebra, resultado, motivo: motivo.map(str::to_string) }
    }

    fn certos() -> Vec<Observado> {
        MODOS
            .iter()
            .map(|quebra| {
                let (resultado, motivo) = esperado(*quebra);
                observado(*quebra, resultado, motivo)
            })
            .collect()
    }

    #[test]
    fn vereditos_esperados_aprovam() {
        assert!(certos().iter().all(Observado::confere));
        assert_eq!(codigo(&certos()), 0);
    }

    #[test]
    fn modo_aceito_como_sucesso_reprova() {
        for indice in 0..MODOS.len() {
            let mut observados = certos();
            observados[indice] = observado(MODOS[indice], Resultado::Sucesso, None);
            assert!(!observados[indice].confere());
            assert_eq!(codigo(&observados), 1);
        }
    }

    #[test]
    fn veredito_trocado_reprova() {
        let mut observados = certos();
        observados[0] = observado(Quebra::Panico, Resultado::Falha, Some("nucleo-ausente"));
        assert_eq!(codigo(&observados), 1);
        let mut observados = certos();
        observados[1] = observado(Quebra::Trava, Resultado::Falha, Some("panico"));
        assert_eq!(codigo(&observados), 1);
    }

    #[test]
    fn erro_de_ambiente_nao_e_aprovacao() {
        let mut observados = certos();
        observados[2] = observado(Quebra::SemNucleo, Resultado::ErroDeAmbiente, Some("qemu-nao-subiu"));
        assert_eq!(codigo(&observados), 3);
        observados[0] = observado(Quebra::Panico, Resultado::Sucesso, None);
        assert_eq!(codigo(&observados), 1);
    }

    #[test]
    fn conjunto_incompleto_nao_aprova() {
        let mut observados = certos();
        observados.pop();
        assert_ne!(codigo(&observados), 0);
    }
}
