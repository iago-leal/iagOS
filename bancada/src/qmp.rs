//! Cliente do monitor do QEMU (protocolo QMP), só com o que a bancada usa.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use crate::json;

/// Tempo máximo de espera por uma resposta do monitor.
const PRAZO_DE_RESPOSTA: Duration = Duration::from_secs(10);

pub struct Qmp {
    leitor: BufReader<UnixStream>,
    escritor: UnixStream,
}

impl Qmp {
    /// Liga-se ao soquete do monitor e faz a apresentação do protocolo.
    pub fn conectar(soquete: &Path) -> Result<Qmp, String> {
        let escritor = UnixStream::connect(soquete).map_err(|erro| erro.to_string())?;
        escritor.set_read_timeout(Some(PRAZO_DE_RESPOSTA)).map_err(|erro| erro.to_string())?;
        escritor.set_write_timeout(Some(PRAZO_DE_RESPOSTA)).map_err(|erro| erro.to_string())?;
        let leitor = BufReader::new(escritor.try_clone().map_err(|erro| erro.to_string())?);
        let mut monitor = Qmp { leitor, escritor };
        let saudacao = monitor.linha()?;
        if !saudacao.contains("\"QMP\"") {
            return Err(format!("saudação inesperada do monitor: {}", saudacao.trim()));
        }
        monitor.comando("{\"execute\":\"qmp_capabilities\"}")?;
        Ok(monitor)
    }

    /// Grava a foto da tela em PNG. Um caminho relativo vale na pasta de trabalho do QEMU.
    pub fn foto(&mut self, destino: &Path) -> Result<(), String> {
        let arquivo = json::texto(&destino.to_string_lossy());
        self.comando(&format!("{{\"execute\":\"screendump\",\"arguments\":{{\"filename\":{arquivo},\"format\":\"png\"}}}}"))
    }

    /// Pede ao QEMU que termine.
    pub fn sair(&mut self) -> Result<(), String> {
        self.comando("{\"execute\":\"quit\"}")
    }

    fn comando(&mut self, texto: &str) -> Result<(), String> {
        self.escritor.write_all(texto.as_bytes()).and_then(|()| self.escritor.write_all(b"\n")).map_err(|erro| erro.to_string())?;
        loop {
            if let Some(resposta) = interpretar(&self.linha()?) {
                return resposta;
            }
        }
    }

    fn linha(&mut self) -> Result<String, String> {
        let mut linha = String::new();
        match self.leitor.read_line(&mut linha) {
            Ok(0) => Err("o monitor fechou a conexão".to_string()),
            Ok(_) => Ok(linha),
            Err(erro) => Err(format!("sem resposta do monitor: {erro}")),
        }
    }
}

/// Lê uma linha do monitor: resposta de sucesso, resposta de erro, ou outra coisa (evento).
fn interpretar(linha: &str) -> Option<Result<(), String>> {
    let linha = linha.trim();
    if linha.starts_with("{\"return\"") {
        Some(Ok(()))
    } else if linha.starts_with("{\"error\"") {
        Some(Err(descricao(linha).unwrap_or(linha).to_string()))
    } else {
        None
    }
}

/// O campo `desc` de uma resposta de erro.
fn descricao(linha: &str) -> Option<&str> {
    let inicio = linha.find("\"desc\": \"")? + "\"desc\": \"".len();
    let fim = linha[inicio..].find('"')?;
    Some(&linha[inicio..inicio + fim])
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn retorno_e_sucesso() {
        assert_eq!(interpretar("{\"return\": {}}\r\n"), Some(Ok(())));
    }

    #[test]
    fn erro_traz_a_descricao() {
        let linha = "{\"error\": {\"class\": \"GenericError\", \"desc\": \"Could not open 'x.png'\"}}\r\n";
        assert_eq!(interpretar(linha), Some(Err("Could not open 'x.png'".to_string())));
        assert_eq!(interpretar("{\"error\": {}}"), Some(Err("{\"error\": {}}".to_string())));
    }

    #[test]
    fn evento_e_ignorado() {
        let evento = "{\"timestamp\": {\"seconds\": 1, \"microseconds\": 2}, \"event\": \"SHUTDOWN\", \"data\": {}}";
        assert_eq!(interpretar(evento), None);
        assert_eq!(interpretar(""), None);
    }
}
