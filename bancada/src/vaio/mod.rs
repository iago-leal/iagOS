//! Instalação do iagOS na partição EFI interna do Vaio (`cargo bancada vaio <ação>`).
//!
//! A ferramenta só grava dentro de `EFI/iagOS`, depois do quadro e da palavra digitada, e cerca
//! cada gravação de duas fotografias da partição e da NVRAM. Os fluxos falam com a máquina pela
//! interface `Maquina`: a real (`real.rs`) e a de ensaio (`ensaio.rs`), em que uma pasta faz o
//! papel da partição.
//!
//! Especificação: `_reversa_sdd/sdd/instalacao-no-vaio.md`.

use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ambiente;
use crate::ciclo::{self, Pedido};
use crate::compilacao::Quebra;
use crate::sinais;
use crate::veredito::{self, Resultado};

/// Escreve uma linha na saída do fluxo. Erro de escrita na saída não interrompe a gravação.
macro_rules! diga {
    ($saida:expr) => {{
        let _ = writeln!($saida);
    }};
    ($saida:expr, $($argumento:tt)*) => {{
        let _ = writeln!($saida, $($argumento)*);
    }};
}

#[cfg(test)]
mod apoio;
mod ensaio;
mod fotografia;
mod instalar;
mod investigar;
mod real;
mod remover;
mod roteiro;

/// UUID do sistema de arquivos da partição EFI interna.
pub const UUID_ESPERADO: &str = "4599-11D6";
/// PTUUID da tabela de partições do disco interno (Kingston SA400S37480G).
pub const PTUUID_ESPERADO: &str = "2356be1a-4d26-468a-ab46-af771cd19f2e";
/// Onde o Ubuntu monta a partição EFI.
pub const PONTO_DE_MONTAGEM: &str = "/boot/efi";
/// A única pasta da partição em que a ferramenta grava.
pub const PASTA_DO_IAGOS: &str = "EFI/iagOS";
/// Nomes dos dois arquivos instalados.
pub const CARREGADOR: &str = "iagos.efi";
pub const NUCLEO: &str = "nucleo.elf";
/// Espaço livre mínimo para instalar.
pub const ESPACO_MINIMO: u64 = 2 * 1024 * 1024;
/// Palavras de confirmação.
pub const CONFIRMA_INSTALAR: &str = "INSTALAR";
pub const CONFIRMA_REMOVER: &str = "REMOVER";
/// Pastas de resultados, dentro de `target/bancada/`.
const RESULTADOS: &str = "vaio";
const RESULTADOS_DO_ENSAIO: &str = "vaio-ensaio";

/// A partição EFI como a máquina a informa.
#[derive(Clone, Debug)]
pub struct Particao {
    pub dispositivo: String,
    /// Nome curto do disco que contém a partição (`sda`).
    pub disco: String,
    pub uuid: String,
    pub partuuid: String,
    pub tipo: String,
    pub livre: u64,
    pub tamanho: u64,
}

/// O disco da partição.
#[derive(Clone, Debug)]
pub struct Disco {
    pub nome: String,
    pub ptuuid: String,
    pub modelo: String,
    pub tamanho: u64,
    pub transporte: String,
}

#[derive(Clone, Debug)]
pub struct Firmware {
    pub produto: String,
    pub versao: String,
    pub data: String,
    pub secure_boot: Option<bool>,
}

/// Como os comandos de gravação vão receber poder de administrador.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Autorizacao {
    /// Ensaio: grava sem poder de administrador.
    Dispensada,
    /// Autorização do `sudo` já aberta no terminal.
    Aberta,
    /// Arquivo entregue ao `sudo` como entrada padrão.
    Arquivo(PathBuf),
    Nenhuma,
}

/// Um passo de gravação. Os caminhos são relativos à raiz da partição, com `/`; o vazio é a
/// própria raiz.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Passo {
    CriarPasta(String),
    Copiar { origem: PathBuf, destino: String },
    /// Força a descarga dos dados do sistema de arquivos para o disco.
    Descarregar(String),
    Apagar(String),
    ApagarPasta(String),
}

/// O que os fluxos pedem à máquina.
pub trait Maquina {
    fn ensaio(&self) -> bool;
    /// Raiz da partição: o ponto de montagem, ou a pasta de ensaio.
    fn montagem(&self) -> &Path;
    /// `None` quando a partição não está montada.
    fn particao(&self) -> Result<Option<Particao>, String>;
    fn disco(&self, particao: &Particao) -> Result<Disco, String>;
    fn nvram(&self) -> Result<String, String>;
    fn firmware(&self) -> Firmware;
    fn autorizacao(&self) -> Autorizacao;
    /// O comando exato que o passo executa, como aparece no quadro.
    fn descrever(&self, passo: &Passo) -> String;
    fn gravar(&mut self, passo: &Passo) -> Result<(), String>;
}

/// Caminho absoluto de um caminho relativo à raiz da partição.
pub fn absoluto(raiz: &Path, relativo: &str) -> PathBuf {
    if relativo.is_empty() { raiz.to_path_buf() } else { raiz.join(relativo) }
}

/// Como um fluxo terminou: vira a última linha da saída e o código de saída.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fim {
    pub resultado: &'static str,
    pub motivo: Option<String>,
    pub codigo: i32,
}

impl Fim {
    pub fn feito(resultado: &'static str) -> Fim {
        Fim { resultado, motivo: None, codigo: 0 }
    }

    pub fn recusa(motivo: &str) -> Fim {
        Fim { resultado: "recusado", motivo: Some(motivo.to_string()), codigo: 1 }
    }

    pub fn falha(motivo: &str) -> Fim {
        Fim { resultado: "falha", motivo: Some(motivo.to_string()), codigo: 1 }
    }

    pub fn cancelado() -> Fim {
        Fim { resultado: "cancelado", motivo: None, codigo: 1 }
    }

    pub fn ambiente(motivo: &str) -> Fim {
        Fim { resultado: "erro-de-ambiente", motivo: Some(motivo.to_string()), codigo: 3 }
    }

    /// `VEREDITO: <resultado> [motivo]`, com a marca `[ENSAIO]` no ensaio.
    pub fn linha(&self, ensaio: bool) -> String {
        let mut linha = format!("VEREDITO: {}", self.resultado);
        if let Some(motivo) = &self.motivo {
            linha.push(' ');
            linha.push_str(motivo);
        }
        if ensaio {
            linha.push_str(" [ENSAIO]");
        }
        linha
    }
}

/// Imprime a linha do veredito, sempre a última, e devolve o código de saída.
pub fn encerrar(saida: &mut dyn Write, ensaio: bool, fim: Fim) -> i32 {
    diga!(saida, "{}", fim.linha(ensaio));
    let _ = saida.flush();
    fim.codigo
}

/// Confere a montagem e a identidade da partição e do disco. Em recusa, já explicou o motivo.
pub fn conferir(maquina: &dyn Maquina, saida: &mut dyn Write) -> Result<(Particao, Disco), Fim> {
    let particao = match maquina.particao() {
        Ok(Some(particao)) => particao,
        Ok(None) => {
            diga!(saida, "a partição EFI não está montada em {}; nada foi gravado", maquina.montagem().display());
            diga!(saida, "para montar: sudo mount {PONTO_DE_MONTAGEM}");
            return Err(Fim::recusa("particao-nao-montada"));
        }
        Err(erro) => {
            diga!(saida, "não foi possível ler a partição EFI: {erro}");
            return Err(Fim::ambiente("particao-ilegivel"));
        }
    };
    let disco = match maquina.disco(&particao) {
        Ok(disco) => disco,
        Err(erro) => {
            diga!(saida, "não foi possível ler o disco da partição: {erro}");
            return Err(Fim::ambiente("disco-ilegivel"));
        }
    };
    let diferencas = diferencas_de_identidade(&particao, &disco);
    if !diferencas.is_empty() {
        diga!(saida, "a identidade não confere; nada foi gravado:");
        for diferenca in diferencas {
            diga!(saida, "  {diferenca}");
        }
        return Err(Fim::recusa("identidade-diferente"));
    }
    Ok((particao, disco))
}

fn diferencas_de_identidade(particao: &Particao, disco: &Disco) -> Vec<String> {
    let mut diferencas = Vec::new();
    if !particao.uuid.eq_ignore_ascii_case(UUID_ESPERADO) {
        diferencas.push(format!("UUID da partição: esperado {UUID_ESPERADO}, encontrado {}", particao.uuid));
    }
    if !disco.ptuuid.eq_ignore_ascii_case(PTUUID_ESPERADO) {
        diferencas.push(format!("PTUUID do disco: esperado {PTUUID_ESPERADO}, encontrado {}", disco.ptuuid));
    }
    diferencas
}

/// Fotografias gravadas em cada instalação e remoção.
pub const ANTES: &str = "antes.txt";
pub const DEPOIS: &str = "depois.txt";

/// Primeiras linhas do quadro de confirmação: o disco, a partição e a montagem.
pub fn quadro_da_identidade(maquina: &dyn Maquina, particao: &Particao, disco: &Disco, saida: &mut dyn Write) {
    let marca = if maquina.ensaio() { " [ENSAIO]" } else { "" };
    diga!(saida, "==================== QUADRO DE CONFIRMAÇÃO{marca} ====================");
    diga!(saida, "disco:      {} {}, {} ({}), PTUUID {} (confere)", disco.nome, disco.modelo, legivel(disco.tamanho), disco.transporte, disco.ptuuid);
    diga!(saida, "partição:   {} {}, UUID {} (confere), PARTUUID {}, {} livres", particao.dispositivo, particao.tipo, particao.uuid, particao.partuuid, legivel(particao.livre));
    diga!(saida, "montagem:   {}", maquina.montagem().display());
    diga!(saida, "só grava em: {}", absoluto(maquina.montagem(), PASTA_DO_IAGOS).display());
}

/// Lista dos comandos do plano, um por linha.
pub fn listar_comandos(maquina: &dyn Maquina, plano: &[Passo], saida: &mut dyn Write) {
    for passo in plano {
        diga!(saida, "  {}", maquina.descrever(passo));
    }
}

/// Sem poder de administrador: nada é gravado e os comandos ficam para o criador (RF-09).
pub fn sem_autorizacao(maquina: &dyn Maquina, plano: &[Passo], saida: &mut dyn Write) -> Fim {
    diga!(saida, "sem autorização de administrador: nada foi gravado.");
    diga!(saida, "para autorizar, rode `sudo -v` neste terminal e repita, ou use --arquivo-da-senha <arquivo>.");
    diga!(saida, "os comandos de gravação, um por linha:");
    for passo in plano {
        diga!(saida, "{}", maquina.descrever(passo));
    }
    Fim::recusa("sem-autorizacao")
}

/// O que aconteceu entre as duas fotografias.
pub struct Gravacao {
    pub depois: fotografia::Fotografia,
    /// Primeiro comando que falhou; os seguintes não rodaram.
    pub erro: Option<String>,
    pub diferencas: Vec<fotografia::Diferenca>,
}

/// Fotografa, executa o plano, fotografa de novo e compara (RF-04, RF-06). A fotografia de
/// antes é gravada antes do primeiro comando; sem ela, nada é gravado.
pub fn gravar_entre_fotografias(
    maquina: &mut dyn Maquina,
    plano: &[Passo],
    etapa: &str,
    resultados: &Path,
    saida: &mut dyn Write,
) -> Result<Gravacao, Fim> {
    let ensaio = maquina.ensaio();
    diga!(saida, "fotografando");
    let nvram = maquina.nvram().map_err(|erro| {
        diga!(saida, "não foi possível ler a NVRAM: {erro}; nada foi gravado");
        Fim::ambiente("nvram-ilegivel")
    })?;
    let antes = fotografia::tirar(maquina.montagem(), nvram).map_err(|erro| {
        diga!(saida, "não foi possível fotografar a partição: {erro}; nada foi gravado");
        Fim::ambiente("particao-ilegivel")
    })?;
    let arquivo = resultados.join(ANTES);
    std::fs::write(&arquivo, antes.texto(ensaio, "antes", &agora(), maquina.montagem())).map_err(|erro| {
        diga!(saida, "não foi possível gravar {}: {erro}; nada foi gravado", arquivo.display());
        Fim::ambiente("resultados-nao-gravados")
    })?;

    diga!(saida, "{etapa}");
    let _ = saida.flush();
    let mut erro = None;
    for passo in plano {
        if let Err(falha) = maquina.gravar(passo) {
            diga!(saida, "a gravação parou: {falha}");
            erro = Some(falha);
            break;
        }
    }

    diga!(saida, "conferindo");
    let depois = maquina
        .nvram()
        .and_then(|nvram| fotografia::tirar(maquina.montagem(), nvram))
        .map_err(|falha| {
            diga!(saida, "não foi possível fotografar depois da gravação: {falha}");
            diga!(saida, "NÃO reinicie o computador antes de conferir a partição com `cargo bancada vaio investigar`.");
            Fim::falha("fotografia-de-depois-falhou")
        })?;
    let diferencas = fotografia::comparar(&antes, &depois);
    let mut texto = depois.texto(ensaio, "depois", &agora(), maquina.montagem());
    texto.push_str("\n[comparação com antes.txt, fora de EFI/iagOS e na NVRAM]\n");
    if diferencas.is_empty() {
        texto.push_str("0 diferenças\n");
        diga!(saida, "0 diferenças fora de {PASTA_DO_IAGOS} e na NVRAM");
    } else {
        diga!(saida, "{} diferença(s) fora de {PASTA_DO_IAGOS} ou na NVRAM:", diferencas.len());
        for diferenca in &diferencas {
            texto.push_str(&diferenca.texto());
            texto.push('\n');
            diga!(saida, "  {}", diferenca.texto());
        }
        diga!(saida, "NÃO reinicie o computador: confira as diferenças acima antes, com o criador.");
    }
    let arquivo = resultados.join(DEPOIS);
    if let Err(falha) = std::fs::write(&arquivo, texto) {
        diga!(saida, "aviso: não foi possível gravar {}: {falha}", arquivo.display());
    }
    Ok(Gravacao { depois, erro, diferencas })
}

/// Lê a resposta digitada. Interrupção durante a espera encerra na hora.
pub fn perguntar(entrada: &mut dyn BufRead, saida: &mut dyn Write, palavra: &str, acao: &str) -> bool {
    let _ = write!(saida, "Digite {palavra} para {acao} (qualquer outra coisa cancela): ");
    let _ = saida.flush();
    sinais::sair_na_hora(true);
    let mut resposta = String::new();
    let lido = entrada.read_line(&mut resposta);
    sinais::sair_na_hora(false);
    diga!(saida);
    lido.is_ok() && resposta.trim() == palavra
}

/// Tamanho em unidades decimais, com vírgula: `480,1 GB`.
pub fn legivel(bytes: u64) -> String {
    const UNIDADES: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let mut valor = bytes as f64 / 1000.0;
    let mut unidade = 0;
    while valor >= 1000.0 && unidade + 1 < UNIDADES.len() {
        valor /= 1000.0;
        unidade += 1;
    }
    format!("{valor:.1} {}", UNIDADES[unidade]).replace('.', ",")
}

/// Data e hora em UTC, no formato da bancada.
pub fn agora() -> String {
    veredito::data_hora_utc(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |tempo| tempo.as_secs()))
}

/// Ações de `cargo bancada vaio`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acao {
    Investigar,
    Instalar,
    Remover,
}

/// A linha de comando de `cargo bancada vaio`, já lida.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opcoes {
    pub acao: Acao,
    pub ensaio: Option<PathBuf>,
    pub arquivo_da_senha: Option<PathBuf>,
}

/// Lê os argumentos que vêm depois de `vaio`.
pub fn ler_argumentos(argumentos: &[String]) -> Result<Opcoes, String> {
    let mut restantes = argumentos.iter();
    let acao = match restantes.next().map(String::as_str) {
        Some("investigar") => Acao::Investigar,
        Some("instalar") => Acao::Instalar,
        Some("remover") => Acao::Remover,
        Some(outra) => return Err(format!("ação desconhecida: vaio {outra}")),
        None => return Err("falta a ação: vaio investigar, vaio instalar ou vaio remover".to_string()),
    };
    let mut opcoes = Opcoes { acao, ensaio: None, arquivo_da_senha: None };
    while let Some(opcao) = restantes.next() {
        let destino = match opcao.as_str() {
            "--ensaio" => &mut opcoes.ensaio,
            "--arquivo-da-senha" => &mut opcoes.arquivo_da_senha,
            outro => return Err(format!("argumento a mais: {outro}")),
        };
        let Some(valor) = restantes.next().filter(|valor| !valor.starts_with("--")) else {
            return Err(format!("{opcao} precisa de um caminho"));
        };
        if destino.replace(PathBuf::from(valor)).is_some() {
            return Err(format!("{opcao} repetido"));
        }
    }
    if opcoes.ensaio.is_some() && opcoes.arquivo_da_senha.is_some() {
        return Err("o ensaio nunca usa poder de administrador: tire --arquivo-da-senha".to_string());
    }
    Ok(opcoes)
}

/// Roda uma ação na máquina real ou no ensaio, com a saída e a entrada padrão.
pub fn rodar(opcoes: Opcoes) -> i32 {
    if let Err(erro) = sinais::instalar() {
        eprintln!("aviso: {erro}");
    }
    let raiz = ambiente::raiz();
    let mut saida = io::stdout();
    let ensaio = opcoes.ensaio.is_some();

    let (mut maquina, resultados): (Box<dyn Maquina>, PathBuf) = match &opcoes.ensaio {
        Some(pasta) => match ensaio::MaquinaDeEnsaio::nova(pasta, &raiz) {
            Ok(maquina) => {
                diga!(saida, "ENSAIO: a pasta {} faz o papel da partição EFI; nada fora dela é gravado", maquina.montagem().display());
                (Box::new(maquina), raiz.join("target").join("bancada").join(RESULTADOS_DO_ENSAIO))
            }
            Err(erro) => {
                diga!(saida, "pasta de ensaio recusada: {erro}");
                return encerrar(&mut saida, true, Fim { resultado: "erro-de-uso", motivo: Some("ensaio-fora-do-lugar".into()), codigo: 3 });
            }
        },
        None => (
            Box::new(real::MaquinaReal::nova(opcoes.arquivo_da_senha.clone())),
            raiz.join("target").join("bancada").join(RESULTADOS),
        ),
    };
    if let Err(erro) = std::fs::create_dir_all(&resultados) {
        diga!(saida, "não foi possível criar {}: {erro}", resultados.display());
        return encerrar(&mut saida, ensaio, Fim::ambiente("resultados-nao-gravados"));
    }

    let entrada = io::stdin();
    let mut entrada = entrada.lock();
    match opcoes.acao {
        Acao::Investigar => investigar::investigar(maquina.as_ref(), &resultados, &mut saida),
        Acao::Remover => remover::remover(maquina.as_mut(), &resultados, &mut entrada, &mut saida),
        Acao::Instalar => match ligar_antes(&mut saida) {
            Ok(origens) => instalar::instalar(maquina.as_mut(), &origens, &resultados, &mut entrada, &mut saida),
            Err(codigo) => codigo,
        },
    }
}

/// Liga o iagOS na máquina virtual, com a comparação da tela, antes do quadro (RN-05). Devolve
/// os binários que ligaram ou, quando não ligou, o código de saída; a linha do veredito já foi
/// impressa.
fn ligar_antes(saida: &mut dyn Write) -> Result<instalar::Origens, i32> {
    let ambiente = match ambiente::conferir() {
        Ok(ambiente) => ambiente,
        Err(faltas) => {
            diga!(saida, "o ambiente não está pronto para ligar o iagOS:");
            for falta in faltas {
                diga!(saida, "  {falta}");
            }
            diga!(saida, "VEREDITO: erro-de-ambiente ambiente-incompleto");
            return Err(3);
        }
    };
    diga!(saida, "ligando o iagOS na máquina virtual antes de instalar");
    let _ = saida.flush();
    let execucao = match ciclo::executar(&ambiente, Pedido { quebra: Quebra::Nenhuma, comparar: true }) {
        Ok(execucao) => execucao,
        Err(erro) => {
            diga!(saida, "erro: {erro}");
            diga!(saida, "VEREDITO: erro-de-ambiente pasta-da-execucao");
            return Err(3);
        }
    };
    if execucao.veredito.resultado != Resultado::Sucesso {
        // A linha do veredito da máquina virtual continua sendo a última (cenário 13).
        return Err(execucao.veredito.codigo());
    }
    match execucao.binarios {
        Some(binarios) => Ok(instalar::Origens { carregador: binarios.carregador, nucleo: binarios.nucleo }),
        None => {
            diga!(saida, "VEREDITO: erro-de-ambiente binarios-ausentes");
            Err(3)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ler(texto: &str) -> Result<Opcoes, String> {
        let argumentos: Vec<String> = texto.split_whitespace().map(str::to_string).collect();
        ler_argumentos(&argumentos)
    }

    #[test]
    fn le_as_tres_acoes_e_as_opcoes() {
        assert_eq!(ler("investigar"), Ok(Opcoes { acao: Acao::Investigar, ensaio: None, arquivo_da_senha: None }));
        assert_eq!(
            ler("instalar --ensaio target/ensaio-vaio"),
            Ok(Opcoes { acao: Acao::Instalar, ensaio: Some("target/ensaio-vaio".into()), arquivo_da_senha: None })
        );
        assert_eq!(
            ler("remover --arquivo-da-senha /tmp/s"),
            Ok(Opcoes { acao: Acao::Remover, ensaio: None, arquivo_da_senha: Some("/tmp/s".into()) })
        );
    }

    #[test]
    fn recusa_linha_de_comando_errada() {
        assert!(ler("").unwrap_err().contains("falta a ação"));
        assert!(ler("formatar").unwrap_err().contains("ação desconhecida"));
        assert!(ler("instalar agora").unwrap_err().contains("argumento a mais"));
        assert!(ler("instalar --ensaio").unwrap_err().contains("precisa de um caminho"));
        assert!(ler("instalar --ensaio --arquivo-da-senha x").unwrap_err().contains("precisa de um caminho"));
        assert!(ler("instalar --ensaio a --ensaio b").unwrap_err().contains("repetido"));
        assert!(ler("instalar --ensaio a --arquivo-da-senha b").unwrap_err().contains("nunca usa"));
    }

    #[test]
    fn linha_do_veredito() {
        assert_eq!(Fim::feito("instalado").linha(true), "VEREDITO: instalado [ENSAIO]");
        assert_eq!(Fim::recusa("identidade-diferente").linha(false), "VEREDITO: recusado identidade-diferente");
        assert_eq!(Fim::cancelado().codigo, 1);
        assert_eq!(Fim::ambiente("x").codigo, 3);
    }

    #[test]
    fn tamanhos_legiveis() {
        assert_eq!(legivel(512), "512 B");
        assert_eq!(legivel(28_160), "28,2 KB");
        assert_eq!(legivel(480_103_981_056), "480,1 GB");
        assert_eq!(legivel(1_118_556_160), "1,1 GB");
    }
}
