//! Leitor do arquivo ELF do núcleo: só o que o carregador precisa para pôr o núcleo na
//! memória. Não aplica relocações nem lê seções.

/// Tamanho de uma página de memória.
pub const PAGINA: u64 = 4096;

const TAMANHO_DO_CABECALHO: usize = 64;
const TAMANHO_DO_SEGMENTO: usize = 56;
const CLASSE_64_BITS: u8 = 2;
const ORDEM_LITTLE_ENDIAN: u8 = 1;
const TIPO_EXECUTAVEL: u16 = 2;
const MAQUINA_X86_64: u16 = 62;
const PT_LOAD: u32 = 1;

/// Por que um arquivo não serve como núcleo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroDeElf {
    /// O arquivo acaba antes do que o cabeçalho promete.
    Truncado,
    /// Não começa com a assinatura do formato ELF.
    Assinatura,
    /// Não é de 64 bits.
    Classe,
    /// Não é little-endian.
    Ordem,
    /// Não é um executável de endereço fixo.
    Tipo,
    /// Não é para x86_64.
    Maquina,
    /// A tabela de segmentos tem formato inesperado.
    Tabela,
    /// Não há nada a carregar.
    SemSegmentos,
    /// Um segmento tem tamanhos ou endereços incoerentes.
    Segmento,
    /// O ponto de entrada fica fora dos segmentos carregados.
    Entrada,
}

impl ErroDeElf {
    /// Nome curto, para o diário.
    pub const fn nome(self) -> &'static str {
        match self {
            Self::Truncado => "truncado",
            Self::Assinatura => "assinatura",
            Self::Classe => "classe",
            Self::Ordem => "ordem-dos-bytes",
            Self::Tipo => "tipo",
            Self::Maquina => "maquina",
            Self::Tabela => "tabela-de-segmentos",
            Self::SemSegmentos => "sem-segmentos",
            Self::Segmento => "segmento",
            Self::Entrada => "entrada",
        }
    }
}

/// Um pedaço do arquivo que vai para a memória.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segmento {
    /// Onde o conteúdo começa dentro do arquivo.
    pub deslocamento: u64,
    /// Endereço físico pedido.
    pub endereco: u64,
    /// Bytes que vêm do arquivo.
    pub no_arquivo: u64,
    /// Bytes que o segmento ocupa na memória. O excedente é zerado.
    pub na_memoria: u64,
}

/// Um núcleo já conferido.
#[derive(Debug)]
pub struct Elf<'a> {
    dados: &'a [u8],
    entrada: u64,
    tabela: usize,
    tamanho_da_entrada: usize,
    quantidade: usize,
    inicio: u64,
    fim: u64,
}

fn u16_em(dados: &[u8], posicao: usize) -> u16 {
    u16::from_le_bytes([dados[posicao], dados[posicao + 1]])
}

fn u32_em(dados: &[u8], posicao: usize) -> u32 {
    let mut bytes = [0; 4];
    bytes.copy_from_slice(&dados[posicao..posicao + 4]);
    u32::from_le_bytes(bytes)
}

fn u64_em(dados: &[u8], posicao: usize) -> u64 {
    let mut bytes = [0; 8];
    bytes.copy_from_slice(&dados[posicao..posicao + 8]);
    u64::from_le_bytes(bytes)
}

impl<'a> Elf<'a> {
    /// Confere o arquivo inteiro. Depois disso, as outras funções não falham.
    pub fn ler(dados: &'a [u8]) -> Result<Self, ErroDeElf> {
        if dados.len() < 4 {
            return Err(ErroDeElf::Truncado);
        }
        if dados[..4] != *b"\x7FELF" {
            return Err(ErroDeElf::Assinatura);
        }
        if dados.len() < TAMANHO_DO_CABECALHO {
            return Err(ErroDeElf::Truncado);
        }
        if dados[4] != CLASSE_64_BITS {
            return Err(ErroDeElf::Classe);
        }
        if dados[5] != ORDEM_LITTLE_ENDIAN {
            return Err(ErroDeElf::Ordem);
        }
        if u16_em(dados, 16) != TIPO_EXECUTAVEL {
            return Err(ErroDeElf::Tipo);
        }
        if u16_em(dados, 18) != MAQUINA_X86_64 {
            return Err(ErroDeElf::Maquina);
        }

        let entrada = u64_em(dados, 24);
        let tabela = usize::try_from(u64_em(dados, 32)).map_err(|_| ErroDeElf::Truncado)?;
        let tamanho_da_entrada = usize::from(u16_em(dados, 54));
        let quantidade = usize::from(u16_em(dados, 56));
        if tamanho_da_entrada < TAMANHO_DO_SEGMENTO {
            return Err(ErroDeElf::Tabela);
        }
        let fim_da_tabela = tamanho_da_entrada
            .checked_mul(quantidade)
            .and_then(|tamanho| tabela.checked_add(tamanho))
            .ok_or(ErroDeElf::Truncado)?;
        if fim_da_tabela > dados.len() {
            return Err(ErroDeElf::Truncado);
        }

        let mut elf = Self { dados, entrada, tabela, tamanho_da_entrada, quantidade, inicio: u64::MAX, fim: 0 };
        let mut entrada_carregada = false;
        for indice in 0..quantidade {
            let Some(segmento) = elf.segmento(indice) else { continue };
            let fim_no_arquivo =
                segmento.deslocamento.checked_add(segmento.no_arquivo).ok_or(ErroDeElf::Segmento)?;
            if fim_no_arquivo > dados.len() as u64 {
                return Err(ErroDeElf::Truncado);
            }
            let fim = segmento.endereco.checked_add(segmento.na_memoria).ok_or(ErroDeElf::Segmento)?;
            if segmento.no_arquivo > segmento.na_memoria || fim > u64::MAX - PAGINA {
                return Err(ErroDeElf::Segmento);
            }
            // O núcleo roda com endereço virtual igual ao físico.
            if u64_em(dados, elf.posicao(indice) + 16) != segmento.endereco {
                return Err(ErroDeElf::Segmento);
            }
            elf.inicio = elf.inicio.min(segmento.endereco);
            elf.fim = elf.fim.max(fim);
            entrada_carregada |= entrada >= segmento.endereco && entrada < fim;
        }
        if elf.fim == 0 {
            return Err(ErroDeElf::SemSegmentos);
        }
        if !entrada_carregada {
            return Err(ErroDeElf::Entrada);
        }
        elf.inicio -= elf.inicio % PAGINA;
        elf.fim = elf.fim.div_ceil(PAGINA) * PAGINA;
        Ok(elf)
    }

    fn posicao(&self, indice: usize) -> usize {
        self.tabela + indice * self.tamanho_da_entrada
    }

    /// O segmento de número `indice`, se for de carga e ocupar memória.
    fn segmento(&self, indice: usize) -> Option<Segmento> {
        let posicao = self.posicao(indice);
        let segmento = Segmento {
            deslocamento: u64_em(self.dados, posicao + 8),
            endereco: u64_em(self.dados, posicao + 24),
            no_arquivo: u64_em(self.dados, posicao + 32),
            na_memoria: u64_em(self.dados, posicao + 40),
        };
        (u32_em(self.dados, posicao) == PT_LOAD && segmento.na_memoria > 0).then_some(segmento)
    }

    /// Endereço para onde o carregador salta.
    pub const fn entrada(&self) -> u64 {
        self.entrada
    }

    /// Os segmentos de carga, na ordem do arquivo.
    pub fn segmentos(&self) -> impl Iterator<Item = Segmento> + '_ {
        (0..self.quantidade).filter_map(|indice| self.segmento(indice))
    }

    /// Faixa de memória `[início, fim)` que o núcleo ocupa, em páginas inteiras.
    pub const fn faixa(&self) -> (u64, u64) {
        (self.inicio, self.fim)
    }

    /// Quantidade de páginas da faixa.
    pub const fn paginas(&self) -> u64 {
        (self.fim - self.inicio) / PAGINA
    }

    /// Põe o núcleo em `destino`, que representa a memória a partir do início da faixa:
    /// zera tudo e copia o conteúdo de cada segmento. O que o arquivo não traz fica zerado.
    ///
    /// # Panics
    ///
    /// Se `destino` for menor que a faixa.
    pub fn copiar(&self, destino: &mut [u8]) {
        assert!(destino.len() as u64 >= self.fim - self.inicio, "destino menor que o nucleo");
        destino.fill(0);
        for segmento in self.segmentos() {
            let origem = segmento.deslocamento as usize;
            let alvo = (segmento.endereco - self.inicio) as usize;
            let tamanho = segmento.no_arquivo as usize;
            destino[alvo..alvo + tamanho].copy_from_slice(&self.dados[origem..origem + tamanho]);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::vec;
    use std::vec::Vec;

    /// Monta um ELF mínimo com os segmentos dados: (tipo, deslocamento, endereço, bytes no
    /// arquivo, bytes na memória). O conteúdo de cada segmento é o seu número, repetido.
    fn elf(entrada: u64, segmentos: &[(u32, u64, u64, u64, u64)]) -> Vec<u8> {
        let fim = segmentos.iter().map(|s| s.1 + s.3).max().unwrap_or(0).max(0x200) as usize;
        let mut dados = vec![0u8; fim];
        dados[..4].copy_from_slice(b"\x7FELF");
        dados[4] = CLASSE_64_BITS;
        dados[5] = ORDEM_LITTLE_ENDIAN;
        dados[6] = 1;
        dados[16..18].copy_from_slice(&TIPO_EXECUTAVEL.to_le_bytes());
        dados[18..20].copy_from_slice(&MAQUINA_X86_64.to_le_bytes());
        dados[24..32].copy_from_slice(&entrada.to_le_bytes());
        dados[32..40].copy_from_slice(&64u64.to_le_bytes());
        dados[54..56].copy_from_slice(&56u16.to_le_bytes());
        dados[56..58].copy_from_slice(&(segmentos.len() as u16).to_le_bytes());
        for (indice, &(tipo, deslocamento, endereco, no_arquivo, na_memoria)) in segmentos.iter().enumerate() {
            let posicao = 64 + indice * 56;
            dados[posicao..posicao + 4].copy_from_slice(&tipo.to_le_bytes());
            dados[posicao + 8..posicao + 16].copy_from_slice(&deslocamento.to_le_bytes());
            dados[posicao + 16..posicao + 24].copy_from_slice(&endereco.to_le_bytes());
            dados[posicao + 24..posicao + 32].copy_from_slice(&endereco.to_le_bytes());
            dados[posicao + 32..posicao + 40].copy_from_slice(&no_arquivo.to_le_bytes());
            dados[posicao + 40..posicao + 48].copy_from_slice(&na_memoria.to_le_bytes());
            let conteudo = deslocamento as usize..(deslocamento + no_arquivo) as usize;
            dados[conteudo].fill(indice as u8 + 1);
        }
        dados
    }

    fn nucleo_de_exemplo() -> Vec<u8> {
        elf(
            0x20_0010,
            &[
                (PT_LOAD, 0x1000, 0x20_0000, 0x180, 0x180),
                (PT_LOAD, 0x2000, 0x20_2000, 0x40, 0x40),
                (PT_LOAD, 0x3000, 0x20_3000, 0x20, 0x1020),
            ],
        )
    }

    fn erro(dados: &[u8]) -> ErroDeElf {
        Elf::ler(dados).unwrap_err()
    }

    #[test]
    fn nucleo_valido_informa_entrada_e_faixa() {
        let dados = nucleo_de_exemplo();
        let elf = Elf::ler(&dados).unwrap();
        assert_eq!(elf.entrada(), 0x20_0010);
        assert_eq!(elf.faixa(), (0x20_0000, 0x20_5000));
        assert_eq!(elf.paginas(), 5);
        assert_eq!(elf.segmentos().count(), 3);
    }

    #[test]
    fn copia_poe_cada_segmento_no_lugar_e_zera_o_resto() {
        let dados = nucleo_de_exemplo();
        let elf = Elf::ler(&dados).unwrap();
        let mut memoria = vec![0xAAu8; 0x5000];
        elf.copiar(&mut memoria);
        assert!(memoria[..0x180].iter().all(|&byte| byte == 1));
        assert!(memoria[0x180..0x2000].iter().all(|&byte| byte == 0));
        assert!(memoria[0x2000..0x2040].iter().all(|&byte| byte == 2));
        assert!(memoria[0x2040..0x3000].iter().all(|&byte| byte == 0));
        assert!(memoria[0x3000..0x3020].iter().all(|&byte| byte == 3));
        // A parte do segmento que o arquivo não traz (as variáveis zeradas).
        assert!(memoria[0x3020..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn faixa_e_alinhada_a_paginas() {
        let dados = elf(0x20_0800, &[(PT_LOAD, 0x800, 0x20_0800, 0x100, 0x900)]);
        let elf = Elf::ler(&dados).unwrap();
        assert_eq!(elf.faixa(), (0x20_0000, 0x20_2000));
        let mut memoria = vec![0xAAu8; 0x2000];
        elf.copiar(&mut memoria);
        assert!(memoria[..0x800].iter().all(|&byte| byte == 0));
        assert!(memoria[0x800..0x900].iter().all(|&byte| byte == 1));
    }

    #[test]
    fn segmentos_que_nao_sao_de_carga_ou_estao_vazios_sao_ignorados() {
        let dados = elf(
            0x20_0000,
            &[(4, 0x1000, 0x90_0000, 0x10, 0x10), (PT_LOAD, 0x1000, 0x20_0000, 0x10, 0x10), (PT_LOAD, 0, 0x70_0000, 0, 0)],
        );
        let elf = Elf::ler(&dados).unwrap();
        assert_eq!(elf.faixa(), (0x20_0000, 0x20_1000));
        assert_eq!(elf.segmentos().count(), 1);
    }

    #[test]
    fn arquivo_que_nao_e_elf() {
        assert_eq!(erro(b""), ErroDeElf::Truncado);
        assert_eq!(erro(b"MZ\x90\x00 isto e um PE"), ErroDeElf::Assinatura);
        assert_eq!(erro(b"\x7FELF\x02\x01"), ErroDeElf::Truncado);
    }

    #[test]
    fn elf_de_32_bits() {
        let mut dados = nucleo_de_exemplo();
        dados[4] = 1;
        assert_eq!(erro(&dados), ErroDeElf::Classe);
    }

    #[test]
    fn elf_big_endian() {
        let mut dados = nucleo_de_exemplo();
        dados[5] = 2;
        assert_eq!(erro(&dados), ErroDeElf::Ordem);
    }

    #[test]
    fn elf_de_outra_arquitetura() {
        let mut dados = nucleo_de_exemplo();
        dados[18..20].copy_from_slice(&183u16.to_le_bytes());
        assert_eq!(erro(&dados), ErroDeElf::Maquina);
    }

    #[test]
    fn elf_que_nao_e_executavel_de_endereco_fixo() {
        let mut dados = nucleo_de_exemplo();
        dados[16..18].copy_from_slice(&3u16.to_le_bytes());
        assert_eq!(erro(&dados), ErroDeElf::Tipo);
    }

    #[test]
    fn elf_truncado_em_qualquer_ponto() {
        let dados = nucleo_de_exemplo();
        for tamanho in [10, 63, 64, 100, 64 + 3 * 56 - 1, 0x1000, 0x1100, 0x2010, 0x3010] {
            assert_eq!(erro(&dados[..tamanho]), ErroDeElf::Truncado, "com {tamanho} bytes");
        }
    }

    #[test]
    fn tabela_de_segmentos_com_entradas_curtas() {
        let mut dados = nucleo_de_exemplo();
        dados[54..56].copy_from_slice(&32u16.to_le_bytes());
        assert_eq!(erro(&dados), ErroDeElf::Tabela);
    }

    #[test]
    fn elf_sem_segmento_de_carga() {
        assert_eq!(erro(&elf(0x20_0000, &[])), ErroDeElf::SemSegmentos);
        assert_eq!(erro(&elf(0x20_0000, &[(4, 0x1000, 0x20_0000, 0x10, 0x10)])), ErroDeElf::SemSegmentos);
    }

    #[test]
    fn segmento_com_mais_arquivo_que_memoria() {
        assert_eq!(erro(&elf(0x20_0000, &[(PT_LOAD, 0x1000, 0x20_0000, 0x20, 0x10)])), ErroDeElf::Segmento);
    }

    #[test]
    fn segmento_que_da_a_volta_no_endereco() {
        let dados = elf(0x20_0000, &[(PT_LOAD, 0x1000, u64::MAX - 0x10, 0x10, 0x100)]);
        assert_eq!(erro(&dados), ErroDeElf::Segmento);
    }

    #[test]
    fn segmento_com_endereco_virtual_diferente_do_fisico() {
        let mut dados = nucleo_de_exemplo();
        dados[64 + 16..64 + 24].copy_from_slice(&0xFFFF_8000_0020_0000u64.to_le_bytes());
        assert_eq!(erro(&dados), ErroDeElf::Segmento);
    }

    #[test]
    fn entrada_fora_dos_segmentos() {
        assert_eq!(erro(&elf(0x30_0000, &[(PT_LOAD, 0x1000, 0x20_0000, 0x10, 0x10)])), ErroDeElf::Entrada);
        assert_eq!(erro(&elf(0x20_0010, &[(PT_LOAD, 0x1000, 0x20_0000, 0x10, 0x10)])), ErroDeElf::Entrada);
    }
}
