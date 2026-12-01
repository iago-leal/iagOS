//! O veredito de uma execução: o arquivo `veredito.json`, a linha final e o código de saída.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::ambiente::Aceleracao;
use crate::compilacao::Quebra;
use crate::json;

/// Nome do arquivo do veredito dentro da pasta da execução.
pub const ARQUIVO: &str = "veredito.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resultado {
    Sucesso,
    Falha,
    TempoEsgotado,
    /// A bancada não chegou a um veredito sobre o iagOS: compilação, ambiente ou interrupção.
    ErroDeAmbiente,
}

impl Resultado {
    pub fn nome(self) -> &'static str {
        match self {
            Resultado::Sucesso => "sucesso",
            Resultado::Falha => "falha",
            Resultado::TempoEsgotado => "tempo-esgotado",
            Resultado::ErroDeAmbiente => "erro-de-ambiente",
        }
    }

    /// Código de saída do processo.
    pub fn codigo(self) -> i32 {
        match self {
            Resultado::Sucesso => 0,
            Resultado::Falha => 1,
            Resultado::TempoEsgotado => 2,
            Resultado::ErroDeAmbiente => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Veredito {
    pub resultado: Resultado,
    /// Palavra-chave do motivo: `panico`, `nucleo-ausente`, `tela-diferente`...
    pub motivo: Option<String>,
    /// Texto livre que acompanha o motivo.
    pub detalhe: Option<String>,
    /// Da chamada da bancada até o veredito.
    pub duracao_ms: u64,
    /// Do lançamento do QEMU até a marca no diário.
    pub boot_ms: Option<u64>,
    pub aceleracao: Aceleracao,
    pub modo_de_quebra: Quebra,
    pub diario: Option<PathBuf>,
    pub tela: Option<PathBuf>,
    /// Hash do HEAD, com o sufixo `-sujo` quando há alterações sem commit.
    pub commit: String,
}

impl Veredito {
    /// A última linha que a bancada imprime.
    pub fn linha(&self) -> String {
        match (self.resultado, &self.motivo) {
            (Resultado::Sucesso | Resultado::TempoEsgotado, _) | (_, None) => format!("VEREDITO: {}", self.resultado.nome()),
            (_, Some(motivo)) => format!("VEREDITO: {} {motivo}", self.resultado.nome()),
        }
    }

    pub fn codigo(&self) -> i32 {
        self.resultado.codigo()
    }

    pub fn json(&self) -> String {
        let caminho = |arquivo: &Option<PathBuf>| json::texto_ou_nulo(arquivo.as_ref().map(|c| c.to_string_lossy()).as_deref());
        let campos = [
            ("resultado", json::texto(self.resultado.nome())),
            ("motivo", json::texto_ou_nulo(self.motivo.as_deref())),
            ("detalhe", json::texto_ou_nulo(self.detalhe.as_deref())),
            ("duracao_ms", self.duracao_ms.to_string()),
            ("boot_ms", json::inteiro_ou_nulo(self.boot_ms)),
            ("aceleracao", json::texto(self.aceleracao.nome())),
            ("modo_de_quebra", json::texto(self.modo_de_quebra.nome())),
            ("diario", caminho(&self.diario)),
            ("tela", caminho(&self.tela)),
            ("commit", json::texto(&self.commit)),
        ];
        let linhas: Vec<String> = campos.iter().map(|(nome, valor)| format!("  {}: {valor}", json::texto(nome))).collect();
        format!("{{\n{}\n}}\n", linhas.join(",\n"))
    }

    /// Grava `veredito.json` na pasta da execução.
    pub fn gravar(&self, pasta: &Path) -> Result<PathBuf, String> {
        let arquivo = pasta.join(ARQUIVO);
        fs::write(&arquivo, self.json()).map_err(|erro| format!("{}: {erro}", arquivo.display()))?;
        Ok(arquivo)
    }
}

/// Data e hora em UTC, no formato dos nomes de pasta: `AAAA-MM-DDTHH-MM-SSZ`.
///
/// `segundos` conta desde 1970-01-01T00:00:00Z. A conversão dos dias em data civil é a de
/// Howard Hinnant («chrono-Compatible Low-Level Date Algorithms»).
pub fn data_hora_utc(segundos: u64) -> String {
    let (dias, resto) = (segundos / 86_400, segundos % 86_400);
    let z = dias + 719_468;
    let (era, dia_da_era) = (z / 146_097, z % 146_097);
    let ano_da_era = (dia_da_era - dia_da_era / 1_460 + dia_da_era / 36_524 - dia_da_era / 146_096) / 365;
    let dia_do_ano = dia_da_era - (365 * ano_da_era + ano_da_era / 4 - ano_da_era / 100);
    let mes_de_marco = (5 * dia_do_ano + 2) / 153;
    let dia = dia_do_ano - (153 * mes_de_marco + 2) / 5 + 1;
    let mes = if mes_de_marco < 10 { mes_de_marco + 3 } else { mes_de_marco - 9 };
    let ano = ano_da_era + era * 400 + u64::from(mes <= 2);
    format!("{ano:04}-{mes:02}-{dia:02}T{:02}-{:02}-{:02}Z", resto / 3_600, resto % 3_600 / 60, resto % 60)
}

/// Identificação do código: hash do HEAD, com `-sujo` se a árvore tiver alterações.
pub fn commit(raiz: &Path) -> String {
    let git = |argumentos: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(raiz)
            .args(argumentos)
            .output()
            .ok()
            .filter(|saida| saida.status.success())
            .map(|saida| String::from_utf8_lossy(&saida.stdout).trim().to_string())
    };
    match git(&["rev-parse", "HEAD"]) {
        Some(hash) if !hash.is_empty() => {
            let sujo = git(&["status", "--porcelain"]).is_some_and(|alteracoes| !alteracoes.is_empty());
            if sujo { format!("{hash}-sujo") } else { hash }
        }
        _ => "desconhecido".to_string(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn veredito(resultado: Resultado, motivo: Option<&str>) -> Veredito {
        Veredito {
            resultado,
            motivo: motivo.map(str::to_string),
            detalhe: None,
            duracao_ms: 12_345,
            boot_ms: Some(3_500),
            aceleracao: Aceleracao::Tcg,
            modo_de_quebra: Quebra::Nenhuma,
            diario: Some(PathBuf::from("/exec/diario.txt")),
            tela: Some(PathBuf::from("/exec/tela.png")),
            commit: "abc123-sujo".to_string(),
        }
    }

    #[test]
    fn linha_final_de_cada_resultado() {
        assert_eq!(veredito(Resultado::Sucesso, None).linha(), "VEREDITO: sucesso");
        assert_eq!(veredito(Resultado::Falha, Some("panico")).linha(), "VEREDITO: falha panico");
        assert_eq!(veredito(Resultado::TempoEsgotado, None).linha(), "VEREDITO: tempo-esgotado");
        assert_eq!(veredito(Resultado::ErroDeAmbiente, Some("interrompido")).linha(), "VEREDITO: erro-de-ambiente interrompido");
    }

    #[test]
    fn codigos_de_saida() {
        assert_eq!(veredito(Resultado::Sucesso, None).codigo(), 0);
        assert_eq!(veredito(Resultado::Falha, Some("panico")).codigo(), 1);
        assert_eq!(veredito(Resultado::TempoEsgotado, None).codigo(), 2);
        assert_eq!(veredito(Resultado::ErroDeAmbiente, Some("interrompido")).codigo(), 3);
    }

    #[test]
    fn json_do_sucesso() {
        let esperado = "{\n  \"resultado\": \"sucesso\",\n  \"motivo\": null,\n  \"detalhe\": null,\n  \"duracao_ms\": 12345,\n  \
                        \"boot_ms\": 3500,\n  \"aceleracao\": \"tcg\",\n  \"modo_de_quebra\": \"nenhum\",\n  \
                        \"diario\": \"/exec/diario.txt\",\n  \"tela\": \"/exec/tela.png\",\n  \"commit\": \"abc123-sujo\"\n}\n";
        assert_eq!(veredito(Resultado::Sucesso, None).json(), esperado);
    }

    #[test]
    fn json_de_falha_sem_arquivos() {
        let mut falha = veredito(Resultado::Falha, Some("panico"));
        falha.detalhe = Some("quebra \"de propósito\"".to_string());
        falha.boot_ms = None;
        falha.modo_de_quebra = Quebra::Panico;
        falha.diario = None;
        falha.tela = None;
        let texto = falha.json();
        assert!(texto.contains("\"resultado\": \"falha\""));
        assert!(texto.contains("\"motivo\": \"panico\""));
        assert!(texto.contains("\"detalhe\": \"quebra \\\"de propósito\\\"\""));
        assert!(texto.contains("\"boot_ms\": null"));
        assert!(texto.contains("\"modo_de_quebra\": \"panico\""));
        assert!(texto.contains("\"diario\": null"));
        assert!(texto.contains("\"tela\": null"));
    }

    #[test]
    fn datas_conhecidas() {
        assert_eq!(data_hora_utc(0), "1970-01-01T00-00-00Z");
        assert_eq!(data_hora_utc(951_782_400), "2000-02-29T00-00-00Z");
        assert_eq!(data_hora_utc(1_709_210_096), "2024-02-29T12-34-56Z");
        assert_eq!(data_hora_utc(1_798_761_599), "2026-12-31T23-59-59Z");
        assert_eq!(data_hora_utc(1_798_761_600), "2027-01-01T00-00-00Z");
    }

    #[test]
    fn commit_fora_de_repositorio_fica_desconhecido() {
        assert_eq!(commit(Path::new("/")), "desconhecido");
    }

    #[test]
    fn commit_do_repositorio_e_um_hash() {
        let texto = commit(&crate::ambiente::raiz());
        let hash = texto.strip_suffix("-sujo").unwrap_or(&texto);
        assert_eq!(hash.len(), 40);
        assert!(hash.bytes().all(|b| b.is_ascii_hexdigit()));
    }
}
