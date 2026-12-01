//! A máquina real: a partição EFI montada em `/boot/efi` no Vaio.
//!
//! Lê pelo módulo de fronteira `sistema` e grava por comandos exatos, um processo por comando,
//! sem shell: `sudo mkdir`, `sudo cp`, `sync -f`, `sudo rm` e `sudo rmdir` (D-08). A remoção
//! apaga um a um os arquivos listados no quadro; não há `rm -r`.

use std::path::{Path, PathBuf};

use super::{Autorizacao, Disco, Firmware, Maquina, PONTO_DE_MONTAGEM, Particao, Passo, absoluto};
use crate::sistema::{self, Comando, Poder};

pub struct MaquinaReal {
    montagem: PathBuf,
    arquivo_da_senha: Option<PathBuf>,
}

impl MaquinaReal {
    pub fn nova(arquivo_da_senha: Option<PathBuf>) -> MaquinaReal {
        MaquinaReal { montagem: PathBuf::from(PONTO_DE_MONTAGEM), arquivo_da_senha }
    }

    fn comando(&self, passo: &Passo) -> Comando {
        comando(&self.montagem, passo)
    }
}

/// O comando exato de cada passo.
fn comando(montagem: &Path, passo: &Passo) -> Comando {
    let caminho = |relativo: &str| absoluto(montagem, relativo).display().to_string();
    let (administrador, programa, argumentos) = match passo {
        Passo::CriarPasta(pasta) => (true, "mkdir", vec!["--".to_string(), caminho(pasta)]),
        Passo::Copiar { origem, destino } => {
            (true, "cp", vec!["--".to_string(), origem.display().to_string(), caminho(destino)])
        }
        // O `syncfs` só precisa do arquivo aberto para leitura: não pede administrador.
        Passo::Descarregar(alvo) => (false, "sync", vec!["-f".to_string(), caminho(alvo)]),
        Passo::Apagar(arquivo) => (true, "rm", vec!["--".to_string(), caminho(arquivo)]),
        Passo::ApagarPasta(pasta) => (true, "rmdir", vec!["--".to_string(), caminho(pasta)]),
    };
    Comando { administrador, programa: programa.to_string(), argumentos }
}

impl Maquina for MaquinaReal {
    fn ensaio(&self) -> bool {
        false
    }

    fn montagem(&self) -> &Path {
        &self.montagem
    }

    fn particao(&self) -> Result<Option<Particao>, String> {
        let Some(montada) = sistema::montagem(&self.montagem)? else { return Ok(None) };
        let dispositivo = sistema::campo(&montada, "SOURCE", "findmnt")?.to_string();
        let bloco = sistema::particao(&dispositivo)?;
        Ok(Some(Particao {
            disco: sistema::campo(&bloco, "PKNAME", "lsblk")?.to_string(),
            uuid: sistema::campo(&montada, "UUID", "findmnt")?.to_string(),
            partuuid: sistema::campo(&bloco, "PARTUUID", "lsblk")?.to_string(),
            tipo: sistema::campo(&montada, "FSTYPE", "findmnt")?.to_string(),
            livre: sistema::numero(&montada, "AVAIL", "findmnt")?,
            tamanho: sistema::numero(&bloco, "SIZE", "lsblk")?,
            dispositivo,
        }))
    }

    fn disco(&self, particao: &Particao) -> Result<Disco, String> {
        if particao.disco.is_empty() {
            return Err(format!("{} não está num disco com tabela de partições", particao.dispositivo));
        }
        let campos = sistema::disco(&particao.disco)?;
        Ok(Disco {
            nome: sistema::campo(&campos, "NAME", "lsblk")?.to_string(),
            ptuuid: sistema::campo(&campos, "PTUUID", "lsblk")?.to_string(),
            modelo: sistema::campo(&campos, "MODEL", "lsblk")?.trim().to_string(),
            tamanho: sistema::numero(&campos, "SIZE", "lsblk")?,
            transporte: sistema::campo(&campos, "TRAN", "lsblk")?.to_string(),
        })
    }

    fn nvram(&self) -> Result<String, String> {
        sistema::nvram()
    }

    fn firmware(&self) -> Firmware {
        let (produto, versao, data) = sistema::firmware();
        Firmware { produto, versao, data, secure_boot: sistema::secure_boot() }
    }

    fn autorizacao(&self) -> Autorizacao {
        match &self.arquivo_da_senha {
            // O arquivo só é conferido como arquivo; o conteúdo nunca é lido pela bancada.
            Some(arquivo) if arquivo.is_file() => Autorizacao::Arquivo(arquivo.clone()),
            Some(_) => Autorizacao::Nenhuma,
            None if sistema::sudo_aberto() => Autorizacao::Aberta,
            None => Autorizacao::Nenhuma,
        }
    }

    fn descrever(&self, passo: &Passo) -> String {
        self.comando(passo).linha()
    }

    fn gravar(&mut self, passo: &Passo) -> Result<(), String> {
        let poder = match &self.arquivo_da_senha {
            Some(arquivo) => Poder::Arquivo(arquivo.clone()),
            None => Poder::Aberto,
        };
        sistema::executar(&self.comando(passo), &poder)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linhas(passos: &[Passo]) -> Vec<String> {
        let maquina = MaquinaReal::nova(None);
        passos.iter().map(|passo| maquina.descrever(passo)).collect()
    }

    #[test]
    fn comandos_exatos_de_gravacao() {
        let passos = [
            Passo::CriarPasta("EFI/iagOS".into()),
            Passo::Copiar {
                origem: "/home/x/iagOS/target/x86_64-unknown-uefi/release/iagos.efi".into(),
                destino: "EFI/iagOS/iagos.efi".into(),
            },
            Passo::Descarregar("EFI/iagOS".into()),
            Passo::Apagar("EFI/iagOS/nucleo.elf".into()),
            Passo::ApagarPasta("EFI/iagOS".into()),
            Passo::Descarregar(String::new()),
        ];
        assert_eq!(
            linhas(&passos),
            [
                "sudo mkdir -- /boot/efi/EFI/iagOS",
                "sudo cp -- /home/x/iagOS/target/x86_64-unknown-uefi/release/iagos.efi /boot/efi/EFI/iagOS/iagos.efi",
                "sync -f /boot/efi/EFI/iagOS",
                "sudo rm -- /boot/efi/EFI/iagOS/nucleo.elf",
                "sudo rmdir -- /boot/efi/EFI/iagOS",
                "sync -f /boot/efi",
            ]
        );
    }

    #[test]
    fn todo_destino_fica_na_pasta_do_iagos_ou_e_a_raiz() {
        let destinos = [Passo::CriarPasta("EFI/iagOS".into()), Passo::Apagar("EFI/iagOS/iagos.efi".into())];
        for passo in destinos {
            let comando = comando(Path::new(PONTO_DE_MONTAGEM), &passo);
            assert!(comando.argumentos.last().unwrap().starts_with("/boot/efi/EFI/iagOS"));
            assert!(comando.administrador);
        }
    }

    #[test]
    fn arquivo_da_senha_ausente_nao_autoriza() {
        let maquina = MaquinaReal::nova(Some("/caminho/que/nao/existe".into()));
        assert_eq!(maquina.autorizacao(), Autorizacao::Nenhuma);
    }
}
