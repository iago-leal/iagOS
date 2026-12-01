//! `vaio instalar`: copia o carregador e o núcleo para `EFI/iagOS`, com o quadro, a palavra
//! `INSTALAR` e as duas fotografias (RF-02 a RF-11).

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use super::fotografia::{self, Entrada, Tipo};
use super::{
    Autorizacao, CARREGADOR, CONFIRMA_INSTALAR, ESPACO_MINIMO, Fim, Maquina, NUCLEO, PASTA_DO_IAGOS, Passo, conferir,
    encerrar, gravar_entre_fotografias, legivel, listar_comandos, perguntar, quadro_da_identidade, roteiro,
    sem_autorizacao,
};
use crate::sha256;

pub const ROTEIRO: &str = "roteiro.txt";

/// Os binários que acabaram de ligar na máquina virtual.
#[derive(Clone, Debug)]
pub struct Origens {
    pub carregador: PathBuf,
    pub nucleo: PathBuf,
}

/// Um arquivo a instalar: nome na partição, origem, tamanho e hash da origem.
struct Novo {
    nome: &'static str,
    origem: PathBuf,
    tamanho: u64,
    sha256: String,
}

impl Novo {
    fn destino(&self) -> String {
        format!("{PASTA_DO_IAGOS}/{}", self.nome)
    }
}

/// Os passos da instalação; a pasta só é criada se faltar.
fn plano(novos: &[Novo], pasta_existe: bool) -> Vec<Passo> {
    let mut plano = Vec::new();
    if !pasta_existe {
        plano.push(Passo::CriarPasta(PASTA_DO_IAGOS.to_string()));
    }
    for novo in novos {
        plano.push(Passo::Copiar { origem: novo.origem.clone(), destino: novo.destino() });
    }
    plano.push(Passo::Descarregar(PASTA_DO_IAGOS.to_string()));
    plano
}

/// A entrada da partição com esse caminho, sem diferenciar maiúsculas (FAT).
fn achar<'a>(entradas: &'a [Entrada], caminho: &str) -> Option<&'a Entrada> {
    entradas.iter().find(|entrada| entrada.caminho.eq_ignore_ascii_case(caminho))
}

pub fn instalar(
    maquina: &mut dyn Maquina,
    origens: &Origens,
    resultados: &Path,
    entrada: &mut dyn BufRead,
    saida: &mut dyn Write,
) -> i32 {
    let ensaio = maquina.ensaio();
    let (particao, disco) = match conferir(maquina, saida) {
        Ok(identidade) => identidade,
        Err(fim) => return encerrar(saida, ensaio, fim),
    };
    if particao.livre < ESPACO_MINIMO {
        diga!(saida, "espaço livre insuficiente na partição EFI: {} livres, mínimo {}; nada foi gravado", legivel(particao.livre), legivel(ESPACO_MINIMO));
        return encerrar(saida, ensaio, Fim::recusa("espaco-insuficiente"));
    }

    let mut novos = Vec::new();
    for (nome, origem) in [(CARREGADOR, &origens.carregador), (NUCLEO, &origens.nucleo)] {
        let lido = std::fs::metadata(origem).and_then(|dados| Ok((dados.len(), sha256::de_arquivo(origem)?)));
        match lido {
            Ok((tamanho, sha256)) => novos.push(Novo { nome, origem: origem.clone(), tamanho, sha256 }),
            Err(erro) => {
                diga!(saida, "não foi possível ler {}: {erro}", origem.display());
                return encerrar(saida, ensaio, Fim::ambiente("origem-ilegivel"));
            }
        }
    }
    let atuais = match fotografia::percorrer(maquina.montagem()) {
        Ok(entradas) => entradas,
        Err(erro) => {
            diga!(saida, "não foi possível percorrer a partição: {erro}");
            return encerrar(saida, ensaio, Fim::ambiente("particao-ilegivel"));
        }
    };
    let pasta_existe = achar(&atuais, PASTA_DO_IAGOS).is_some_and(|entrada| entrada.tipo == Tipo::Pasta);
    let plano = plano(&novos, pasta_existe);

    quadro_da_identidade(maquina, &particao, &disco, saida);
    diga!(saida, "arquivos:");
    for novo in &novos {
        diga!(saida, "  {:<11} {:>9} bytes  sha256 {}  (de {})", novo.nome, novo.tamanho, novo.sha256, novo.origem.display());
        if pasta_existe {
            match achar(&atuais, &novo.destino()) {
                Some(velho) => diga!(saida, "  {:<11} {:>9} bytes  sha256 {}  (instalado hoje; será substituído)", "", velho.tamanho, velho.sha256),
                None => diga!(saida, "  {:<11} (não instalado hoje)", ""),
            }
        }
    }
    diga!(saida, "comandos, nesta ordem:");
    listar_comandos(maquina, &plano, saida);
    diga!(saida, "nada fora de {PASTA_DO_IAGOS} nem a NVRAM serão alterados; o antes e o depois serão fotografados.");

    if maquina.autorizacao() == Autorizacao::Nenhuma {
        let fim = sem_autorizacao(maquina, &plano, saida);
        return encerrar(saida, ensaio, fim);
    }
    if !perguntar(entrada, saida, CONFIRMA_INSTALAR, "gravar") {
        diga!(saida, "instalação cancelada; nada foi gravado");
        return encerrar(saida, ensaio, Fim::cancelado());
    }

    let gravacao = match gravar_entre_fotografias(maquina, &plano, "copiando", resultados, saida) {
        Ok(gravacao) => gravacao,
        Err(fim) => return encerrar(saida, ensaio, fim),
    };
    let mut copia_confere = true;
    for novo in &novos {
        match achar(&gravacao.depois.dentro, &novo.destino()) {
            Some(gravado) if gravado.sha256 == novo.sha256 => diga!(saida, "confere: {}", novo.destino()),
            gravado => {
                copia_confere = false;
                let encontrado = gravado.map_or("ausente".to_string(), |gravado| gravado.sha256.clone());
                diga!(saida, "NÃO confere: {} (origem {}, gravado {encontrado})", novo.destino(), novo.sha256);
            }
        }
    }
    if !gravacao.diferencas.is_empty() {
        return encerrar(saida, ensaio, Fim::falha("diferenca-fora-da-pasta"));
    }
    if gravacao.erro.is_some() {
        diga!(saida, "a instalação ficou incompleta; para limpar: cargo bancada vaio remover");
        return encerrar(saida, ensaio, Fim::falha("gravacao-falhou"));
    }
    if !copia_confere {
        diga!(saida, "a cópia não confere; repita a instalação ou limpe com: cargo bancada vaio remover");
        return encerrar(saida, ensaio, Fim::falha("copia-nao-confere"));
    }

    let roteiro = roteiro::texto(&particao.uuid, ensaio);
    diga!(saida);
    let _ = write!(saida, "{roteiro}");
    let arquivo = resultados.join(ROTEIRO);
    match std::fs::write(&arquivo, &roteiro) {
        Ok(()) => diga!(saida, "\nroteiro: {}", arquivo.display()),
        Err(erro) => diga!(saida, "\naviso: não foi possível gravar {}: {erro}", arquivo.display()),
    }
    encerrar(saida, ensaio, Fim::feito("instalado"))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::vaio::apoio::{Duble, Erro, Pasta, origens, texto, ultima_linha};
    use crate::vaio::{ANTES, DEPOIS};
    use std::fs;

    struct Rodada {
        codigo: i32,
        saida: String,
        ultima: String,
        gravados: usize,
    }

    fn rodar(pasta: &Pasta, resultados: &Pasta, origens: &Origens, erro: Erro, resposta: &str) -> Rodada {
        let mut maquina = Duble::novo(pasta, erro);
        let mut saida = Vec::new();
        let codigo = instalar(&mut maquina, origens, resultados.caminho(), &mut resposta.as_bytes(), &mut saida);
        Rodada { codigo, saida: texto(&saida), ultima: ultima_linha(&saida), gravados: maquina.gravados.len() }
    }

    #[test]
    fn cenario_2_instalacao_confirmada() {
        let (pasta, resultados) = (Pasta::de_ensaio("instalar-ok"), Pasta::vazia("instalar-ok-resultados"));
        let fontes = Pasta::vazia("instalar-ok-origens");
        let origens = origens(&fontes, "1");
        let fora_antes = fotografia::tirar(pasta.caminho(), String::new()).unwrap().fora;

        let rodada = rodar(&pasta, &resultados, &origens, Erro::Nenhum, "INSTALAR\n");
        assert_eq!(rodada.codigo, 0, "{}", rodada.saida);
        assert_eq!(rodada.ultima, "VEREDITO: instalado [ENSAIO]");
        for (nome, origem) in [("iagos.efi", &origens.carregador), ("nucleo.elf", &origens.nucleo)] {
            let gravado = pasta.caminho().join("EFI/iagOS").join(nome);
            assert_eq!(sha256::de_arquivo(&gravado).unwrap(), sha256::de_arquivo(origem).unwrap());
        }
        assert_eq!(fotografia::tirar(pasta.caminho(), String::new()).unwrap().fora, fora_antes);
        assert!(rodada.saida.contains("0 diferenças"));
        assert!(rodada.saida.contains("chainloader /EFI/iagOS/iagos.efi"));
        assert!(rodada.saida.contains("QUADRO DE CONFIRMAÇÃO [ENSAIO]"));
        assert!(rodada.saida.contains("mkdir -- "));
        let ordem: Vec<usize> =
            ["fotografando", "copiando", "conferindo"].iter().map(|etapa| rodada.saida.find(etapa).unwrap()).collect();
        assert!(ordem.windows(2).all(|par| par[0] < par[1]));
        for arquivo in [ANTES, DEPOIS, ROTEIRO] {
            assert!(resultados.caminho().join(arquivo).is_file(), "{arquivo}");
        }
        let depois = fs::read_to_string(resultados.caminho().join(DEPOIS)).unwrap();
        assert!(depois.contains("# modo: ENSAIO") && depois.contains("0 diferenças"));
        assert!(fs::read_to_string(resultados.caminho().join(ROTEIRO)).unwrap().starts_with("ENSAIO:"));
    }

    #[test]
    fn cenario_3_resposta_diferente_nao_grava() {
        let (pasta, resultados) = (Pasta::de_ensaio("instalar-nao"), Pasta::vazia("instalar-nao-resultados"));
        let fontes = Pasta::vazia("instalar-nao-origens");
        let origens = origens(&fontes, "1");
        let antes = fotografia::percorrer(pasta.caminho()).unwrap();
        for resposta in ["sim\n", "instalar\n", "", "\n", " INSTALAR!\n"] {
            let rodada = rodar(&pasta, &resultados, &origens, Erro::Nenhum, resposta);
            assert_eq!((rodada.codigo, rodada.gravados), (1, 0), "{resposta:?}");
            assert_eq!(rodada.ultima, "VEREDITO: cancelado [ENSAIO]");
        }
        assert_eq!(fotografia::percorrer(pasta.caminho()).unwrap(), antes);
        assert!(!resultados.caminho().join(ANTES).exists());
    }

    #[test]
    fn cenario_4_identidade_diferente() {
        let (pasta, resultados) = (Pasta::de_ensaio("instalar-identidade"), Pasta::vazia("instalar-identidade-resultados"));
        let fontes = Pasta::vazia("instalar-identidade-origens");
        let origens = origens(&fontes, "1");
        let rodada = rodar(&pasta, &resultados, &origens, Erro::UuidDiferente, "INSTALAR\n");
        assert_eq!((rodada.codigo, rodada.gravados), (1, 0));
        assert_eq!(rodada.ultima, "VEREDITO: recusado identidade-diferente [ENSAIO]");
        assert!(rodada.saida.contains("esperado 4599-11D6, encontrado ABCD-1234"));
        let rodada = rodar(&pasta, &resultados, &origens, Erro::PtuuidDiferente, "INSTALAR\n");
        assert_eq!(rodada.gravados, 0);
        assert!(rodada.saida.contains("esperado 2356be1a-4d26-468a-ab46-af771cd19f2e, encontrado c8e6a633"));
        assert!(!rodada.saida.contains("Digite"));
    }

    #[test]
    fn cenario_5_sem_montagem_ou_sem_espaco() {
        let (pasta, resultados) = (Pasta::de_ensaio("instalar-montagem"), Pasta::vazia("instalar-montagem-resultados"));
        let fontes = Pasta::vazia("instalar-montagem-origens");
        let origens = origens(&fontes, "1");
        let rodada = rodar(&pasta, &resultados, &origens, Erro::SemMontagem, "INSTALAR\n");
        assert_eq!(rodada.ultima, "VEREDITO: recusado particao-nao-montada [ENSAIO]");
        assert!(rodada.saida.contains("sudo mount /boot/efi") && !rodada.saida.contains("Digite"));
        let rodada = rodar(&pasta, &resultados, &origens, Erro::SemEspaco, "INSTALAR\n");
        assert_eq!(rodada.ultima, "VEREDITO: recusado espaco-insuficiente [ENSAIO]");
        assert!(!rodada.saida.contains("Digite"));
        assert_eq!(rodada.gravados, 0);
    }

    #[test]
    fn cenario_6_diferenca_fora_da_pasta() {
        for (erro, esperado) in [
            (Erro::ForaAlterado, "alterado: EFI/ubuntu/grub.cfg"),
            (Erro::ForaCriado, "criado: EFI/ubuntu/intruso.efi"),
            (Erro::ForaApagado, "apagado: EFI/BOOT/fbx64.efi"),
            (Erro::NvramAlterada, "NVRAM alterada"),
        ] {
            let (pasta, resultados) = (Pasta::de_ensaio("instalar-fora"), Pasta::vazia("instalar-fora-resultados"));
            let fontes = Pasta::vazia("instalar-fora-origens");
            let origens = origens(&fontes, "1");
            let rodada = rodar(&pasta, &resultados, &origens, erro, "INSTALAR\n");
            assert_eq!(rodada.codigo, 1, "{erro:?}");
            assert_eq!(rodada.ultima, "VEREDITO: falha diferenca-fora-da-pasta [ENSAIO]");
            assert!(rodada.saida.contains(esperado), "{erro:?}: {}", rodada.saida);
            assert!(rodada.saida.contains("NÃO reinicie"));
            assert!(fs::read_to_string(resultados.caminho().join(DEPOIS)).unwrap().contains(esperado));
        }
    }

    #[test]
    fn cenario_7_copia_que_nao_confere() {
        let (pasta, resultados) = (Pasta::de_ensaio("instalar-copia"), Pasta::vazia("instalar-copia-resultados"));
        let fontes = Pasta::vazia("instalar-copia-origens");
        let origens = origens(&fontes, "1");
        let rodada = rodar(&pasta, &resultados, &origens, Erro::CopiaCorrompida, "INSTALAR\n");
        assert_eq!(rodada.codigo, 1);
        assert_eq!(rodada.ultima, "VEREDITO: falha copia-nao-confere [ENSAIO]");
        assert!(rodada.saida.contains("NÃO confere: EFI/iagOS/iagos.efi"));
        assert!(rodada.saida.contains("NÃO confere: EFI/iagOS/nucleo.elf"));
    }

    #[test]
    fn cenario_8_instalacao_por_cima() {
        let (pasta, resultados) = (Pasta::de_ensaio("instalar-cima"), Pasta::vazia("instalar-cima-resultados"));
        let fontes = Pasta::vazia("instalar-cima-origens");
        let (velhas, novas) = (origens(&fontes, "velha"), origens(&fontes, "nova"));
        assert_eq!(rodar(&pasta, &resultados, &velhas, Erro::Nenhum, "INSTALAR\n").codigo, 0);

        let rodada = rodar(&pasta, &resultados, &novas, Erro::Nenhum, "INSTALAR\n");
        assert_eq!(rodada.codigo, 0, "{}", rodada.saida);
        let hash = |caminho: &Path| sha256::de_arquivo(caminho).unwrap();
        assert!(rodada.saida.contains(&format!("sha256 {}  (instalado hoje; será substituído)", hash(&velhas.carregador))));
        assert!(rodada.saida.contains(&format!("sha256 {}  (de ", hash(&novas.carregador))));
        assert!(!rodada.saida.contains("mkdir"));
        assert_eq!(hash(&pasta.caminho().join("EFI/iagOS/iagos.efi")), hash(&novas.carregador));
        assert_eq!(hash(&pasta.caminho().join("EFI/iagOS/nucleo.elf")), hash(&novas.nucleo));
    }

    #[test]
    fn cenario_11_sem_autorizacao() {
        let (pasta, resultados) = (Pasta::de_ensaio("instalar-sudo"), Pasta::vazia("instalar-sudo-resultados"));
        let fontes = Pasta::vazia("instalar-sudo-origens");
        let origens = origens(&fontes, "1");
        let rodada = rodar(&pasta, &resultados, &origens, Erro::SemAutorizacao, "INSTALAR\n");
        assert_eq!((rodada.codigo, rodada.gravados), (1, 0));
        assert_eq!(rodada.ultima, "VEREDITO: recusado sem-autorizacao [ENSAIO]");
        assert!(!rodada.saida.contains("Digite"));
        let depois_do_aviso = rodada.saida.split("um por linha:\n").nth(1).unwrap();
        let comandos: Vec<&str> = depois_do_aviso.lines().take_while(|linha| !linha.starts_with("VEREDITO")).collect();
        assert_eq!(comandos.len(), 4);
        assert!(comandos[0].starts_with("mkdir -- ") && comandos[1].starts_with("cp -- ") && comandos[3].starts_with("sync -f "));
        assert!(!pasta.caminho().join("EFI/iagOS").exists());
    }

    #[test]
    fn gravacao_que_falha_para_e_e_acusada() {
        let (pasta, resultados) = (Pasta::de_ensaio("instalar-falha"), Pasta::vazia("instalar-falha-resultados"));
        let fontes = Pasta::vazia("instalar-falha-origens");
        let origens = origens(&fontes, "1");
        let rodada = rodar(&pasta, &resultados, &origens, Erro::GravacaoFalha, "INSTALAR\n");
        assert_eq!(rodada.ultima, "VEREDITO: falha gravacao-falhou [ENSAIO]");
        assert!(rodada.saida.contains("a gravação parou"));
    }
}
