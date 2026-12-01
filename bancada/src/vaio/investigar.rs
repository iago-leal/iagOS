//! `vaio investigar`: só lê a máquina e grava o relatório `investigacao.txt` (RF-01).

use std::io::Write;
use std::path::Path;
use std::time::Instant;

use super::fotografia::{self, Fotografia};
use super::{Fim, Maquina, PASTA_DO_IAGOS, PTUUID_ESPERADO, UUID_ESPERADO, agora, encerrar, legivel};

pub const RELATORIO: &str = "investigacao.txt";

pub fn investigar(maquina: &dyn Maquina, resultados: &Path, saida: &mut dyn Write) -> i32 {
    let ensaio = maquina.ensaio();
    let particao = match maquina.particao() {
        Ok(Some(particao)) => particao,
        Ok(None) => {
            diga!(saida, "a partição EFI não está montada em {}", maquina.montagem().display());
            diga!(saida, "para montar: sudo mount {}", super::PONTO_DE_MONTAGEM);
            return encerrar(saida, ensaio, Fim::recusa("particao-nao-montada"));
        }
        Err(erro) => {
            diga!(saida, "não foi possível ler a partição EFI: {erro}");
            return encerrar(saida, ensaio, Fim::ambiente("particao-ilegivel"));
        }
    };
    let disco = maquina.disco(&particao);
    let nvram = maquina.nvram().unwrap_or_else(|erro| format!("(não lida: {erro})\n"));
    let firmware = maquina.firmware();

    diga!(saida, "fotografando");
    let inicio = Instant::now();
    let foto = match fotografia::tirar(maquina.montagem(), nvram) {
        Ok(foto) => foto,
        Err(erro) => {
            diga!(saida, "não foi possível percorrer a partição: {erro}");
            return encerrar(saida, ensaio, Fim::ambiente("particao-ilegivel"));
        }
    };
    let duracao = inicio.elapsed().as_millis();

    let confere = |esperado: &str, encontrado: &str| {
        if encontrado.eq_ignore_ascii_case(esperado) { "confere".to_string() } else { format!("NÃO confere (esperado {esperado})") }
    };
    let mut texto = format!(
        "# iagOS: investigação da partição EFI\n# modo: {}\n# data: {}\n# montagem: {}\n\n",
        if ensaio { "ENSAIO" } else { "real" },
        agora(),
        maquina.montagem().display()
    );
    texto.push_str("[disco]\n");
    match &disco {
        Ok(disco) => texto.push_str(&format!(
            "nome: {}\nmodelo: {}\ntamanho: {} bytes ({})\ntransporte: {}\nPTUUID: {} ({})\n",
            disco.nome,
            disco.modelo,
            disco.tamanho,
            legivel(disco.tamanho),
            disco.transporte,
            disco.ptuuid,
            confere(PTUUID_ESPERADO, &disco.ptuuid)
        )),
        Err(erro) => texto.push_str(&format!("(não lido: {erro})\n")),
    }
    texto.push_str(&format!(
        "\n[particao]\ndispositivo: {}\nUUID: {} ({})\nPARTUUID: {}\ntipo: {}\ntamanho: {} bytes ({})\nlivre: {} bytes ({})\n",
        particao.dispositivo,
        particao.uuid,
        confere(UUID_ESPERADO, &particao.uuid),
        particao.partuuid,
        particao.tipo,
        particao.tamanho,
        legivel(particao.tamanho),
        particao.livre,
        legivel(particao.livre)
    ));
    let secure_boot = match firmware.secure_boot {
        Some(true) => "habilitado",
        Some(false) => "desabilitado",
        None => "não lido",
    };
    texto.push_str(&format!(
        "\n[firmware]\nproduto: {}\nversão: {}\ndata: {}\n\n[secure boot]\n{secure_boot}\n",
        firmware.produto, firmware.versao, firmware.data
    ));
    let instalado = if foto.dentro.is_empty() { "não existe".to_string() } else { format!("existe ({} entradas)", foto.dentro.len()) };
    texto.push_str(&format!("\n[{PASTA_DO_IAGOS}]\n{instalado}\n"));
    texto.push_str(&format!("\n[arquivos]\n{}", fotografia::linhas(&todas(&foto))));
    texto.push_str(&format!("\n[nvram]\n{}", foto.nvram));
    if !foto.nvram.ends_with('\n') {
        texto.push('\n');
    }

    let relatorio = resultados.join(RELATORIO);
    if let Err(erro) = std::fs::write(&relatorio, &texto) {
        diga!(saida, "não foi possível gravar {}: {erro}", relatorio.display());
        return encerrar(saida, ensaio, Fim::ambiente("resultados-nao-gravados"));
    }

    match &disco {
        Ok(disco) => diga!(saida, "disco: {} {}, {} ({}), PTUUID {}", disco.nome, disco.modelo, legivel(disco.tamanho), disco.transporte, confere(PTUUID_ESPERADO, &disco.ptuuid)),
        Err(erro) => diga!(saida, "disco: não lido ({erro})"),
    }
    diga!(saida, "partição: {} {}, UUID {} ({}), {} livres", particao.dispositivo, particao.tipo, particao.uuid, confere(UUID_ESPERADO, &particao.uuid), legivel(particao.livre));
    diga!(saida, "firmware: {} {} ({}), Secure Boot {secure_boot}", firmware.produto, firmware.versao, firmware.data);
    diga!(saida, "{PASTA_DO_IAGOS}: {instalado}");
    let arquivos = todas(&foto).iter().filter(|entrada| entrada.tipo == fotografia::Tipo::Arquivo).count();
    diga!(saida, "fotografia: {arquivos} arquivos em {duracao} ms");
    diga!(saida, "relatório: {}", relatorio.display());
    encerrar(saida, ensaio, Fim::feito("investigado"))
}

fn todas(foto: &Fotografia) -> Vec<fotografia::Entrada> {
    let mut entradas: Vec<_> = foto.fora.iter().chain(&foto.dentro).cloned().collect();
    entradas.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    entradas
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::vaio::apoio::{Duble, Erro, Pasta, texto, ultima_linha};

    #[test]
    fn cenario_1_relatorio_completo_e_nada_muda() {
        let pasta = Pasta::de_ensaio("investigar");
        let resultados = Pasta::vazia("investigar-resultados");
        let maquina = Duble::novo(&pasta, Erro::Nenhum);
        let antes = fotografia::percorrer(pasta.caminho()).unwrap();
        let mut saida = Vec::new();

        assert_eq!(investigar(&maquina, resultados.caminho(), &mut saida), 0);
        assert_eq!(ultima_linha(&saida), "VEREDITO: investigado [ENSAIO]");
        assert_eq!(fotografia::percorrer(pasta.caminho()).unwrap(), antes);
        let relatorio = std::fs::read_to_string(resultados.caminho().join(RELATORIO)).unwrap();
        for secao in ["# modo: ENSAIO", "[disco]", "[particao]", "[firmware]", "[secure boot]", "[EFI/iagOS]\nnão existe", "[arquivos]", "[nvram]"] {
            assert!(relatorio.contains(secao), "{secao}");
        }
        assert!(relatorio.contains("EFI/ubuntu/grubx64.efi"));
        assert!(relatorio.contains("UUID: 4599-11D6 (confere)"));
        assert!(texto(&saida).contains("fotografia: 5 arquivos em"));
    }

    #[test]
    fn particao_nao_montada() {
        let pasta = Pasta::de_ensaio("investigar-sem-montagem");
        let resultados = Pasta::vazia("investigar-sem-montagem-resultados");
        let mut saida = Vec::new();
        assert_eq!(investigar(&Duble::novo(&pasta, Erro::SemMontagem), resultados.caminho(), &mut saida), 1);
        assert!(texto(&saida).contains("sudo mount /boot/efi"));
        assert!(!resultados.caminho().join(RELATORIO).exists());
    }

    #[test]
    fn identidade_diferente_aparece_no_relatorio() {
        let pasta = Pasta::de_ensaio("investigar-identidade");
        let resultados = Pasta::vazia("investigar-identidade-resultados");
        let mut saida = Vec::new();
        assert_eq!(investigar(&Duble::novo(&pasta, Erro::UuidDiferente), resultados.caminho(), &mut saida), 0);
        assert!(texto(&saida).contains("UUID ABCD-1234 (NÃO confere (esperado 4599-11D6))"));
    }
}
