//! `referencia`: grava a imagem de referência da tela, só depois da confirmação digitada.

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

use crate::ambiente::Ambiente;
use crate::ciclo::{self, Pedido};
use crate::compilacao::Quebra;
use crate::imagem;
use crate::sinais;
use crate::veredito::Resultado;

/// O que o criador tem de digitar para a referência ser trocada.
pub const CONFIRMACAO: &str = "GRAVAR";

/// A resposta digitada confirma a gravação?
pub fn confirmado(resposta: &str) -> bool {
    resposta.trim() == CONFIRMACAO
}

/// Copia a foto para o lugar da referência, trocando o arquivo de uma vez.
pub fn gravar(foto: &Path, destino: &Path) -> Result<(), String> {
    let erro = |erro: io::Error| format!("{}: {erro}", destino.display());
    let pasta = destino.parent().ok_or_else(|| format!("{}: caminho sem pasta", destino.display()))?;
    fs::create_dir_all(pasta).map_err(erro)?;
    let provisorio = destino.with_extension(format!("png.{}", std::process::id()));
    fs::copy(foto, &provisorio).map_err(erro)?;
    fs::rename(&provisorio, destino).map_err(|falha| {
        let _ = fs::remove_file(&provisorio);
        erro(falha)
    })
}

/// Liga o iagOS, tira a foto e, com a confirmação, grava-a como referência.
///
/// Códigos: 0 quando a referência foi gravada; 1 quando não houve confirmação; o código do
/// veredito quando o boot não deu certo.
pub fn rodar(ambiente: &Ambiente) -> i32 {
    let execucao = match ciclo::executar(ambiente, Pedido { quebra: Quebra::Nenhuma, comparar: false }) {
        Ok(execucao) => execucao,
        Err(erro) => {
            eprintln!("erro: {erro}");
            return 3;
        }
    };
    if execucao.veredito.resultado != Resultado::Sucesso {
        println!("referência não alterada: o iagOS não ligou");
        return execucao.veredito.codigo();
    }
    let Some(foto) = execucao.veredito.tela.as_deref() else {
        println!("referência não alterada: não há foto da tela");
        return 3;
    };
    let resolucao = match imagem::ler(foto) {
        Ok(imagem) => format!("{}x{}", imagem.largura, imagem.altura),
        Err(erro) => {
            println!("referência não alterada: foto ilegível ({erro})");
            return 3;
        }
    };
    let destino = ambiente.referencia();

    println!();
    println!("foto tirada ({resolucao}): {}", foto.display());
    println!("referência a gravar: {}", destino.display());
    println!("Confira a foto antes de confirmar: ela passa a ser o que `ligar` exige da tela.");
    print!("Digite {CONFIRMACAO} para gravar a referência (qualquer outra coisa cancela): ");
    let _ = io::stdout().flush();

    sinais::sair_na_hora(true);
    let mut resposta = String::new();
    let lido = io::stdin().lock().read_line(&mut resposta);
    sinais::sair_na_hora(false);
    println!();

    if lido.is_err() || !confirmado(&resposta) {
        println!("referência não alterada");
        return 1;
    }
    match gravar(foto, &destino) {
        Ok(()) => {
            println!("referência gravada: {}", destino.display());
            0
        }
        Err(erro) => {
            println!("referência não alterada: {erro}");
            3
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_a_palavra_exata_confirma() {
        assert!(confirmado("GRAVAR"));
        assert!(confirmado("GRAVAR\n"));
        assert!(confirmado("  GRAVAR\r\n"));
        assert!(!confirmado(""));
        assert!(!confirmado("\n"));
        assert!(!confirmado("gravar"));
        assert!(!confirmado("sim"));
        assert!(!confirmado("GRAVAR tudo"));
    }

    #[test]
    fn gravar_troca_a_referencia() {
        let pasta = std::env::temp_dir().join(format!("iagos-bancada-referencia-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        let (foto, destino) = (pasta.join("tela.png"), pasta.join("referencia").join("tela-1280x800.png"));
        fs::write(&foto, b"primeira").unwrap();
        gravar(&foto, &destino).unwrap();
        assert_eq!(fs::read(&destino).unwrap(), b"primeira");
        fs::write(&foto, b"segunda").unwrap();
        gravar(&foto, &destino).unwrap();
        assert_eq!(fs::read(&destino).unwrap(), b"segunda");
        assert_eq!(fs::read_dir(destino.parent().unwrap()).unwrap().count(), 1);
        assert!(gravar(&pasta.join("ausente.png"), &destino).is_err());
        assert_eq!(fs::read(&destino).unwrap(), b"segunda");
        fs::remove_dir_all(&pasta).unwrap();
    }
}
