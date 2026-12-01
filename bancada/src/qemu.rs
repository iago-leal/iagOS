//! O processo do QEMU: lançamento sem janela e encerramento garantido.

use std::env;
use std::ffi::c_int;
use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::ambiente::{Aceleracao, Ambiente};
use crate::esp;
use crate::qmp::Qmp;

/// Arquivos da execução, com nomes relativos à pasta dela (que é a pasta de trabalho do QEMU).
pub const DIARIO: &str = "diario.txt";
pub const TELA: &str = "tela.png";
pub const SAIDA_DE_ERRO: &str = "qemu-erro.txt";
const VARIAVEIS: &str = "vars.fd";

/// Tempo que o QEMU tem para terminar depois do pedido pelo monitor.
const PRAZO_DE_ENCERRAMENTO: Duration = Duration::from_secs(2);

/// Maior caminho aceito para o soquete (o limite do sistema é de 108 bytes, com o zero final).
const LIMITE_DO_SOQUETE: usize = 100;

unsafe extern "C" {
    fn prctl(opcao: c_int, ...) -> c_int;
}
const PR_SET_PDEATHSIG: c_int = 1;
const SIGKILL: std::ffi::c_ulong = 9;

/// Um QEMU em execução. Ao sair de escopo, o processo é morto se ainda estiver vivo.
pub struct Qemu {
    filho: Child,
}

/// Onde fica o soquete do monitor: na pasta da execução, ou numa pasta temporária quando o
/// caminho não cabe no limite dos soquetes locais.
pub fn caminho_do_soquete(pasta: &Path) -> PathBuf {
    let nome = format!("iagos-{}.sock", pasta.file_name().unwrap_or_default().to_string_lossy());
    [pasta.join("qmp.sock"), env::temp_dir().join(&nome)]
        .into_iter()
        .find(|candidato| candidato.as_os_str().len() <= LIMITE_DO_SOQUETE)
        .unwrap_or_else(|| Path::new("/tmp").join(&nome))
}

/// Argumentos do QEMU. Os nomes relativos valem na pasta da execução.
fn argumentos(ambiente: &Ambiente, soquete: &Path) -> Vec<String> {
    let aceleracao = match ambiente.aceleracao {
        Aceleracao::Kvm => "kvm",
        Aceleracao::Tcg => "tcg",
    };
    let texto = |itens: &[&str]| itens.iter().map(|item| item.to_string()).collect::<Vec<String>>();
    let mut lista = texto(&["-machine", "q35", "-accel", aceleracao, "-m", "256", "-nic", "none", "-display", "none", "-no-reboot"]);
    lista.push("-drive".to_string());
    lista.push(format!("if=pflash,format=raw,unit=0,readonly=on,file={}", virgulas(&ambiente.ovmf_code)));
    lista.push("-drive".to_string());
    lista.push(format!("if=pflash,format=raw,unit=1,file={VARIAVEIS}"));
    lista.push("-drive".to_string());
    lista.push(format!("if=none,id=esp,format=raw,file=fat:{},readonly=on", esp::PASTA));
    lista.extend(texto(&["-device", "virtio-blk-pci,drive=esp"]));
    lista.push("-serial".to_string());
    lista.push(format!("file:{DIARIO}"));
    lista.push("-qmp".to_string());
    lista.push(format!("unix:{},server=on,wait=off", virgulas(soquete)));
    lista
}

/// Nas opções do QEMU, a vírgula separa campos; dentro de um valor, ela vai dobrada.
fn virgulas(caminho: &Path) -> String {
    caminho.to_string_lossy().replace(',', ",,")
}

impl Qemu {
    /// Lança o QEMU sem janela, com a pasta da execução como pasta de trabalho.
    pub fn lancar(ambiente: &Ambiente, pasta: &Path, soquete: &Path) -> Result<Qemu, String> {
        let variaveis = pasta.join(VARIAVEIS);
        fs::copy(&ambiente.ovmf_vars, &variaveis)
            .map_err(|erro| format!("{} -> {}: {erro}", ambiente.ovmf_vars.display(), variaveis.display()))?;
        let erros = File::create(pasta.join(SAIDA_DE_ERRO)).map_err(|erro| format!("{SAIDA_DE_ERRO}: {erro}"))?;
        let _ = fs::remove_file(soquete);

        let mut comando = Command::new(&ambiente.qemu);
        comando.current_dir(pasta).args(argumentos(ambiente, soquete)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(erros);
        // Se a bancada morrer sem conseguir encerrar o QEMU, o sistema o mata.
        // SAFETY: entre o `fork` e o `exec` só é feita uma chamada de sistema, sem alocação.
        unsafe {
            comando.pre_exec(|| {
                prctl(PR_SET_PDEATHSIG, SIGKILL);
                Ok(())
            });
        }
        let filho = comando.spawn().map_err(|erro| format!("{}: {erro}", ambiente.qemu.display()))?;
        Ok(Qemu { filho })
    }

    /// O estado de saída, se o processo já terminou.
    pub fn terminou(&mut self) -> Option<ExitStatus> {
        self.filho.try_wait().ok().flatten()
    }

    /// Encerra pelo monitor; se o QEMU não terminar no prazo, mata o processo.
    pub fn encerrar(&mut self, monitor: Option<Qmp>) {
        if self.terminou().is_some() {
            return;
        }
        if let Some(mut monitor) = monitor {
            let _ = monitor.sair();
            let limite = Instant::now() + PRAZO_DE_ENCERRAMENTO;
            while Instant::now() < limite {
                if self.terminou().is_some() {
                    return;
                }
                sleep(Duration::from_millis(20));
            }
        }
        let _ = self.filho.kill();
        let _ = self.filho.wait();
    }
}

impl Drop for Qemu {
    fn drop(&mut self) {
        if self.terminou().is_none() {
            let _ = self.filho.kill();
            let _ = self.filho.wait();
        }
    }
}

/// Tira da pasta da execução o que só servia enquanto o QEMU rodava.
pub fn limpar(pasta: &Path, soquete: &Path) {
    let _ = fs::remove_file(soquete);
    let _ = fs::remove_file(pasta.join(VARIAVEIS));
    let _ = fs::remove_dir_all(pasta.join(esp::PASTA));
    let erros = pasta.join(SAIDA_DE_ERRO);
    if erros.metadata().is_ok_and(|dados| dados.len() == 0) {
        let _ = fs::remove_file(erros);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ambiente(aceleracao: Aceleracao) -> Ambiente {
        Ambiente {
            raiz: PathBuf::from("/raiz"),
            cargo: PathBuf::from("cargo"),
            qemu: PathBuf::from("qemu-system-x86_64"),
            ovmf_code: PathBuf::from("/firmware/a,b/OVMF_CODE.fd"),
            ovmf_vars: PathBuf::from("/firmware/OVMF_VARS.fd"),
            aceleracao,
        }
    }

    fn par(lista: &[String], opcao: &str, valor: &str) -> bool {
        lista.windows(2).any(|janela| janela[0] == opcao && janela[1] == valor)
    }

    #[test]
    fn maquina_sem_janela_sem_rede_e_com_256_mib() {
        let lista = argumentos(&ambiente(Aceleracao::Tcg), Path::new("/tmp/q.sock"));
        assert!(par(&lista, "-machine", "q35"));
        assert!(par(&lista, "-m", "256"));
        assert!(par(&lista, "-nic", "none"));
        assert!(par(&lista, "-display", "none"));
        assert!(par(&lista, "-accel", "tcg"));
        assert!(par(&lista, "-serial", "file:diario.txt"));
        assert!(par(&lista, "-qmp", "unix:/tmp/q.sock,server=on,wait=off"));
        assert!(par(&argumentos(&ambiente(Aceleracao::Kvm), Path::new("/tmp/q.sock")), "-accel", "kvm"));
    }

    #[test]
    fn firmware_e_particao_efi_sao_somente_leitura() {
        let lista = argumentos(&ambiente(Aceleracao::Tcg), Path::new("/tmp/q.sock"));
        assert!(par(&lista, "-drive", "if=pflash,format=raw,unit=0,readonly=on,file=/firmware/a,,b/OVMF_CODE.fd"));
        assert!(par(&lista, "-drive", "if=pflash,format=raw,unit=1,file=vars.fd"));
        assert!(par(&lista, "-drive", "if=none,id=esp,format=raw,file=fat:esp,readonly=on"));
        assert!(par(&lista, "-device", "virtio-blk-pci,drive=esp"));
    }

    #[test]
    fn soquete_fica_na_pasta_quando_cabe() {
        assert_eq!(caminho_do_soquete(Path::new("/curta/exec")), PathBuf::from("/curta/exec/qmp.sock"));
        let comprida = PathBuf::from(format!("/{}/2026-01-01T00-00-00Z-1", "x".repeat(120)));
        let soquete = caminho_do_soquete(&comprida);
        assert!(soquete.to_string_lossy().ends_with("iagos-2026-01-01T00-00-00Z-1.sock"));
        assert!(!soquete.starts_with(&comprida));
    }
}
