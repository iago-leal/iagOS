//! O ciclo completo: compilar, ligar, observar o diário, fotografar, decidir e registrar.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::ambiente::Ambiente;
use crate::compilacao::{self, Binarios, Quebra};
use crate::diario::{self, Decisao, Leitor};
use crate::esp;
use crate::imagem::{self, Comparacao};
use crate::qemu::{self, Qemu};
use crate::qmp::Qmp;
use crate::sinais;
use crate::veredito::{self, Resultado, Veredito};

/// Tempo máximo entre o lançamento do QEMU e uma marca no diário.
const PRAZO_DO_BOOT: Duration = Duration::from_secs(20);
/// Espera entre a marca de sucesso e a foto, para a tela terminar de ser pintada.
const ESPERA_ANTES_DA_FOTO: Duration = Duration::from_millis(500);
/// Tempo máximo para o monitor do QEMU aceitar a conexão.
const PRAZO_DO_MONITOR: Duration = Duration::from_secs(5);
/// Intervalo entre duas leituras do diário.
const PASSO: Duration = Duration::from_millis(50);
/// Intervalo entre duas linhas de progresso.
const INTERVALO_DO_PROGRESSO: u64 = 5;
/// Quantas linhas do diário acompanham um veredito ruim.
const LINHAS_DO_DIARIO: usize = 20;
/// Saída do compilador, dentro da pasta da execução.
const COMPILACAO: &str = "compilacao.txt";
/// Nome do atalho para a execução mais recente.
const ULTIMA: &str = "ultima";

/// O que se pede a um ciclo.
#[derive(Clone, Copy, Debug)]
pub struct Pedido {
    pub quebra: Quebra,
    /// Comparar a foto com a imagem de referência quando o boot der certo.
    pub comparar: bool,
}

/// O que um ciclo devolve.
#[derive(Debug)]
pub struct Execucao {
    pub veredito: Veredito,
    /// Os binários que o ciclo compilou e ligou; `None` quando a compilação não chegou ao fim.
    pub binarios: Option<Binarios>,
}

/// O resultado de um ciclo antes de virar veredito.
struct Desfecho {
    resultado: Resultado,
    motivo: Option<String>,
    detalhe: Option<String>,
    boot_ms: Option<u64>,
    /// Saída de outro programa (compilador ou QEMU) que explica um erro de ambiente.
    saida: Option<String>,
    avisos: Vec<String>,
    binarios: Option<Binarios>,
}

impl Desfecho {
    fn novo(resultado: Resultado, motivo: Option<&str>) -> Desfecho {
        Desfecho { resultado, motivo: motivo.map(str::to_string), detalhe: None, boot_ms: None, saida: None, avisos: Vec::new(), binarios: None }
    }

    fn ambiente(motivo: &str, detalhe: impl Into<String>) -> Desfecho {
        let detalhe = Some(detalhe.into()).filter(|texto: &String| !texto.is_empty());
        Desfecho { detalhe, ..Desfecho::novo(Resultado::ErroDeAmbiente, Some(motivo)) }
    }

    fn interrompido() -> Desfecho {
        Desfecho::novo(Resultado::ErroDeAmbiente, Some("interrompido"))
    }
}

/// Como terminou a espera pelo diário.
enum Fim {
    Marca(Decisao),
    Tempo,
    Interrompido,
    /// O QEMU terminou sozinho; `true` quando saiu sem erro.
    Terminou(bool),
}

/// Roda um ciclo inteiro e imprime o relatório; a última linha impressa é a do veredito.
///
/// Só devolve erro quando nem a pasta da execução pôde ser criada.
pub fn executar(ambiente: &Ambiente, pedido: Pedido) -> Result<Execucao, String> {
    let inicio = Instant::now();
    let base = ambiente.pasta_da_bancada();
    let pasta = criar_pasta(&base, agora(), std::process::id())?;
    let commit = veredito::commit(&ambiente.raiz);

    let desfecho = rodar(ambiente, pedido, &pasta);

    let existente = |nome: &str| Some(pasta.join(nome)).filter(|arquivo| arquivo.is_file());
    let veredito = Veredito {
        resultado: desfecho.resultado,
        motivo: desfecho.motivo.clone(),
        detalhe: desfecho.detalhe.clone(),
        duracao_ms: milissegundos(inicio.elapsed()),
        boot_ms: desfecho.boot_ms,
        aceleracao: ambiente.aceleracao,
        modo_de_quebra: pedido.quebra,
        diario: existente(qemu::DIARIO),
        tela: existente(qemu::TELA),
        commit,
    };

    let mut avisos = desfecho.avisos;
    let registro = match veredito.gravar(&pasta) {
        Ok(arquivo) => Some(arquivo),
        Err(erro) => {
            avisos.push(format!("o veredito não foi gravado ({erro})"));
            None
        }
    };
    if let Err(erro) = apontar_ultima(&base, &pasta) {
        avisos.push(format!("o atalho {} não foi atualizado ({erro})", base.join(ULTIMA).display()));
    }

    relatar(&veredito, desfecho.saida.as_deref(), &avisos, registro.as_deref());
    Ok(Execucao { veredito, binarios: desfecho.binarios })
}

fn rodar(ambiente: &Ambiente, pedido: Pedido, pasta: &Path) -> Desfecho {
    println!("compilando");
    let binarios = match compilacao::compilar(ambiente, pedido.quebra, &pasta.join(COMPILACAO)) {
        Ok(binarios) => binarios,
        Err(compilacao::Erro::Falhou { saida }) => {
            return Desfecho { saida: Some(saida), ..Desfecho::novo(Resultado::ErroDeAmbiente, Some("compilacao-falhou")) };
        }
        Err(compilacao::Erro::NaoRodou(erro)) => return Desfecho::ambiente("compilacao-nao-rodou", erro),
        Err(compilacao::Erro::Interrompido) => return Desfecho::interrompido(),
    };
    if let Err(erro) = esp::montar(pasta, &binarios, pedido.quebra != Quebra::SemNucleo) {
        return Desfecho::ambiente("particao-efi-nao-montada", erro);
    }

    println!("ligando");
    let soquete = qemu::caminho_do_soquete(pasta);
    let lancamento = Instant::now();
    let desfecho = match Qemu::lancar(ambiente, pasta, &soquete) {
        Ok(mut maquina) => {
            let (desfecho, monitor) = observar(ambiente, pedido, pasta, &soquete, &mut maquina, lancamento);
            maquina.encerrar(monitor);
            desfecho
        }
        Err(erro) => Desfecho::ambiente("qemu-nao-subiu", erro),
    };
    qemu::limpar(pasta, &soquete);
    Desfecho { binarios: Some(binarios), ..desfecho }
}

/// Acompanha a máquina até o desfecho. Devolve também o monitor, para o encerramento.
fn observar(
    ambiente: &Ambiente,
    pedido: Pedido,
    pasta: &Path,
    soquete: &Path,
    maquina: &mut Qemu,
    lancamento: Instant,
) -> (Desfecho, Option<Qmp>) {
    let mut monitor = match conectar(pasta, soquete, maquina) {
        Ok(monitor) => monitor,
        Err(desfecho) => return (desfecho, None),
    };

    let (fim, decorrido) = aguardar(&pasta.join(qemu::DIARIO), maquina, lancamento);
    let mut desfecho = match fim {
        Fim::Marca(Decisao::Sucesso) => {
            sleep(ESPERA_ANTES_DA_FOTO);
            let mut desfecho = match monitor.foto(Path::new(qemu::TELA)) {
                Ok(()) if pedido.comparar => comparar(&pasta.join(qemu::TELA), &ambiente.referencia()),
                Ok(()) => Desfecho::novo(Resultado::Sucesso, None),
                Err(erro) => Desfecho::ambiente("foto-indisponivel", erro),
            };
            desfecho.boot_ms = Some(milissegundos(decorrido));
            return (desfecho, Some(monitor));
        }
        Fim::Marca(Decisao::Falha { motivo, detalhe }) => {
            // A marca sai pela serial antes de a mensagem de falha chegar à tela.
            sleep(ESPERA_ANTES_DA_FOTO);
            Desfecho { detalhe, boot_ms: Some(milissegundos(decorrido)), ..Desfecho::novo(Resultado::Falha, Some(&motivo)) }
        }
        Fim::Tempo => Desfecho::novo(Resultado::TempoEsgotado, None),
        Fim::Interrompido => Desfecho::interrompido(),
        Fim::Terminou(true) => {
            let detalhe = Some("o QEMU terminou sem marca no diário".to_string());
            return (Desfecho { detalhe, ..Desfecho::novo(Resultado::Falha, Some("maquina-desligou")) }, Some(monitor));
        }
        Fim::Terminou(false) => return (qemu_nao_subiu(pasta), Some(monitor)),
    };

    // Sem sucesso, a foto serve só de registro: não é comparada e a falta dela não muda o veredito.
    if let Err(erro) = monitor.foto(Path::new(qemu::TELA)) {
        desfecho.avisos.push(format!("a foto da tela não foi tirada ({erro})"));
    }
    (desfecho, Some(monitor))
}

/// Liga-se ao monitor assim que o QEMU o oferece.
fn conectar(pasta: &Path, soquete: &Path, maquina: &mut Qemu) -> Result<Qmp, Desfecho> {
    let limite = Instant::now() + PRAZO_DO_MONITOR;
    let mut ultimo_erro = "o soquete não apareceu".to_string();
    loop {
        if soquete.exists() {
            match Qmp::conectar(soquete) {
                Ok(monitor) => return Ok(monitor),
                Err(erro) => ultimo_erro = erro,
            }
        }
        if maquina.terminou().is_some() {
            return Err(qemu_nao_subiu(pasta));
        }
        if sinais::interrompido() {
            return Err(Desfecho::interrompido());
        }
        if Instant::now() >= limite {
            return Err(Desfecho::ambiente("monitor-indisponivel", ultimo_erro));
        }
        sleep(PASSO);
    }
}

/// O QEMU terminou com erro: o que ele escreveu acompanha o veredito.
fn qemu_nao_subiu(pasta: &Path) -> Desfecho {
    let saida = fs::read_to_string(pasta.join(qemu::SAIDA_DE_ERRO)).ok().filter(|texto| !texto.trim().is_empty());
    Desfecho { saida, ..Desfecho::novo(Resultado::ErroDeAmbiente, Some("qemu-nao-subiu")) }
}

/// Lê o diário até a primeira condição: marca, prazo, interrupção ou fim do QEMU.
fn aguardar(arquivo: &Path, maquina: &mut Qemu, lancamento: Instant) -> (Fim, Duration) {
    let mut leitor = Leitor::novo();
    let mut lidos = 0u64;
    let mut proximo_aviso = 0u64;
    loop {
        let decorrido = lancamento.elapsed();
        // O estado do processo é consultado antes da leitura: se ele já terminou, a leitura
        // a seguir pega tudo o que foi escrito.
        let terminou = maquina.terminou();
        if let Err(erro) = ler_novos(arquivo, &mut lidos, &mut leitor)
            && erro.kind() != io::ErrorKind::NotFound
        {
            eprintln!("aviso: leitura do diário falhou ({erro})");
        }
        if let Some(decisao) = leitor.decisao() {
            return (Fim::Marca(decisao.clone()), decorrido);
        }
        if sinais::interrompido() {
            return (Fim::Interrompido, decorrido);
        }
        if let Some(estado) = terminou {
            return (Fim::Terminou(estado.success()), decorrido);
        }
        if decorrido >= PRAZO_DO_BOOT {
            return (Fim::Tempo, decorrido);
        }
        if decorrido.as_secs() >= proximo_aviso {
            println!("aguardando diário ({proximo_aviso} s)");
            proximo_aviso += INTERVALO_DO_PROGRESSO;
        }
        sleep(PASSO);
    }
}

/// Entrega ao leitor os bytes que o diário ganhou desde a última leitura.
fn ler_novos(arquivo: &Path, lidos: &mut u64, leitor: &mut Leitor) -> io::Result<()> {
    let mut diario = File::open(arquivo)?;
    diario.seek(SeekFrom::Start(*lidos))?;
    let mut novos = Vec::new();
    diario.read_to_end(&mut novos)?;
    *lidos += novos.len() as u64;
    leitor.alimentar(&novos);
    Ok(())
}

/// Compara a foto com a imagem de referência, pixel a pixel.
fn comparar(foto: &Path, referencia: &Path) -> Desfecho {
    if !referencia.is_file() {
        let detalhe = format!("falta {}; grave-a com `cargo bancada referencia`", referencia.display());
        return Desfecho::ambiente("referencia-ausente", detalhe);
    }
    let (foto, referencia) = match (imagem::ler(foto), imagem::ler(referencia)) {
        (Ok(foto), Ok(referencia)) => (foto, referencia),
        (Err(erro), _) => return Desfecho::ambiente("foto-ilegivel", erro),
        (_, Err(erro)) => return Desfecho::ambiente("referencia-ilegivel", erro),
    };
    let detalhe = match imagem::comparar(&foto, &referencia) {
        Comparacao::Igual => return Desfecho::novo(Resultado::Sucesso, None),
        Comparacao::ResolucaoDiferente => {
            format!("foto {}x{}, referência {}x{}", foto.largura, foto.altura, referencia.largura, referencia.altura)
        }
        Comparacao::PixelsDiferentes { quantidade, primeiro: (x, y) } => {
            format!("{quantidade} pixel(s) diferente(s) da referência; o primeiro em ({x}, {y})")
        }
    };
    Desfecho { detalhe: Some(detalhe), ..Desfecho::novo(Resultado::Falha, Some("tela-diferente")) }
}

/// Imprime o relatório. A linha do veredito é a última.
fn relatar(veredito: &Veredito, saida: Option<&str>, avisos: &[String], registro: Option<&Path>) {
    for aviso in avisos {
        println!("aviso: {aviso}");
    }
    if let Some(saida) = saida {
        println!("{}", saida.trim_end());
    }
    if matches!(veredito.resultado, Resultado::Falha | Resultado::TempoEsgotado)
        && let Some(arquivo) = &veredito.diario
    {
        let texto = fs::read(arquivo).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default();
        println!("últimas linhas do diário:");
        for linha in diario::ultimas_linhas(&texto, LINHAS_DO_DIARIO) {
            println!("  {linha}");
        }
    }
    if let Some(detalhe) = &veredito.detalhe {
        println!("detalhe: {detalhe}");
    }
    for (nome, arquivo) in [("diário", veredito.diario.as_deref()), ("foto", veredito.tela.as_deref()), ("registro", registro)] {
        if let Some(arquivo) = arquivo {
            println!("{nome}: {}", arquivo.display());
        }
    }
    println!("{}", veredito.linha());
}

/// Cria a pasta única da execução: `<base>/<data e hora em UTC>-<pid>`.
fn criar_pasta(base: &Path, segundos: u64, pid: u32) -> Result<PathBuf, String> {
    fs::create_dir_all(base).map_err(|erro| format!("{}: {erro}", base.display()))?;
    let nome = format!("{}-{pid}", veredito::data_hora_utc(segundos));
    for tentativa in 1..=100 {
        let pasta = if tentativa == 1 { base.join(&nome) } else { base.join(format!("{nome}-{tentativa}")) };
        match fs::create_dir(&pasta) {
            Ok(()) => return Ok(pasta),
            Err(erro) if erro.kind() == io::ErrorKind::AlreadyExists => {}
            Err(erro) => return Err(format!("{}: {erro}", pasta.display())),
        }
    }
    Err(format!("{}: não há nome livre para a pasta {nome}", base.display()))
}

/// Faz `<base>/ultima` apontar para a pasta da execução, trocando o atalho de uma vez.
fn apontar_ultima(base: &Path, pasta: &Path) -> io::Result<()> {
    let nome = pasta.file_name().ok_or_else(|| io::Error::other("pasta sem nome"))?;
    let provisorio = base.join(format!(".{ULTIMA}-{}", std::process::id()));
    let _ = fs::remove_file(&provisorio);
    std::os::unix::fs::symlink(nome, &provisorio)?;
    fs::rename(&provisorio, base.join(ULTIMA)).inspect_err(|_| {
        let _ = fs::remove_file(&provisorio);
    })
}

fn agora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |tempo| tempo.as_secs())
}

fn milissegundos(tempo: Duration) -> u64 {
    u64::try_from(tempo.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta_de_teste(nome: &str) -> PathBuf {
        let pasta = std::env::temp_dir().join(format!("iagos-bancada-ciclo-{}-{nome}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    #[test]
    fn cada_execucao_tem_pasta_propria() {
        let base = pasta_de_teste("pastas").join("bancada");
        let primeira = criar_pasta(&base, 1_709_210_096, 42).unwrap();
        let segunda = criar_pasta(&base, 1_709_210_096, 42).unwrap();
        let terceira = criar_pasta(&base, 1_709_210_096, 42).unwrap();
        assert_eq!(primeira, base.join("2024-02-29T12-34-56Z-42"));
        assert_eq!(segunda, base.join("2024-02-29T12-34-56Z-42-2"));
        assert_eq!(terceira, base.join("2024-02-29T12-34-56Z-42-3"));
        assert!(primeira.is_dir() && segunda.is_dir() && terceira.is_dir());
        fs::remove_dir_all(base.parent().unwrap()).unwrap();
    }

    #[test]
    fn atalho_aponta_para_a_execucao_mais_recente() {
        let base = pasta_de_teste("atalho");
        let (antiga, nova) = (base.join("antiga"), base.join("nova"));
        fs::create_dir_all(&antiga).unwrap();
        fs::create_dir_all(&nova).unwrap();
        fs::write(nova.join("marca"), "nova").unwrap();
        apontar_ultima(&base, &antiga).unwrap();
        apontar_ultima(&base, &nova).unwrap();
        assert_eq!(fs::read_link(base.join(ULTIMA)).unwrap(), PathBuf::from("nova"));
        assert_eq!(fs::read_to_string(base.join(ULTIMA).join("marca")).unwrap(), "nova");
        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn leitura_do_diario_so_entrega_o_que_e_novo() {
        let pasta = pasta_de_teste("diario");
        let arquivo = pasta.join("diario.txt");
        let (mut lidos, mut leitor) = (0u64, Leitor::novo());
        assert_eq!(ler_novos(&arquivo, &mut lidos, &mut leitor).unwrap_err().kind(), io::ErrorKind::NotFound);

        fs::write(&arquivo, "IAGOS:NUCLEO:INICIO\nIAGOS:BOOT:").unwrap();
        ler_novos(&arquivo, &mut lidos, &mut leitor).unwrap();
        assert_eq!(lidos, 31);
        assert_eq!(leitor.decisao(), None);

        fs::write(&arquivo, "IAGOS:NUCLEO:INICIO\nIAGOS:BOOT:OK\n").unwrap();
        ler_novos(&arquivo, &mut lidos, &mut leitor).unwrap();
        assert_eq!(lidos, 34);
        assert_eq!(leitor.decisao(), Some(&Decisao::Sucesso));
        fs::remove_dir_all(&pasta).unwrap();
    }

    fn gravar_png(arquivo: &Path, largura: u32, altura: u32, cor: [u8; 3]) {
        imagem::gravar_rgb(arquivo, largura, altura, &cor.repeat((largura * altura) as usize));
    }

    #[test]
    fn comparacao_decide_o_veredito() {
        let pasta = pasta_de_teste("comparar");
        let (foto, igual, outra_cor, outro_tamanho) =
            (pasta.join("foto.png"), pasta.join("igual.png"), pasta.join("cor.png"), pasta.join("tamanho.png"));
        gravar_png(&foto, 4, 2, [0x10, 0x15, 0x21]);
        gravar_png(&igual, 4, 2, [0x10, 0x15, 0x21]);
        gravar_png(&outra_cor, 4, 2, [0x10, 0x15, 0x22]);
        gravar_png(&outro_tamanho, 2, 2, [0x10, 0x15, 0x21]);

        let certo = comparar(&foto, &igual);
        assert_eq!((certo.resultado, certo.motivo), (Resultado::Sucesso, None));

        let cor = comparar(&foto, &outra_cor);
        assert_eq!((cor.resultado, cor.motivo.as_deref()), (Resultado::Falha, Some("tela-diferente")));
        assert!(cor.detalhe.unwrap().starts_with("8 pixel(s)"));

        let tamanho = comparar(&foto, &outro_tamanho);
        assert_eq!((tamanho.resultado, tamanho.motivo.as_deref()), (Resultado::Falha, Some("tela-diferente")));
        assert_eq!(tamanho.detalhe.as_deref(), Some("foto 4x2, referência 2x2"));

        let ausente = comparar(&foto, &pasta.join("ausente.png"));
        assert_eq!((ausente.resultado, ausente.motivo.as_deref()), (Resultado::ErroDeAmbiente, Some("referencia-ausente")));
        fs::remove_dir_all(&pasta).unwrap();
    }
}
