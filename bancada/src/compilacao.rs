//! Compilação do carregador e do núcleo, cada um no seu alvo.

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use crate::ambiente::{ALVO_DO_CARREGADOR, ALVO_DO_NUCLEO, Ambiente};
use crate::sinais;

/// Modo de quebra proposital, para provar que a bancada não aprova boot quebrado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quebra {
    Nenhuma,
    /// O núcleo entra em pânico antes da marca de sucesso.
    Panico,
    /// O núcleo trava antes de escrever qualquer coisa.
    Trava,
    /// A partição EFI vai sem o arquivo do núcleo.
    SemNucleo,
}

impl Quebra {
    pub fn nome(self) -> &'static str {
        match self {
            Quebra::Nenhuma => "nenhum",
            Quebra::Panico => "panico",
            Quebra::Trava => "trava",
            Quebra::SemNucleo => "sem-nucleo",
        }
    }

    /// Recurso de compilação do núcleo que liga a quebra.
    fn recurso(self) -> Option<&'static str> {
        match self {
            Quebra::Panico => Some("quebra-panico"),
            Quebra::Trava => Some("quebra-trava"),
            Quebra::Nenhuma | Quebra::SemNucleo => None,
        }
    }
}

/// Os dois binários do iagOS.
#[derive(Clone, Debug)]
pub struct Binarios {
    pub carregador: PathBuf,
    pub nucleo: PathBuf,
}

#[derive(Debug)]
pub enum Erro {
    /// O compilador recusou o código; `saida` é o que ele escreveu.
    Falhou { saida: String },
    /// O cargo nem chegou a rodar.
    NaoRodou(String),
    Interrompido,
}

/// Compila os dois alvos. A saída do cargo vai para o arquivo `registro`.
///
/// O núcleo quebrado de propósito é compilado numa pasta à parte, para nunca ocupar o lugar
/// do núcleo de verdade em `target/x86_64-unknown-none/release/`.
pub fn compilar(ambiente: &Ambiente, quebra: Quebra, registro: &Path) -> Result<Binarios, Erro> {
    let pasta_normal = ambiente.raiz.join("target");
    let pasta_do_nucleo = match quebra.recurso() {
        Some(recurso) => pasta_normal.join(recurso),
        None => pasta_normal.clone(),
    };

    cargo(ambiente, registro, "carregador", ALVO_DO_CARREGADOR, &pasta_normal, None)?;
    cargo(ambiente, registro, "nucleo", ALVO_DO_NUCLEO, &pasta_do_nucleo, quebra.recurso())?;

    let binarios = Binarios {
        carregador: pasta_normal.join(ALVO_DO_CARREGADOR).join("release").join("iagos.efi"),
        nucleo: pasta_do_nucleo.join(ALVO_DO_NUCLEO).join("release").join("nucleo"),
    };
    for arquivo in [&binarios.carregador, &binarios.nucleo] {
        if !arquivo.is_file() {
            return Err(Erro::NaoRodou(format!("a compilação terminou sem gerar {}", arquivo.display())));
        }
    }
    Ok(binarios)
}

fn cargo(
    ambiente: &Ambiente,
    registro: &Path,
    pacote: &str,
    alvo: &str,
    pasta: &Path,
    recurso: Option<&str>,
) -> Result<(), Erro> {
    let abrir = || OpenOptions::new().create(true).append(true).open(registro);
    let (saida, erros) = match (abrir(), abrir()) {
        (Ok(saida), Ok(erros)) => (saida, erros),
        (Err(erro), _) | (_, Err(erro)) => return Err(Erro::NaoRodou(format!("{}: {erro}", registro.display()))),
    };

    let mut comando = Command::new(&ambiente.cargo);
    comando.current_dir(&ambiente.raiz).args(["build", "--release", "-p", pacote, "--target", alvo, "--target-dir"]).arg(pasta);
    if let Some(recurso) = recurso {
        comando.args(["--features", recurso]);
    }
    let mut filho = comando
        .stdin(Stdio::null())
        .stdout(saida)
        .stderr(erros)
        .spawn()
        .map_err(|erro| Erro::NaoRodou(format!("{}: {erro}", ambiente.cargo.display())))?;

    loop {
        match filho.try_wait() {
            Ok(Some(estado)) if estado.success() => return Ok(()),
            Ok(Some(_)) => return Err(Erro::Falhou { saida: fs::read_to_string(registro).unwrap_or_default() }),
            Ok(None) => {}
            Err(erro) => return Err(Erro::NaoRodou(erro.to_string())),
        }
        if sinais::interrompido() {
            let _ = filho.kill();
            let _ = filho.wait();
            return Err(Erro::Interrompido);
        }
        sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_dos_modos_de_quebra() {
        assert_eq!(Quebra::Nenhuma.nome(), "nenhum");
        assert_eq!(Quebra::Panico.nome(), "panico");
        assert_eq!(Quebra::Trava.nome(), "trava");
        assert_eq!(Quebra::SemNucleo.nome(), "sem-nucleo");
    }

    #[test]
    fn so_panico_e_trava_mudam_a_compilacao() {
        assert_eq!(Quebra::Nenhuma.recurso(), None);
        assert_eq!(Quebra::SemNucleo.recurso(), None);
        assert_eq!(Quebra::Panico.recurso(), Some("quebra-panico"));
        assert_eq!(Quebra::Trava.recurso(), Some("quebra-trava"));
    }
}
