//! Conferência do computador de desenvolvimento antes de ligar a máquina virtual.

use std::env;
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const ALVO_DO_CARREGADOR: &str = "x86_64-unknown-uefi";
pub const ALVO_DO_NUCLEO: &str = "x86_64-unknown-none";

const QEMU: &str = "qemu-system-x86_64";

/// Pares (código, variáveis) do firmware OVMF, na ordem de preferência.
const OVMF: [(&str, &str); 3] = [
    ("/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_VARS_4M.fd"),
    ("/usr/share/OVMF/OVMF_CODE.fd", "/usr/share/OVMF/OVMF_VARS.fd"),
    ("/usr/share/edk2/ovmf/OVMF_CODE.fd", "/usr/share/edk2/ovmf/OVMF_VARS.fd"),
];

/// Variáveis de ambiente que trocam um item do ambiente por outro arquivo.
const VARIAVEL_DO_QEMU: &str = "IAGOS_QEMU";
const VARIAVEL_DO_OVMF_CODE: &str = "IAGOS_OVMF_CODE";
const VARIAVEL_DO_OVMF_VARS: &str = "IAGOS_OVMF_VARS";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aceleracao {
    Kvm,
    Tcg,
}

impl Aceleracao {
    pub fn nome(self) -> &'static str {
        match self {
            Aceleracao::Kvm => "kvm",
            Aceleracao::Tcg => "tcg",
        }
    }
}

/// O que a bancada precisa do computador de desenvolvimento.
#[derive(Clone, Debug)]
pub struct Ambiente {
    /// Raiz do repositório do iagOS.
    pub raiz: PathBuf,
    pub cargo: PathBuf,
    pub qemu: PathBuf,
    pub ovmf_code: PathBuf,
    pub ovmf_vars: PathBuf,
    pub aceleracao: Aceleracao,
}

impl Ambiente {
    /// Pasta em que a bancada grava as execuções.
    pub fn pasta_da_bancada(&self) -> PathBuf {
        self.raiz.join("target").join("bancada")
    }

    /// Imagem de referência versionada.
    pub fn referencia(&self) -> PathBuf {
        self.raiz.join("bancada").join("referencia").join("tela-1280x800.png")
    }
}

/// Raiz do repositório: a pasta acima da pasta deste pacote.
pub fn raiz() -> PathBuf {
    let pacote = Path::new(env!("CARGO_MANIFEST_DIR"));
    pacote.parent().unwrap_or(pacote).to_path_buf()
}

/// Confere o ambiente. Em falha, devolve a lista do que falta.
pub fn conferir() -> Result<Ambiente, Vec<String>> {
    let mut faltas = Vec::new();
    let caminhos = env::var_os("PATH").unwrap_or_default();

    let qemu = match env::var_os(VARIAVEL_DO_QEMU) {
        Some(caminho) => Some(PathBuf::from(caminho)).filter(|c| executavel(c)),
        None => procurar(QEMU, &caminhos),
    };
    if qemu.is_none() {
        faltas.push(match env::var_os(VARIAVEL_DO_QEMU) {
            Some(caminho) => format!("QEMU: {} não existe ou não é executável", Path::new(&caminho).display()),
            None => format!("QEMU: {QEMU} não está no PATH (pacote qemu-system-x86)"),
        });
    }

    let cargo = env::var_os("CARGO").map(PathBuf::from).filter(|c| executavel(c)).or_else(|| procurar("cargo", &caminhos));
    if cargo.is_none() {
        faltas.push("Rust: cargo não está no PATH".to_string());
    }

    let (ovmf_code, ovmf_vars) = firmware();
    for arquivo in [&ovmf_code, &ovmf_vars] {
        if !arquivo.is_file() {
            faltas.push(format!("OVMF: falta o arquivo {} (pacote ovmf)", arquivo.display()));
        }
    }

    match raiz_do_rust() {
        Ok(pasta) => {
            for alvo in [ALVO_DO_CARREGADOR, ALVO_DO_NUCLEO] {
                if !pasta.join("lib").join("rustlib").join(alvo).join("lib").is_dir() {
                    faltas.push(format!("Rust: falta o alvo {alvo} (rustup target add {alvo})"));
                }
            }
        }
        Err(erro) => faltas.push(format!("Rust: {erro}")),
    }

    match (qemu, cargo) {
        (Some(qemu), Some(cargo)) if faltas.is_empty() => {
            Ok(Ambiente { raiz: raiz(), cargo, qemu, ovmf_code, ovmf_vars, aceleracao: aceleracao() })
        }
        _ => Err(faltas),
    }
}

/// O par de arquivos do OVMF: o primeiro par completo da lista, ou o que as variáveis de
/// ambiente indicarem. Sem nenhum par completo, vale o primeiro, para a mensagem nomeá-lo.
fn firmware() -> (PathBuf, PathBuf) {
    let (codigo, variaveis) =
        OVMF.iter().find(|(codigo, variaveis)| Path::new(codigo).is_file() && Path::new(variaveis).is_file()).unwrap_or(&OVMF[0]);
    (
        env::var_os(VARIAVEL_DO_OVMF_CODE).map_or_else(|| PathBuf::from(codigo), PathBuf::from),
        env::var_os(VARIAVEL_DO_OVMF_VARS).map_or_else(|| PathBuf::from(variaveis), PathBuf::from),
    )
}

fn raiz_do_rust() -> Result<PathBuf, String> {
    let saida =
        Command::new("rustc").args(["--print", "sysroot"]).output().map_err(|erro| format!("rustc não rodou ({erro})"))?;
    if !saida.status.success() {
        return Err("rustc --print sysroot falhou".to_string());
    }
    Ok(PathBuf::from(String::from_utf8_lossy(&saida.stdout).trim()))
}

/// KVM quando `/dev/kvm` aceita leitura e escrita; senão, emulação pura (TCG).
fn aceleracao() -> Aceleracao {
    if OpenOptions::new().read(true).write(true).open("/dev/kvm").is_ok() { Aceleracao::Kvm } else { Aceleracao::Tcg }
}

/// Procura um programa nas pastas de uma variável no formato do PATH.
fn procurar(nome: &str, caminhos: &std::ffi::OsStr) -> Option<PathBuf> {
    env::split_paths(caminhos).map(|pasta| pasta.join(nome)).find(|candidato| executavel(candidato))
}

fn executavel(caminho: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    caminho.metadata().is_ok_and(|dados| dados.is_file() && dados.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn raiz_tem_o_workspace() {
        assert!(raiz().join("Cargo.toml").is_file());
        assert!(raiz().join("bancada").join("Cargo.toml").is_file());
    }

    #[test]
    fn procura_so_arquivo_executavel() {
        let pasta = env::temp_dir().join(format!("iagos-bancada-ambiente-{}", std::process::id()));
        let (vazia, cheia) = (pasta.join("vazia"), pasta.join("cheia"));
        fs::create_dir_all(&vazia).unwrap();
        fs::create_dir_all(&cheia).unwrap();
        fs::write(cheia.join("programa"), "#!/bin/sh\n").unwrap();
        fs::write(cheia.join("texto"), "nada").unwrap();
        fs::set_permissions(cheia.join("programa"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(cheia.join("texto"), fs::Permissions::from_mode(0o644)).unwrap();
        let caminhos = env::join_paths([&vazia, &cheia]).unwrap();
        assert_eq!(procurar("programa", &caminhos), Some(cheia.join("programa")));
        assert_eq!(procurar("texto", &caminhos), None);
        assert_eq!(procurar("ausente", &caminhos), None);
        fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn nomes_da_aceleracao() {
        assert_eq!(Aceleracao::Kvm.nome(), "kvm");
        assert_eq!(Aceleracao::Tcg.nome(), "tcg");
    }
}
