//! A bancada do iagOS: compila, liga na máquina virtual, observa e dá o veredito.
//!
//! Uso: `cargo bancada <subcomando>`. A última linha impressa é sempre a do veredito.

mod ambiente;
mod ciclo;
mod compilacao;
mod diario;
mod esp;
mod falhas;
mod imagem;
mod json;
mod qemu;
mod qmp;
mod referencia;
mod sha256;
mod sinais;
mod sistema;
mod vaio;
mod veredito;

use ciclo::Pedido;
use compilacao::Quebra;

const AJUDA: &str = "\
bancada do iagOS: liga o sistema na máquina virtual e diz se ele ligou

uso: cargo bancada <subcomando>
     cargo bancada vaio <investigar|instalar|remover> [--ensaio <pasta>] [--arquivo-da-senha <arquivo>]

subcomandos:
  ligar          compila, liga, lê o diário, fotografa a tela e compara com a referência
  testar-falhas  liga três vezes com o sistema quebrado de propósito (panico, trava,
                 sem-nucleo) e confere se a bancada percebe cada quebra
  referencia     liga, fotografa e, com a confirmação digitada, grava a imagem de referência
  vaio investigar  só lê a partição EFI interna, a NVRAM e o firmware e grava o relatório
  vaio instalar    liga na máquina virtual e, com a palavra INSTALAR, copia o carregador e o
                   núcleo para EFI/iagOS, fotografando a partição e a NVRAM antes e depois
  vaio remover     com a palavra REMOVER, apaga só EFI/iagOS, com as mesmas fotografias
    --ensaio <pasta>             a pasta (dentro de target/ ou da pasta temporária) faz o
                                 papel da partição EFI; nada pede poder de administrador
    --arquivo-da-senha <arquivo> o arquivo vai como entrada padrão do sudo, sem ser lido
  ajuda          mostra este texto

códigos de saída:
  0  sucesso
  1  falha
  2  tempo esgotado
  3  compilação, ambiente ou interrupção

arquivos de cada execução: target/bancada/<data-hora>/ (diario.txt, tela.png, veredito.json);
target/bancada/ultima aponta para a mais recente; vaio: target/bancada/vaio/ e, no ensaio,
target/bancada/vaio-ensaio/ (investigacao.txt, antes.txt, depois.txt, roteiro.txt)
";

fn main() {
    std::process::exit(principal());
}

fn principal() -> i32 {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    if argumentos.first().is_some_and(|primeiro| primeiro == "vaio") {
        return match vaio::ler_argumentos(&argumentos[1..]) {
            Ok(opcoes) => vaio::rodar(opcoes),
            Err(erro) => {
                eprintln!("{erro}\n");
                eprint!("{AJUDA}");
                3
            }
        };
    }
    let subcomando = match argumentos.as_slice() {
        [unico] => unico.as_str(),
        [] => {
            eprint!("{AJUDA}");
            return 3;
        }
        [_, sobra, ..] => {
            eprintln!("argumento a mais: {sobra}\n");
            eprint!("{AJUDA}");
            return 3;
        }
    };
    match subcomando {
        "--help" | "-h" | "ajuda" => {
            print!("{AJUDA}");
            0
        }
        "ligar" | "testar-falhas" | "referencia" => rodar(subcomando),
        outro => {
            eprintln!("subcomando desconhecido: {outro}\n");
            eprint!("{AJUDA}");
            3
        }
    }
}

fn rodar(subcomando: &str) -> i32 {
    if let Err(erro) = sinais::instalar() {
        eprintln!("aviso: {erro}");
    }
    let ambiente = match ambiente::conferir() {
        Ok(ambiente) => ambiente,
        Err(faltas) => {
            println!("o ambiente não está pronto para ligar o iagOS:");
            for falta in faltas {
                println!("  {falta}");
            }
            println!("VEREDITO: erro-de-ambiente ambiente-incompleto");
            return 3;
        }
    };
    match subcomando {
        "testar-falhas" => falhas::rodar(&ambiente),
        "referencia" => referencia::rodar(&ambiente),
        _ => match ciclo::executar(&ambiente, Pedido { quebra: Quebra::Nenhuma, comparar: true }) {
            Ok(execucao) => execucao.veredito.codigo(),
            Err(erro) => {
                eprintln!("erro: {erro}");
                3
            }
        },
    }
}
