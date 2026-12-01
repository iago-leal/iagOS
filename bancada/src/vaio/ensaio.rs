//! Máquina de ensaio: uma pasta faz o papel da partição EFI (RN-07, RF-12).
//!
//! A pasta é resolvida (sem `..` nem atalhos) e só é aceita dentro de `<raiz>/target/` ou da
//! pasta temporária do sistema, e nunca se contiver os resultados da bancada. A identidade e a
//! NVRAM são simuladas, e a gravação é feita por `std::fs`, sem poder de administrador.

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use super::{Autorizacao, Disco, Firmware, Maquina, Particao, Passo, PTUUID_ESPERADO, UUID_ESPERADO, absoluto};
use crate::sistema::Comando;

/// Espaço livre informado pela partição simulada.
const LIVRE_SIMULADO: u64 = 1_000_000_000;
/// NVRAM simulada; nunca muda sozinha.
const NVRAM_SIMULADA: &str = "BootCurrent: 0000\nBootOrder: 0000\nBoot0000* ENSAIO: NVRAM simulada\n";

#[derive(Debug)]
pub struct MaquinaDeEnsaio {
    raiz: PathBuf,
}

impl MaquinaDeEnsaio {
    /// Aceita a pasta de ensaio se ela estiver num lugar permitido.
    pub fn nova(pasta: &Path, raiz_do_projeto: &Path) -> Result<MaquinaDeEnsaio, String> {
        let raiz = fs::canonicalize(pasta).map_err(|erro| format!("{}: {erro}", pasta.display()))?;
        if !raiz.is_dir() {
            return Err(format!("{} não é uma pasta", raiz.display()));
        }
        let alvo = fs::canonicalize(raiz_do_projeto.join("target")).ok();
        let temporaria = fs::canonicalize(std::env::temp_dir()).ok();
        let permitida = [&alvo, &temporaria].into_iter().flatten().any(|base| raiz.starts_with(base) && raiz != *base);
        if !permitida {
            return Err(format!(
                "{} fica fora de {}/target/ e da pasta temporária do sistema",
                raiz.display(),
                raiz_do_projeto.display()
            ));
        }
        if let Some(alvo) = &alvo {
            let resultados = alvo.join("bancada");
            if raiz.starts_with(&resultados) || resultados.starts_with(&raiz) {
                return Err(format!("{} se mistura com os resultados da bancada ({})", raiz.display(), resultados.display()));
            }
        }
        Ok(MaquinaDeEnsaio { raiz })
    }
}

impl Maquina for MaquinaDeEnsaio {
    fn ensaio(&self) -> bool {
        true
    }

    fn montagem(&self) -> &Path {
        &self.raiz
    }

    fn particao(&self) -> Result<Option<Particao>, String> {
        Ok(Some(Particao {
            dispositivo: "ENSAIO".to_string(),
            disco: "ensaio".to_string(),
            uuid: UUID_ESPERADO.to_string(),
            partuuid: "ENSAIO".to_string(),
            tipo: "pasta de ensaio".to_string(),
            livre: LIVRE_SIMULADO,
            tamanho: LIVRE_SIMULADO,
        }))
    }

    fn disco(&self, _particao: &Particao) -> Result<Disco, String> {
        Ok(Disco {
            nome: "ensaio".to_string(),
            ptuuid: PTUUID_ESPERADO.to_string(),
            modelo: "ENSAIO (disco simulado)".to_string(),
            tamanho: 0,
            transporte: "-".to_string(),
        })
    }

    fn nvram(&self) -> Result<String, String> {
        Ok(NVRAM_SIMULADA.to_string())
    }

    fn firmware(&self) -> Firmware {
        Firmware {
            produto: "ENSAIO".to_string(),
            versao: "ENSAIO".to_string(),
            data: "-".to_string(),
            secure_boot: Some(false),
        }
    }

    fn autorizacao(&self) -> Autorizacao {
        Autorizacao::Dispensada
    }

    /// O comando equivalente, sem `sudo`: o ensaio grava por `std::fs`, não por esses programas.
    fn descrever(&self, passo: &Passo) -> String {
        let caminho = |relativo: &str| absoluto(&self.raiz, relativo).display().to_string();
        let (programa, argumentos) = match passo {
            Passo::CriarPasta(pasta) => ("mkdir", vec!["--".to_string(), caminho(pasta)]),
            Passo::Copiar { origem, destino } => ("cp", vec!["--".to_string(), origem.display().to_string(), caminho(destino)]),
            Passo::Descarregar(alvo) => ("sync", vec!["-f".to_string(), caminho(alvo)]),
            Passo::Apagar(arquivo) => ("rm", vec!["--".to_string(), caminho(arquivo)]),
            Passo::ApagarPasta(pasta) => ("rmdir", vec!["--".to_string(), caminho(pasta)]),
        };
        Comando { administrador: false, programa: programa.to_string(), argumentos }.linha()
    }

    fn gravar(&mut self, passo: &Passo) -> Result<(), String> {
        let caminho = |relativo: &str| absoluto(&self.raiz, relativo);
        let resultado = match passo {
            Passo::CriarPasta(pasta) => fs::create_dir(caminho(pasta)),
            Passo::Copiar { origem, destino } => fs::copy(origem, caminho(destino)).map(|_| ()),
            Passo::Descarregar(alvo) => File::open(caminho(alvo)).and_then(|arquivo| arquivo.sync_all()),
            Passo::Apagar(arquivo) => fs::remove_file(caminho(arquivo)),
            Passo::ApagarPasta(pasta) => fs::remove_dir(caminho(pasta)),
        };
        resultado.map_err(|erro| format!("{}: {erro}", self.descrever(passo)))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ambiente;
    use crate::vaio::apoio::Pasta;

    #[test]
    fn aceita_pasta_na_pasta_temporaria_e_em_target() {
        let pasta = Pasta::de_ensaio("ensaio-aceita");
        let maquina = MaquinaDeEnsaio::nova(pasta.caminho(), &ambiente::raiz()).unwrap();
        assert_eq!(maquina.montagem(), fs::canonicalize(pasta.caminho()).unwrap());

        let em_target = ambiente::raiz().join("target").join(format!("iagos-ensaio-teste-{}", std::process::id()));
        fs::create_dir_all(&em_target).unwrap();
        assert!(MaquinaDeEnsaio::nova(&em_target, &ambiente::raiz()).is_ok());
        fs::remove_dir_all(&em_target).unwrap();
    }

    #[test]
    fn recusa_a_particao_de_verdade_e_atalhos_para_fora() {
        let raiz = ambiente::raiz();
        assert!(MaquinaDeEnsaio::nova(Path::new("/boot/efi"), &raiz).unwrap_err().contains("fora de"));
        assert!(MaquinaDeEnsaio::nova(Path::new("/"), &raiz).is_err());
        assert!(MaquinaDeEnsaio::nova(&std::env::temp_dir(), &raiz).is_err());
        assert!(MaquinaDeEnsaio::nova(&raiz.join("target"), &raiz).is_err());

        let pasta = Pasta::de_ensaio("ensaio-atalho");
        let atalho = pasta.caminho().join("atalho-para-a-particao");
        std::os::unix::fs::symlink("/boot", &atalho).unwrap();
        assert!(MaquinaDeEnsaio::nova(&atalho, &raiz).unwrap_err().contains("fora de"));
        let subindo = (0..24).fold(pasta.caminho().join("EFI"), |caminho, _| caminho.join(".."));
        assert!(MaquinaDeEnsaio::nova(&subindo, &raiz).is_err());
    }

    #[test]
    fn recusa_os_resultados_da_bancada() {
        let raiz = ambiente::raiz();
        let resultados = raiz.join("target").join("bancada").join(format!("teste-ensaio-{}", std::process::id()));
        fs::create_dir_all(&resultados).unwrap();
        assert!(MaquinaDeEnsaio::nova(&resultados, &raiz).unwrap_err().contains("resultados"));
        fs::remove_dir_all(&resultados).unwrap();
    }

    #[test]
    fn grava_so_dentro_da_pasta() {
        let pasta = Pasta::de_ensaio("ensaio-grava");
        let origem = pasta.caminho().join("origem.bin");
        fs::write(&origem, "conteúdo").unwrap();
        let mut maquina = MaquinaDeEnsaio::nova(&pasta.caminho().join("EFI").join(".."), &ambiente::raiz()).unwrap();
        assert_eq!(maquina.autorizacao(), Autorizacao::Dispensada);
        maquina.gravar(&Passo::CriarPasta("EFI/iagOS".into())).unwrap();
        maquina.gravar(&Passo::Copiar { origem: origem.clone(), destino: "EFI/iagOS/iagos.efi".into() }).unwrap();
        maquina.gravar(&Passo::Descarregar("EFI/iagOS".into())).unwrap();
        assert_eq!(fs::read_to_string(pasta.caminho().join("EFI/iagOS/iagos.efi")).unwrap(), "conteúdo");
        maquina.gravar(&Passo::Apagar("EFI/iagOS/iagos.efi".into())).unwrap();
        maquina.gravar(&Passo::ApagarPasta("EFI/iagOS".into())).unwrap();
        assert!(!pasta.caminho().join("EFI/iagOS").exists());
        let erro = maquina.gravar(&Passo::ApagarPasta("EFI/iagOS".into())).unwrap_err();
        assert!(erro.starts_with("rmdir -- "));
    }
}
