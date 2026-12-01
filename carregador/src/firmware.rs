//! Fronteira com o firmware UEFI. Este é o único arquivo do iagOS que usa a biblioteca
//! `uefi` (decisão 0009): o resto do carregador só conhece as funções e os tipos daqui.

use core::ptr::NonNull;
use core::slice;
use core::time::Duration;

use uefi::boot::{self, AllocateType, MemoryType, OpenProtocolAttributes, OpenProtocolParams};
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::device_path::DevicePathNodeEnum;
use uefi::proto::loaded_image::LoadedImage;
use uefi::proto::media::file::{File, FileAttribute, FileMode, RegularFile};
use uefi::{CStr16, Status, entry};

use carregador::caminho;
use carregador::elf::PAGINA;
use carregador::video::{FormatoDoFirmware, VideoDoFirmware};

/// Maior caminho de arquivo que o carregador monta, em unidades de 16 bits.
const CAMINHO_MAXIMO: usize = 260;

/// Quantas vezes o carregador tenta sair dos serviços de boot.
pub const TENTATIVAS_DE_SAIDA: u32 = 3;

/// Ponto de entrada que o firmware chama. Só volta ao firmware se o carregador falhar.
#[entry]
fn entrada() -> Status {
    crate::principal();
    Status::LOAD_ERROR
}

fn despejar(bloco: &mut [u16], usado: usize) {
    bloco[usado] = 0;
    let console_existe = uefi::table::system_table_raw()
        .is_some_and(|tabela| unsafe { !(*tabela.as_ptr()).boot_services.is_null() && !(*tabela.as_ptr()).stdout.is_null() });
    if !console_existe {
        return;
    }
    if let Ok(texto) = CStr16::from_u16_with_nul(&bloco[..=usado]) {
        uefi::system::with_stdout(|saida| {
            let _ = saida.output_string(texto);
        });
    }
}

/// Escreve um texto pela saída de texto do firmware. Só vale antes de [`sair`].
pub fn escrever(texto: &str) {
    let mut bloco = [0u16; 128];
    let mut usado = 0;
    for caractere in texto.chars() {
        if usado + 3 > bloco.len() {
            despejar(&mut bloco, usado);
            usado = 0;
        }
        if caractere == '\n' {
            bloco[usado] = u16::from(b'\r');
            usado += 1;
        }
        let codigo = caractere as u32;
        let fora_do_ucs2 = codigo == 0 || codigo > 0xFFFF || (0xD800..0xE000).contains(&codigo);
        bloco[usado] = if fora_do_ucs2 { u16::from(b'?') } else { codigo as u16 };
        usado += 1;
    }
    if usado > 0 {
        despejar(&mut bloco, usado);
    }
}

/// Espera o tempo dado, sem fazer mais nada.
pub fn esperar_segundos(segundos: u64) {
    boot::stall(Duration::from_secs(segundos));
}

/// Por que o arquivo do núcleo não foi lido.
#[derive(Clone, Copy, Debug)]
pub enum ErroDeLeitura {
    /// O arquivo não está na pasta do carregador.
    Ausente,
    /// O firmware recusou a leitura, com este código.
    Falhou(u64),
}

fn falha<D: core::fmt::Debug>(erro: uefi::Error<D>) -> ErroDeLeitura {
    codigo(erro.status())
}

fn codigo(status: Status) -> ErroDeLeitura {
    ErroDeLeitura::Falhou(status.0 as u64)
}

/// Monta o caminho do núcleo: o do próprio carregador, com o nome do arquivo trocado.
fn caminho_do_nucleo(saida: &mut [u16; CAMINHO_MAXIMO]) -> Result<usize, ErroDeLeitura> {
    let imagem = boot::open_protocol_exclusive::<LoadedImage>(boot::image_handle()).map_err(falha)?;
    let mut do_carregador = [0u16; CAMINHO_MAXIMO];
    let mut usado = 0;
    if let Some(caminho_de_dispositivo) = imagem.file_path() {
        for no in caminho_de_dispositivo.node_iter() {
            if let Ok(DevicePathNodeEnum::MediaFilePath(arquivo)) = no.as_enum() {
                usado = caminho::juntar(&mut do_carregador, usado, arquivo.path_name())
                    .ok_or(codigo(Status::BUFFER_TOO_SMALL))?;
            }
        }
    }
    caminho::caminho_do_nucleo(&do_carregador[..usado], saida).ok_or(codigo(Status::BUFFER_TOO_SMALL))
}

/// Lê o arquivo do núcleo inteiro para a memória, da mesma pasta de onde o carregador foi
/// lançado. A memória fica reservada como dados do carregador.
pub fn ler_nucleo() -> Result<&'static [u8], ErroDeLeitura> {
    let mut caminho = [0u16; CAMINHO_MAXIMO];
    let tamanho_do_caminho = caminho_do_nucleo(&mut caminho)?;
    let nome = CStr16::from_u16_with_nul(&caminho[..tamanho_do_caminho])
        .map_err(|_| codigo(Status::INVALID_PARAMETER))?;

    let mut sistema_de_arquivos = boot::get_image_file_system(boot::image_handle()).map_err(falha)?;
    let mut raiz = sistema_de_arquivos.open_volume().map_err(falha)?;
    let arquivo = raiz.open(nome, FileMode::Read, FileAttribute::empty()).map_err(|erro| {
        if erro.status() == Status::NOT_FOUND { ErroDeLeitura::Ausente } else { falha(erro) }
    })?;
    let mut arquivo = arquivo.into_regular_file().ok_or(codigo(Status::UNSUPPORTED))?;

    arquivo.set_position(RegularFile::END_OF_FILE).map_err(falha)?;
    let tamanho = arquivo.get_position().map_err(falha)? as usize;
    arquivo.set_position(0).map_err(falha)?;

    let paginas = tamanho.div_ceil(PAGINA as usize).max(1);
    let memoria = reservar(paginas).ok_or(codigo(Status::OUT_OF_RESOURCES))?;
    let dados = unsafe { slice::from_raw_parts_mut(memoria.as_ptr(), tamanho) };
    let mut lido = 0;
    while lido < tamanho {
        let agora = arquivo.read(&mut dados[lido..]).map_err(falha)?;
        if agora == 0 {
            return Err(codigo(Status::END_OF_FILE));
        }
        lido += agora;
    }
    Ok(dados)
}

/// Reserva páginas num endereço físico exato. Devolve `false` se o firmware não puder
/// entregar exatamente aquela faixa.
pub fn reservar_em(endereco: u64, paginas: usize) -> bool {
    boot::allocate_pages(AllocateType::Address(endereco), MemoryType::LOADER_DATA, paginas).is_ok()
}

/// Reserva páginas em qualquer endereço.
pub fn reservar(paginas: usize) -> Option<NonNull<u8>> {
    boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, paginas).ok()
}

/// Descreve a tela no modo em que o firmware a entregou, sem trocar de modo. Devolve
/// `None` se o firmware não tiver saída gráfica.
pub fn video() -> Option<VideoDoFirmware> {
    let tela = boot::get_handle_for_protocol::<GraphicsOutput>().ok()?;
    let parametros = OpenProtocolParams { handle: tela, agent: boot::image_handle(), controller: None };
    // Abertura sem exclusividade: a exclusiva desligaria o console de texto do firmware,
    // que divide a mesma tela.
    let mut saida_grafica =
        unsafe { boot::open_protocol::<GraphicsOutput>(parametros, OpenProtocolAttributes::GetProtocol) }.ok()?;
    let modo = saida_grafica.current_mode_info();
    let (largura, altura) = modo.resolution();
    let formato = match modo.pixel_format() {
        PixelFormat::Rgb => FormatoDoFirmware::Rgb,
        PixelFormat::Bgr => FormatoDoFirmware::Bgr,
        PixelFormat::Bitmask | PixelFormat::BltOnly => FormatoDoFirmware::Outro,
    };
    let endereco = match formato {
        FormatoDoFirmware::Outro => 0,
        _ => saida_grafica.frame_buffer().as_mut_ptr() as u64,
    };
    Some(VideoDoFirmware {
        endereco,
        largura: largura as u32,
        altura: altura as u32,
        passo: modo.stride() as u32,
        formato,
    })
}

/// Tamanho do mapa de memória do firmware neste instante.
#[derive(Clone, Copy, Debug)]
pub struct TamanhoDoMapa {
    /// Bytes que o mapa inteiro ocupa.
    pub bytes: usize,
    /// Bytes de cada descritor.
    pub descritor: usize,
}

/// Pergunta ao firmware quanto espaço o mapa de memória pede.
pub fn tamanho_do_mapa() -> Option<TamanhoDoMapa> {
    let tabela = uefi::table::system_table_raw()?;
    let servicos = unsafe { (*tabela.as_ptr()).boot_services };
    if servicos.is_null() {
        return None;
    }
    let (mut bytes, mut chave, mut descritor, mut versao) = (0usize, 0usize, 0usize, 0u32);
    let status = unsafe {
        ((*servicos).get_memory_map)(&mut bytes, core::ptr::null_mut(), &mut chave, &mut descritor, &mut versao)
    };
    (status == Status::BUFFER_TOO_SMALL && descritor > 0).then_some(TamanhoDoMapa { bytes, descritor })
}

/// O mapa de memória final, gravado pelo firmware na saída dos serviços de boot.
#[derive(Clone, Copy, Debug)]
pub struct MapaDeSaida {
    /// Bytes que o mapa ocupa.
    pub bytes: usize,
    /// Bytes de cada descritor.
    pub descritor: usize,
    /// Em qual tentativa a saída deu certo.
    pub tentativas: u32,
}

/// Sai dos serviços de boot, gravando o mapa de memória final em `mapa`. Tenta até
/// [`TENTATIVAS_DE_SAIDA`] vezes, relendo o mapa a cada uma. Devolve `None` se nenhuma
/// der certo.
///
/// A biblioteca `uefi` tem uma função pronta para isto, mas ela tenta só duas vezes e
/// depois reinicia a máquina; por isso a chamada vai direto à tabela do firmware.
///
/// # Safety
///
/// `mapa` precisa apontar para `capacidade` bytes graváveis, alinhados a 8. Depois desta
/// chamada, com qualquer resultado, nenhuma outra função deste módulo pode ser usada.
pub unsafe fn sair(mapa: *mut u8, capacidade: usize) -> Option<MapaDeSaida> {
    let tabela = uefi::table::system_table_raw()?;
    let servicos = unsafe { (*tabela.as_ptr()).boot_services };
    if servicos.is_null() {
        return None;
    }
    let imagem = boot::image_handle().as_ptr();
    for tentativas in 1..=TENTATIVAS_DE_SAIDA {
        let (mut bytes, mut chave, mut descritor, mut versao) = (capacidade, 0usize, 0usize, 0u32);
        let status =
            unsafe { ((*servicos).get_memory_map)(&mut bytes, mapa.cast(), &mut chave, &mut descritor, &mut versao) };
        if status != Status::SUCCESS {
            continue;
        }
        if unsafe { ((*servicos).exit_boot_services)(imagem, chave) } == Status::SUCCESS {
            return Some(MapaDeSaida { bytes, descritor, tentativas });
        }
    }
    None
}
