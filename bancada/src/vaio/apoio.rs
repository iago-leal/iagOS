//! Apoio dos testes do módulo `vaio`: pasta de ensaio preenchida e máquina dublê que erra de
//! propósito.

use std::fs;
use std::path::{Path, PathBuf};

use super::ensaio::MaquinaDeEnsaio;
use super::instalar::Origens;
use super::{Autorizacao, Disco, Firmware, Maquina, Particao, Passo};
use crate::ambiente;

/// Pasta temporária apagada no fim do teste.
pub struct Pasta(PathBuf);

impl Pasta {
    /// Pasta com `EFI/ubuntu` e `EFI/BOOT` preenchidas, como a partição de verdade.
    pub fn de_ensaio(nome: &str) -> Pasta {
        let caminho = std::env::temp_dir().join(format!("iagos-bancada-vaio-{}-{nome}", std::process::id()));
        let _ = fs::remove_dir_all(&caminho);
        for (arquivo, conteudo) in [
            ("EFI/ubuntu/grubx64.efi", "grub de mentira"),
            ("EFI/ubuntu/shimx64.efi", "shim de mentira"),
            ("EFI/ubuntu/grub.cfg", "search.fs_uuid 515b57bc root\nconfigfile $prefix/grub.cfg\n"),
            ("EFI/BOOT/BOOTX64.EFI", "shim de mentira"),
            ("EFI/BOOT/fbx64.efi", "fallback de mentira"),
        ] {
            let destino = caminho.join(arquivo);
            fs::create_dir_all(destino.parent().unwrap()).unwrap();
            fs::write(destino, conteudo).unwrap();
        }
        Pasta(caminho)
    }

    /// Pasta vazia.
    pub fn vazia(nome: &str) -> Pasta {
        let caminho = std::env::temp_dir().join(format!("iagos-bancada-vaio-{}-{nome}", std::process::id()));
        let _ = fs::remove_dir_all(&caminho);
        fs::create_dir_all(&caminho).unwrap();
        Pasta(caminho)
    }

    pub fn caminho(&self) -> &Path {
        &self.0
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Dois arquivos que fazem o papel do carregador e do núcleo compilados.
pub fn origens(pasta: &Pasta, versao: &str) -> Origens {
    let carregador = pasta.caminho().join(format!("iagos-{versao}.efi"));
    let nucleo = pasta.caminho().join(format!("nucleo-{versao}"));
    fs::write(&carregador, format!("carregador {versao}")).unwrap();
    fs::write(&nucleo, format!("núcleo {versao}")).unwrap();
    Origens { carregador, nucleo }
}

/// O erro que o dublê comete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Erro {
    Nenhum,
    UuidDiferente,
    PtuuidDiferente,
    SemMontagem,
    SemEspaco,
    SemAutorizacao,
    /// Grava um byte a mais em cada cópia.
    CopiaCorrompida,
    /// Na descarga, altera, cria ou apaga um arquivo fora de `EFI/iagOS`.
    ForaAlterado,
    ForaCriado,
    ForaApagado,
    /// Depois da primeira gravação, a NVRAM lida é outra.
    NvramAlterada,
    /// O primeiro comando de gravação falha.
    GravacaoFalha,
}

/// Máquina de ensaio que erra de propósito. Conta os passos gravados.
pub struct Duble {
    interna: MaquinaDeEnsaio,
    erro: Erro,
    pub gravados: Vec<Passo>,
}

impl Duble {
    pub fn novo(pasta: &Pasta, erro: Erro) -> Duble {
        Duble { interna: MaquinaDeEnsaio::nova(pasta.caminho(), &ambiente::raiz()).unwrap(), erro, gravados: Vec::new() }
    }
}

impl Maquina for Duble {
    fn ensaio(&self) -> bool {
        true
    }

    fn montagem(&self) -> &Path {
        self.interna.montagem()
    }

    fn particao(&self) -> Result<Option<Particao>, String> {
        let Some(mut particao) = self.interna.particao()? else { return Ok(None) };
        match self.erro {
            Erro::SemMontagem => return Ok(None),
            Erro::UuidDiferente => particao.uuid = "ABCD-1234".to_string(),
            Erro::SemEspaco => particao.livre = 1024 * 1024,
            _ => {}
        }
        Ok(Some(particao))
    }

    fn disco(&self, particao: &Particao) -> Result<Disco, String> {
        let mut disco = self.interna.disco(particao)?;
        if self.erro == Erro::PtuuidDiferente {
            disco.ptuuid = "c8e6a633-c9f9-4be3-b1e8-1f278c323c56".to_string();
        }
        Ok(disco)
    }

    fn nvram(&self) -> Result<String, String> {
        let nvram = self.interna.nvram()?;
        if self.erro == Erro::NvramAlterada && !self.gravados.is_empty() {
            return Ok(nvram.replace("BootOrder: 0000", "BootOrder: 0001,0000"));
        }
        Ok(nvram)
    }

    fn firmware(&self) -> Firmware {
        self.interna.firmware()
    }

    fn autorizacao(&self) -> Autorizacao {
        if self.erro == Erro::SemAutorizacao { Autorizacao::Nenhuma } else { self.interna.autorizacao() }
    }

    fn descrever(&self, passo: &Passo) -> String {
        self.interna.descrever(passo)
    }

    fn gravar(&mut self, passo: &Passo) -> Result<(), String> {
        if self.erro == Erro::GravacaoFalha {
            return Err(format!("{}: falha de propósito", self.descrever(passo)));
        }
        self.interna.gravar(passo)?;
        self.gravados.push(passo.clone());
        let raiz = self.montagem().to_path_buf();
        match (self.erro, passo) {
            (Erro::CopiaCorrompida, Passo::Copiar { destino, .. }) => {
                let mut conteudo = fs::read(raiz.join(destino)).unwrap();
                conteudo.push(b'!');
                fs::write(raiz.join(destino), conteudo).unwrap();
            }
            (Erro::ForaAlterado, Passo::Descarregar(_)) => fs::write(raiz.join("EFI/ubuntu/grub.cfg"), "estragado").unwrap(),
            (Erro::ForaCriado, Passo::Descarregar(_)) => fs::write(raiz.join("EFI/ubuntu/intruso.efi"), "x").unwrap(),
            (Erro::ForaApagado, Passo::Descarregar(_)) => fs::remove_file(raiz.join("EFI/BOOT/fbx64.efi")).unwrap(),
            _ => {}
        }
        Ok(())
    }
}

/// Saída de um fluxo, capturada como texto.
pub fn texto(saida: &[u8]) -> String {
    String::from_utf8_lossy(saida).into_owned()
}

/// A última linha não vazia da saída.
pub fn ultima_linha(saida: &[u8]) -> String {
    texto(saida).lines().rev().find(|linha| !linha.trim().is_empty()).unwrap_or_default().to_string()
}
