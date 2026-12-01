//! `vaio remover`: apaga só `EFI/iagOS`, arquivo por arquivo, com o quadro, a palavra
//! `REMOVER` e as duas fotografias (RF-07).

use std::io::{BufRead, Write};
use std::path::Path;

use super::fotografia::{self, Entrada, Tipo};
use super::{
    Autorizacao, CONFIRMA_REMOVER, Fim, Maquina, PASTA_DO_IAGOS, Passo, conferir, encerrar, gravar_entre_fotografias,
    listar_comandos, perguntar, quadro_da_identidade, sem_autorizacao,
};

/// Os passos da remoção: do mais fundo para a raiz da pasta, e a descarga no fim.
fn plano(dentro: &[Entrada]) -> Vec<Passo> {
    let mut plano: Vec<Passo> = dentro
        .iter()
        .rev()
        .map(|entrada| match entrada.tipo {
            Tipo::Pasta => Passo::ApagarPasta(entrada.caminho.clone()),
            Tipo::Arquivo | Tipo::Atalho => Passo::Apagar(entrada.caminho.clone()),
        })
        .collect();
    plano.push(Passo::Descarregar(String::new()));
    plano
}

pub fn remover(maquina: &mut dyn Maquina, resultados: &Path, entrada: &mut dyn BufRead, saida: &mut dyn Write) -> i32 {
    let ensaio = maquina.ensaio();
    let (particao, disco) = match conferir(maquina, saida) {
        Ok(identidade) => identidade,
        Err(fim) => return encerrar(saida, ensaio, fim),
    };
    let dentro = match fotografia::percorrer(maquina.montagem()) {
        Ok(entradas) => entradas
            .into_iter()
            .filter(|entrada| fotografia::dentro_da_pasta_do_iagos(&entrada.caminho))
            .collect::<Vec<_>>(),
        Err(erro) => {
            diga!(saida, "não foi possível percorrer a partição: {erro}");
            return encerrar(saida, ensaio, Fim::ambiente("particao-ilegivel"));
        }
    };
    if dentro.is_empty() {
        diga!(saida, "não há o que remover: {PASTA_DO_IAGOS} não existe em {}", maquina.montagem().display());
        return encerrar(saida, ensaio, Fim::feito("nada-a-remover"));
    }
    let plano = plano(&dentro);

    quadro_da_identidade(maquina, &particao, &disco, saida);
    diga!(saida, "apaga só:");
    let _ = write!(saida, "{}", fotografia::linhas(&dentro).lines().map(|linha| format!("  {linha}\n")).collect::<String>());
    diga!(saida, "comandos, nesta ordem:");
    listar_comandos(maquina, &plano, saida);
    diga!(saida, "nada fora de {PASTA_DO_IAGOS} nem a NVRAM serão alterados; o antes e o depois serão fotografados.");

    if maquina.autorizacao() == Autorizacao::Nenhuma {
        let fim = sem_autorizacao(maquina, &plano, saida);
        return encerrar(saida, ensaio, fim);
    }
    if !perguntar(entrada, saida, CONFIRMA_REMOVER, "apagar") {
        diga!(saida, "remoção cancelada; nada foi apagado");
        return encerrar(saida, ensaio, Fim::cancelado());
    }

    let gravacao = match gravar_entre_fotografias(maquina, &plano, "removendo", resultados, saida) {
        Ok(gravacao) => gravacao,
        Err(fim) => return encerrar(saida, ensaio, fim),
    };
    if !gravacao.diferencas.is_empty() {
        return encerrar(saida, ensaio, Fim::falha("diferenca-fora-da-pasta"));
    }
    if gravacao.erro.is_some() || !gravacao.depois.dentro.is_empty() {
        diga!(saida, "{PASTA_DO_IAGOS} não foi removida por inteiro; restam {} entradas", gravacao.depois.dentro.len());
        return encerrar(saida, ensaio, Fim::falha("remocao-incompleta"));
    }
    diga!(saida, "{PASTA_DO_IAGOS} removida");
    encerrar(saida, ensaio, Fim::feito("removido"))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::vaio::apoio::{Duble, Erro, Pasta, origens, texto, ultima_linha};
    use crate::vaio::instalar;

    fn remover_com(pasta: &Pasta, resultados: &Pasta, erro: Erro, resposta: &str) -> (i32, String, String, usize) {
        let mut maquina = Duble::novo(pasta, erro);
        let mut saida = Vec::new();
        let codigo = remover(&mut maquina, resultados.caminho(), &mut resposta.as_bytes(), &mut saida);
        (codigo, texto(&saida), ultima_linha(&saida), maquina.gravados.len())
    }

    #[test]
    fn cenario_9_instalar_e_remover_volta_ao_que_era() {
        let (pasta, resultados) = (Pasta::de_ensaio("remover-volta"), Pasta::vazia("remover-volta-resultados"));
        let fontes = Pasta::vazia("remover-volta-origens");
        let antes_de_tudo = fotografia::percorrer(pasta.caminho()).unwrap();
        let mut maquina = Duble::novo(&pasta, Erro::Nenhum);
        let mut saida = Vec::new();
        let codigo = instalar::instalar(
            &mut maquina,
            &origens(&fontes, "1"),
            resultados.caminho(),
            &mut "INSTALAR\n".as_bytes(),
            &mut saida,
        );
        assert_eq!(codigo, 0, "{}", texto(&saida));

        let (codigo, saida, ultima, gravados) = remover_com(&pasta, &resultados, Erro::Nenhum, "REMOVER\n");
        assert_eq!(codigo, 0, "{saida}");
        assert_eq!(ultima, "VEREDITO: removido [ENSAIO]");
        assert_eq!(gravados, 4);
        assert!(saida.contains("0 diferenças"));
        assert!(saida.find("rm -- ").unwrap() < saida.find("rmdir -- ").unwrap());
        assert_eq!(fotografia::percorrer(pasta.caminho()).unwrap(), antes_de_tudo);
    }

    #[test]
    fn cenario_10_nada_a_remover_nao_pergunta() {
        let (pasta, resultados) = (Pasta::de_ensaio("remover-nada"), Pasta::vazia("remover-nada-resultados"));
        let (codigo, saida, ultima, gravados) = remover_com(&pasta, &resultados, Erro::Nenhum, "REMOVER\n");
        assert_eq!((codigo, gravados), (0, 0));
        assert_eq!(ultima, "VEREDITO: nada-a-remover [ENSAIO]");
        assert!(saida.contains("não há o que remover") && !saida.contains("Digite"));
    }

    #[test]
    fn resposta_diferente_nao_apaga() {
        let (pasta, resultados) = (Pasta::de_ensaio("remover-nao"), Pasta::vazia("remover-nao-resultados"));
        std::fs::create_dir(pasta.caminho().join("EFI/iagOS")).unwrap();
        std::fs::write(pasta.caminho().join("EFI/iagOS/iagos.efi"), "x").unwrap();
        let (codigo, _, ultima, gravados) = remover_com(&pasta, &resultados, Erro::Nenhum, "remover\n");
        assert_eq!((codigo, gravados), (1, 0));
        assert_eq!(ultima, "VEREDITO: cancelado [ENSAIO]");
        assert!(pasta.caminho().join("EFI/iagOS/iagos.efi").is_file());
    }

    #[test]
    fn remove_subpastas_do_mais_fundo_para_cima_e_sem_autorizacao_so_lista() {
        let (pasta, resultados) = (Pasta::de_ensaio("remover-fundo"), Pasta::vazia("remover-fundo-resultados"));
        std::fs::create_dir_all(pasta.caminho().join("EFI/iagOS/sub")).unwrap();
        std::fs::write(pasta.caminho().join("EFI/iagOS/sub/a"), "a").unwrap();
        std::fs::write(pasta.caminho().join("EFI/iagOS/b"), "b").unwrap();

        let (codigo, saida, ultima, gravados) = remover_com(&pasta, &resultados, Erro::SemAutorizacao, "REMOVER\n");
        assert_eq!((codigo, gravados), (1, 0));
        assert_eq!(ultima, "VEREDITO: recusado sem-autorizacao [ENSAIO]");
        assert!(saida.contains("rmdir -- "));

        let (codigo, saida, _, _) = remover_com(&pasta, &resultados, Erro::Nenhum, "REMOVER\n");
        assert_eq!(codigo, 0, "{saida}");
        assert!(!pasta.caminho().join("EFI/iagOS").exists());
        assert!(pasta.caminho().join("EFI/ubuntu/grub.cfg").is_file());
    }

    #[test]
    fn diferenca_fora_da_pasta_na_remocao() {
        let (pasta, resultados) = (Pasta::de_ensaio("remover-fora"), Pasta::vazia("remover-fora-resultados"));
        std::fs::create_dir(pasta.caminho().join("EFI/iagOS")).unwrap();
        let (codigo, saida, ultima, _) = remover_com(&pasta, &resultados, Erro::ForaApagado, "REMOVER\n");
        assert_eq!(codigo, 1);
        assert_eq!(ultima, "VEREDITO: falha diferenca-fora-da-pasta [ENSAIO]");
        assert!(saida.contains("apagado: EFI/BOOT/fbx64.efi"));
    }
}
