//! Fronteira com os programas do sistema (decisão 0009): é o único módulo que lança `findmnt`,
//! `lsblk`, `efibootmgr`, `sudo`, `mkdir`, `cp`, `rm`, `rmdir` e `sync`, e que lê o `/sys`.
//!
//! Os programas rodam com `LC_ALL=C`, para a saída não depender do idioma, e os que listam
//! dispositivos usam `-P -b` (pares `CHAVE="valor"` e tamanhos em bytes).

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Pares `CHAVE="valor"` de uma linha.
pub type Campos = BTreeMap<String, String>;

/// Lê uma linha no formato `-P` do `findmnt` e do `lsblk`. Os valores podem trazer espaços e
/// escapes `\xHH`, que são decodificados.
pub fn campos(linha: &str) -> Campos {
    let mut resultado = Campos::new();
    let mut resto = linha.trim();
    while let Some(igual) = resto.find("=\"") {
        let chave = resto[..igual].trim().to_string();
        let depois = &resto[igual + 2..];
        let Some(fim) = depois.find('"') else { break };
        resultado.insert(chave, decodificar(&depois[..fim]));
        resto = &depois[fim + 1..];
    }
    resultado
}

fn decodificar(valor: &str) -> String {
    let bytes = valor.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\'
            && bytes.get(i + 1) == Some(&b'x')
            && let Some(par) = valor.get(i + 2..i + 4)
            && let Ok(byte) = u8::from_str_radix(par, 16)
        {
            saida.push(byte);
            i += 4;
        } else {
            saida.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&saida).into_owned()
}

/// Campo obrigatório: ausente é erro, e erro encerra antes de gravar.
pub fn campo<'a>(campos: &'a Campos, chave: &str, programa: &str) -> Result<&'a str, String> {
    campos.get(chave).map(String::as_str).ok_or_else(|| format!("{programa} não informou {chave}"))
}

/// Campo numérico obrigatório.
pub fn numero(campos: &Campos, chave: &str, programa: &str) -> Result<u64, String> {
    let texto = campo(campos, chave, programa)?;
    texto.parse().map_err(|_| format!("{programa} informou {chave}=\"{texto}\", que não é número"))
}

/// Roda um programa de leitura e devolve o código de saída e o texto impresso.
fn ler(programa: &str, argumentos: &[&str]) -> Result<(i32, String), String> {
    let saida = Command::new(programa)
        .args(argumentos)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .map_err(|erro| format!("{programa} não rodou ({erro})"))?;
    Ok((saida.status.code().unwrap_or(-1), String::from_utf8_lossy(&saida.stdout).into_owned()))
}

/// O que está montado num ponto de montagem. `None` quando nada está montado lá.
pub fn montagem(ponto: &Path) -> Result<Option<Campos>, String> {
    let ponto = ponto.to_string_lossy();
    let (codigo, texto) =
        ler("findmnt", &["-P", "-b", "-o", "SOURCE,UUID,FSTYPE,AVAIL,SIZE", "--mountpoint", &ponto])?;
    match texto.lines().find(|linha| !linha.trim().is_empty()) {
        Some(linha) if codigo == 0 => Ok(Some(campos(linha))),
        None if codigo == 1 => Ok(None),
        _ => Err(format!("findmnt terminou com código {codigo}")),
    }
}

/// Uma partição, pelo dispositivo (`/dev/sda1`).
pub fn particao(dispositivo: &str) -> Result<Campos, String> {
    lsblk(&["-P", "-b", "-n", "-o", "NAME,PKNAME,UUID,PARTUUID,FSTYPE,SIZE", dispositivo])
}

/// Um disco inteiro, pelo nome curto (`sda`).
pub fn disco(nome: &str) -> Result<Campos, String> {
    let dispositivo = format!("/dev/{nome}");
    lsblk(&["-P", "-b", "-d", "-n", "-o", "NAME,PTUUID,MODEL,SIZE,TRAN", &dispositivo])
}

fn lsblk(argumentos: &[&str]) -> Result<Campos, String> {
    let (codigo, texto) = ler("lsblk", argumentos)?;
    if codigo != 0 {
        return Err(format!("lsblk terminou com código {codigo}"));
    }
    texto.lines().find(|linha| !linha.trim().is_empty()).map(campos).ok_or_else(|| "lsblk não listou nada".to_string())
}

/// A NVRAM, só listada: a saída inteira de `efibootmgr -v`.
pub fn nvram() -> Result<String, String> {
    let (codigo, texto) = ler("efibootmgr", &["-v"])?;
    if codigo != 0 {
        return Err(format!("efibootmgr -v terminou com código {codigo}"));
    }
    Ok(texto)
}

/// Produto, versão e data do firmware, lidos de `/sys/class/dmi/id/`.
pub fn firmware() -> (String, String, String) {
    let ler_dmi = |nome: &str| {
        fs::read_to_string(Path::new("/sys/class/dmi/id").join(nome))
            .map(|texto| texto.trim().to_string())
            .unwrap_or_else(|_| "?".to_string())
    };
    (ler_dmi("product_name"), ler_dmi("bios_version"), ler_dmi("bios_date"))
}

/// Estado do Secure Boot pela variável do firmware; `None` quando não dá para ler.
pub fn secure_boot() -> Option<bool> {
    let variavel = "/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";
    // Os quatro primeiros bytes são os atributos da variável; o quinto é o valor.
    fs::read(variavel).ok().and_then(|bytes| bytes.get(4).map(|valor| *valor == 1))
}

/// Há autorização do `sudo` aberta neste terminal? Não pede senha.
pub fn sudo_aberto() -> bool {
    Command::new("sudo")
        .args(["-n", "true"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|estado| estado.success())
}

/// Como os comandos de gravação recebem poder de administrador.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Poder {
    /// Autorização já aberta no terminal: `sudo -n`.
    Aberto,
    /// Arquivo entregue como entrada padrão de `sudo -S -p ''`. A bancada não lê o conteúdo.
    Arquivo(PathBuf),
}

/// Um comando de gravação, mostrado no quadro e executado sem shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comando {
    pub administrador: bool,
    pub programa: String,
    pub argumentos: Vec<String>,
}

impl Comando {
    /// O comando como o criador o digitaria, para o quadro e para a lista sem autorização.
    pub fn linha(&self) -> String {
        let mut partes: Vec<String> = Vec::new();
        if self.administrador {
            partes.push("sudo".to_string());
        }
        partes.push(self.programa.clone());
        partes.extend(self.argumentos.iter().map(|argumento| aspas(argumento)));
        partes.join(" ")
    }
}

fn aspas(argumento: &str) -> String {
    let simples = argumento.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+=:,@".contains(c));
    if simples && !argumento.is_empty() { argumento.to_string() } else { format!("'{}'", argumento.replace('\'', r"'\''")) }
}

/// Monta o processo de um comando, sem lançá-lo. Separado de `executar` para os testes
/// conferirem os argumentos.
pub fn preparar(comando: &Comando, poder: &Poder) -> Result<Command, String> {
    if !comando.administrador {
        let mut processo = Command::new(&comando.programa);
        processo.args(&comando.argumentos).env("LC_ALL", "C").stdin(Stdio::null());
        return Ok(processo);
    }
    let mut processo = Command::new("sudo");
    processo.env("LC_ALL", "C");
    match poder {
        Poder::Aberto => {
            processo.args(["-n", "--"]).stdin(Stdio::null());
        }
        Poder::Arquivo(arquivo) => {
            let entrada = File::open(arquivo).map_err(|erro| format!("{}: {erro}", arquivo.display()))?;
            processo.args(["-S", "-p", "", "--"]).stdin(entrada);
        }
    }
    processo.arg(&comando.programa).args(&comando.argumentos);
    Ok(processo)
}

/// Executa um comando de gravação e espera o fim. A mensagem de erro traz a saída de erro
/// do programa, que nunca contém a senha: o `sudo -p ''` não imprime pergunta alguma.
pub fn executar(comando: &Comando, poder: &Poder) -> Result<(), String> {
    let saida = preparar(comando, poder)?
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|erro| format!("{} não rodou ({erro})", comando.linha()))?;
    if saida.status.success() {
        return Ok(());
    }
    let erro = String::from_utf8_lossy(&saida.stderr).trim().to_string();
    Err(format!("{} terminou com código {} ({erro})", comando.linha(), saida.status.code().unwrap_or(-1)))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_saida_medida_do_findmnt() {
        let linha = r#"SOURCE="/dev/sda1" UUID="4599-11D6" FSTYPE="vfat" AVAIL="1118556160" SIZE="1124995072""#;
        let lidos = campos(linha);
        assert_eq!(lidos["SOURCE"], "/dev/sda1");
        assert_eq!(lidos["UUID"], "4599-11D6");
        assert_eq!(numero(&lidos, "AVAIL", "findmnt"), Ok(1_118_556_160));
        assert!(numero(&lidos, "FALTA", "findmnt").unwrap_err().contains("FALTA"));
    }

    #[test]
    fn le_a_saida_medida_do_lsblk() {
        let particao = campos(
            r#"NAME="sda1" PKNAME="sda" UUID="4599-11D6" PARTUUID="20faad97-dade-4aa8-88fe-86d79479b82e" FSTYPE="vfat" SIZE="1127219200""#,
        );
        assert_eq!(particao["PKNAME"], "sda");
        assert_eq!(particao["PARTUUID"], "20faad97-dade-4aa8-88fe-86d79479b82e");
        let disco = campos(
            r#"NAME="sda" PTUUID="2356be1a-4d26-468a-ab46-af771cd19f2e" MODEL="KINGSTON SA400S37480G" SIZE="480103981056" TRAN="sata""#,
        );
        assert_eq!(disco["MODEL"], "KINGSTON SA400S37480G");
        assert_eq!(numero(&disco, "SIZE", "lsblk"), Ok(480_103_981_056));
    }

    #[test]
    fn decodifica_escapes_e_aceita_valor_vazio() {
        let lidos = campos(r#"MODEL="Disco\x20de\x20teste" UUID="" X="a\xZZb""#);
        assert_eq!(lidos["MODEL"], "Disco de teste");
        assert_eq!(lidos["UUID"], "");
        assert_eq!(lidos["X"], r"a\xZZb");
    }

    #[test]
    fn linha_do_comando_para_o_quadro() {
        let comando = Comando {
            administrador: true,
            programa: "cp".to_string(),
            argumentos: vec!["--".into(), "/a b/iagos.efi".into(), "/boot/efi/EFI/iagOS/iagos.efi".into()],
        };
        assert_eq!(comando.linha(), "sudo cp -- '/a b/iagos.efi' /boot/efi/EFI/iagOS/iagos.efi");
    }

    #[test]
    fn o_arquivo_da_senha_vira_entrada_e_nao_argumento() {
        let pasta = std::env::temp_dir().join(format!("iagos-bancada-sistema-{}", std::process::id()));
        fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("senha-de-teste");
        fs::write(&arquivo, "segredo-que-nao-pode-vazar\n").unwrap();
        let comando = Comando {
            administrador: true,
            programa: "mkdir".to_string(),
            argumentos: vec!["--".into(), "/boot/efi/EFI/iagOS".into()],
        };

        for poder in [Poder::Aberto, Poder::Arquivo(arquivo.clone())] {
            let processo = preparar(&comando, &poder).unwrap();
            assert_eq!(processo.get_program(), "sudo");
            let argumentos: Vec<String> =
                processo.get_args().map(|argumento| argumento.to_string_lossy().into_owned()).collect();
            assert!(argumentos.iter().all(|argumento| !argumento.contains("segredo")));
            assert!(argumentos.iter().all(|argumento| !argumento.contains("senha-de-teste")));
            assert!(argumentos.ends_with(&["mkdir".into(), "--".into(), "/boot/efi/EFI/iagOS".into()]));
        }
        assert!(preparar(&comando, &Poder::Arquivo(pasta.join("nao-existe"))).is_err());
        fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn comando_sem_administrador_nao_passa_pelo_sudo() {
        let comando =
            Comando { administrador: false, programa: "sync".to_string(), argumentos: vec!["-f".into(), "/x".into()] };
        let processo = preparar(&comando, &Poder::Aberto).unwrap();
        assert_eq!(processo.get_program(), "sync");
        assert_eq!(comando.linha(), "sync -f /x");
    }
}
