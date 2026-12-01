//! Montagem da pasta que a máquina virtual enxerga como partição EFI.

use std::fs;
use std::path::{Path, PathBuf};

use crate::compilacao::Binarios;

/// Nome da pasta da partição EFI dentro da pasta da execução.
pub const PASTA: &str = "esp";

const PASTA_DE_BOOT: &str = "EFI/BOOT";
const CARREGADOR: &str = "BOOTX64.EFI";
const NUCLEO: &str = "nucleo.elf";

/// Copia os binários para `<pasta>/esp/EFI/BOOT/`. Sem `com_nucleo`, o núcleo fica de fora.
pub fn montar(pasta: &Path, binarios: &Binarios, com_nucleo: bool) -> Result<PathBuf, String> {
    let esp = pasta.join(PASTA);
    let boot = esp.join(PASTA_DE_BOOT);
    fs::create_dir_all(&boot).map_err(|erro| format!("{}: {erro}", boot.display()))?;
    copiar(&binarios.carregador, &boot.join(CARREGADOR))?;
    if com_nucleo {
        copiar(&binarios.nucleo, &boot.join(NUCLEO))?;
    }
    Ok(esp)
}

fn copiar(origem: &Path, destino: &Path) -> Result<(), String> {
    fs::copy(origem, destino).map(|_| ()).map_err(|erro| format!("{} -> {}: {erro}", origem.display(), destino.display()))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn preparar(nome: &str) -> (PathBuf, Binarios) {
        let pasta = std::env::temp_dir().join(format!("iagos-bancada-esp-{}-{nome}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        let binarios = Binarios { carregador: pasta.join("iagos.efi"), nucleo: pasta.join("nucleo") };
        fs::write(&binarios.carregador, b"carregador").unwrap();
        fs::write(&binarios.nucleo, b"nucleo").unwrap();
        (pasta, binarios)
    }

    #[test]
    fn monta_com_os_dois_arquivos() {
        let (pasta, binarios) = preparar("completa");
        let esp = montar(&pasta, &binarios, true).unwrap();
        assert_eq!(esp, pasta.join("esp"));
        assert_eq!(fs::read(esp.join("EFI/BOOT/BOOTX64.EFI")).unwrap(), b"carregador");
        assert_eq!(fs::read(esp.join("EFI/BOOT/nucleo.elf")).unwrap(), b"nucleo");
        fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn sem_nucleo_so_vai_o_carregador() {
        let (pasta, binarios) = preparar("sem-nucleo");
        let esp = montar(&pasta, &binarios, false).unwrap();
        assert!(esp.join("EFI/BOOT/BOOTX64.EFI").is_file());
        assert!(!esp.join("EFI/BOOT/nucleo.elf").exists());
        fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn binario_ausente_vira_erro_com_o_caminho() {
        let (pasta, binarios) = preparar("ausente");
        fs::remove_file(&binarios.nucleo).unwrap();
        assert!(montar(&pasta, &binarios, true).unwrap_err().contains("nucleo"));
        fs::remove_dir_all(&pasta).unwrap();
    }
}
