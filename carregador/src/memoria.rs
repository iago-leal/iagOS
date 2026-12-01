//! Do mapa de memória do firmware para o mapa da passagem de boot.

use passagem::{RegiaoDeMemoria, TipoDeRegiao};

/// Traduz um tipo de memória do UEFI para o tipo do iagOS. Esta é a única tabela de
/// tradução do sistema.
///
/// A memória dos serviços de boot (tipos 3 e 4) não vira `Livre`: é nela que ficam as
/// tabelas de páginas e as tabelas de segmentos do firmware, que o núcleo continua usando
/// depois do salto. Tipo que esta tabela não conhece vira `Reservada`.
pub const fn traduzir(tipo_uefi: u32) -> TipoDeRegiao {
    match tipo_uefi {
        // EfiReservedMemoryType
        0 => TipoDeRegiao::Reservada,
        // EfiLoaderCode, EfiLoaderData
        1 | 2 => TipoDeRegiao::Carregador,
        // EfiBootServicesCode, EfiBootServicesData
        3 | 4 => TipoDeRegiao::Carregador,
        // EfiRuntimeServicesCode, EfiRuntimeServicesData
        5 | 6 => TipoDeRegiao::Firmware,
        // EfiConventionalMemory
        7 => TipoDeRegiao::Livre,
        // EfiUnusableMemory
        8 => TipoDeRegiao::Defeituosa,
        // EfiACPIReclaimMemory, EfiACPIMemoryNVS
        9 | 10 => TipoDeRegiao::Acpi,
        // EfiMemoryMappedIO, EfiMemoryMappedIOPortSpace, EfiPalCode
        11..=13 => TipoDeRegiao::Reservada,
        // EfiPersistentMemory: o marco 1 não a usa.
        14 => TipoDeRegiao::Reservada,
        // EfiUnacceptedMemoryType: só pode ser usada depois de aceita.
        15 => TipoDeRegiao::Reservada,
        _ => TipoDeRegiao::Reservada,
    }
}

/// O mapa não tem espaço para mais uma região.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapaCheio;

/// Tamanho de uma página do firmware, em bytes.
const PAGINA: u64 = 4096;

/// Menor descritor que o firmware pode entregar. Ele pode vir maior: por isso o mapa é
/// percorrido com o tamanho que o próprio firmware informa.
pub const TAMANHO_MINIMO_DO_DESCRITOR: usize = 40;

/// Um descritor do mapa de memória do firmware, só com os campos que o carregador usa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descritor {
    /// Tipo de memória, na numeração do UEFI.
    pub tipo: u32,
    /// Endereço físico do primeiro byte.
    pub inicio: u64,
    /// Tamanho, em páginas de 4096 bytes.
    pub paginas: u64,
}

/// Percorre o mapa de memória cru, como o firmware o gravou. `passo` é o tamanho de cada
/// descritor, informado pelo firmware. Com um passo menor que o mínimo, não devolve nada.
pub fn descritores(mapa: &[u8], passo: usize) -> impl Iterator<Item = Descritor> + '_ {
    let mapa = if passo < TAMANHO_MINIMO_DO_DESCRITOR { &[] } else { mapa };
    mapa.chunks_exact(passo.max(TAMANHO_MINIMO_DO_DESCRITOR)).map(|bytes| {
        let u64_em = |posicao: usize| {
            let mut valor = [0; 8];
            valor.copy_from_slice(&bytes[posicao..posicao + 8]);
            u64::from_le_bytes(valor)
        };
        Descritor { tipo: u64_em(0) as u32, inicio: u64_em(8), paginas: u64_em(24) }
    })
}

/// Preenche `regioes` com a tradução do mapa cru do firmware. Vizinhas do mesmo tipo
/// viram uma região só. Devolve quantas posições ficaram em uso.
pub fn montar(mapa: &[u8], passo: usize, regioes: &mut [RegiaoDeMemoria]) -> Result<usize, MapaCheio> {
    let mut quantidade: usize = 0;
    for descritor in descritores(mapa, passo) {
        let tamanho = descritor.paginas.saturating_mul(PAGINA);
        if tamanho == 0 {
            continue;
        }
        let tipo = traduzir(descritor.tipo);
        if quantidade > 0 {
            let anterior = &mut regioes[quantidade - 1];
            if anterior.tipo == tipo as u32 && anterior.fim() == descritor.inicio {
                anterior.tamanho = anterior.tamanho.saturating_add(tamanho);
                continue;
            }
        }
        *regioes.get_mut(quantidade).ok_or(MapaCheio)? = RegiaoDeMemoria::nova(descritor.inicio, tamanho, tipo);
        quantidade += 1;
    }
    Ok(quantidade)
}

/// Abre espaço na posição `indice` e põe `regiao` nela.
fn inserir(
    regioes: &mut [RegiaoDeMemoria],
    quantidade: usize,
    indice: usize,
    regiao: RegiaoDeMemoria,
) -> Result<usize, MapaCheio> {
    if quantidade >= regioes.len() {
        return Err(MapaCheio);
    }
    regioes.copy_within(indice..quantidade, indice + 1);
    regioes[indice] = regiao;
    Ok(quantidade + 1)
}

/// Marca a faixa `[inicio, inicio + tamanho)` com o tipo dado, partindo as regiões que ela
/// atravessa. As primeiras `quantidade` posições de `regioes` estão em uso. Devolve a nova
/// quantidade. O que a faixa cobrir fora de qualquer região continua fora do mapa.
pub fn sobrepor(
    regioes: &mut [RegiaoDeMemoria],
    mut quantidade: usize,
    inicio: u64,
    tamanho: u64,
    tipo: TipoDeRegiao,
) -> Result<usize, MapaCheio> {
    let fim = inicio.saturating_add(tamanho);
    let mut indice = 0;
    while indice < quantidade {
        let regiao = regioes[indice];
        let corte_inicio = inicio.max(regiao.inicio);
        let corte_fim = fim.min(regiao.fim());
        if corte_inicio >= corte_fim {
            indice += 1;
            continue;
        }
        let antes = corte_inicio - regiao.inicio;
        let depois = regiao.fim() - corte_fim;
        regioes[indice] =
            RegiaoDeMemoria { inicio: corte_inicio, tamanho: corte_fim - corte_inicio, tipo: tipo as u32, reservado: 0 };
        if antes > 0 {
            let pedaco = RegiaoDeMemoria { inicio: regiao.inicio, tamanho: antes, ..regiao };
            quantidade = inserir(regioes, quantidade, indice, pedaco)?;
            indice += 1;
        }
        if depois > 0 {
            let pedaco = RegiaoDeMemoria { inicio: corte_fim, tamanho: depois, ..regiao };
            quantidade = inserir(regioes, quantidade, indice + 1, pedaco)?;
            indice += 1;
        }
        indice += 1;
    }
    Ok(quantidade)
}

#[cfg(test)]
mod testes {
    use super::*;
    use TipoDeRegiao::*;

    #[test]
    fn todos_os_tipos_do_uefi_tem_traducao() {
        // Tabela 7.5 da especificação UEFI 2.10, na ordem dos valores.
        let esperado = [
            Reservada,  // 0 EfiReservedMemoryType
            Carregador, // 1 EfiLoaderCode
            Carregador, // 2 EfiLoaderData
            Carregador, // 3 EfiBootServicesCode
            Carregador, // 4 EfiBootServicesData
            Firmware,   // 5 EfiRuntimeServicesCode
            Firmware,   // 6 EfiRuntimeServicesData
            Livre,      // 7 EfiConventionalMemory
            Defeituosa, // 8 EfiUnusableMemory
            Acpi,       // 9 EfiACPIReclaimMemory
            Acpi,       // 10 EfiACPIMemoryNVS
            Reservada,  // 11 EfiMemoryMappedIO
            Reservada,  // 12 EfiMemoryMappedIOPortSpace
            Reservada,  // 13 EfiPalCode
            Reservada,  // 14 EfiPersistentMemory
            Reservada,  // 15 EfiUnacceptedMemoryType
        ];
        for (tipo_uefi, tipo) in esperado.into_iter().enumerate() {
            assert_eq!(traduzir(tipo_uefi as u32), tipo, "tipo {tipo_uefi} do UEFI");
        }
    }

    #[test]
    fn so_a_memoria_convencional_e_livre() {
        for tipo_uefi in (0..=0x1000).chain([0x7000_0000, 0x8000_0000, u32::MAX]) {
            assert_eq!(traduzir(tipo_uefi) == Livre, tipo_uefi == 7, "tipo {tipo_uefi} do UEFI");
        }
    }

    #[test]
    fn tipo_desconhecido_e_reservado() {
        for tipo_uefi in [16, 100, 0x7000_0000, 0x8000_0001, u32::MAX] {
            assert_eq!(traduzir(tipo_uefi), Reservada);
        }
    }

    fn mapa<const N: usize>(usadas: &[(u64, u64, TipoDeRegiao)]) -> [RegiaoDeMemoria; N] {
        let mut regioes = [RegiaoDeMemoria::VAZIA; N];
        for (regiao, &(inicio, tamanho, tipo)) in regioes.iter_mut().zip(usadas) {
            *regiao = RegiaoDeMemoria::nova(inicio, tamanho, tipo);
        }
        regioes
    }

    fn conferir(regioes: &[RegiaoDeMemoria], esperado: &[(u64, u64, TipoDeRegiao)]) {
        assert_eq!(regioes.len(), esperado.len());
        for (regiao, &(inicio, tamanho, tipo)) in regioes.iter().zip(esperado) {
            assert_eq!((regiao.inicio, regiao.tamanho, regiao.tipo()), (inicio, tamanho, Some(tipo)));
        }
    }

    fn mapa_cru(passo: usize, descritores: &[(u32, u64, u64)]) -> std::vec::Vec<u8> {
        let mut bytes = std::vec![0xEEu8; passo * descritores.len()];
        for (indice, &(tipo, inicio, paginas)) in descritores.iter().enumerate() {
            let base = indice * passo;
            bytes[base..base + 4].copy_from_slice(&tipo.to_le_bytes());
            bytes[base + 4..base + 8].fill(0);
            bytes[base + 8..base + 16].copy_from_slice(&inicio.to_le_bytes());
            bytes[base + 24..base + 32].copy_from_slice(&paginas.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn descritores_sao_lidos_com_o_passo_do_firmware() {
        for passo in [40, 48, 64] {
            let bytes = mapa_cru(passo, &[(7, 0x1000, 3), (4, 0x10_0000, 1)]);
            let lidos: std::vec::Vec<_> = descritores(&bytes, passo).collect();
            assert_eq!(
                lidos,
                [Descritor { tipo: 7, inicio: 0x1000, paginas: 3 }, Descritor { tipo: 4, inicio: 0x10_0000, paginas: 1 }]
            );
        }
    }

    #[test]
    fn passo_invalido_nao_devolve_nada() {
        let bytes = mapa_cru(40, &[(7, 0x1000, 3)]);
        assert_eq!(descritores(&bytes, 0).count(), 0);
        assert_eq!(descritores(&bytes, 39).count(), 0);
        // Um pedaço de descritor no fim é ignorado.
        assert_eq!(descritores(&bytes[..39], 40).count(), 0);
    }

    #[test]
    fn mapa_montado_traduz_e_junta_vizinhas() {
        let bytes = mapa_cru(
            48,
            &[
                (7, 0, 0x10),         // livre
                (7, 0x1_0000, 0x10),  // livre, vizinha: junta
                (4, 0x2_0000, 1),     // serviços de boot
                (2, 0x2_1000, 1),     // carregador, vizinha do mesmo tipo do iagOS: junta
                (7, 0x10_0000, 0),    // vazia: ignorada
                (7, 0x10_0000, 2),    // livre, sem vizinha
                (10, 0x10_2000, 1),   // ACPI
            ],
        );
        let mut regioes = [RegiaoDeMemoria::VAZIA; 8];
        let quantidade = montar(&bytes, 48, &mut regioes).unwrap();
        conferir(
            &regioes[..quantidade],
            &[(0, 0x2_0000, Livre), (0x2_0000, 0x2000, Carregador), (0x10_0000, 0x2000, Livre), (0x10_2000, 0x1000, Acpi)],
        );
    }

    #[test]
    fn mapa_montado_acusa_falta_de_espaco() {
        let bytes = mapa_cru(40, &[(7, 0, 1), (4, 0x1000, 1), (7, 0x2000, 1)]);
        let mut regioes = [RegiaoDeMemoria::VAZIA; 2];
        assert_eq!(montar(&bytes, 40, &mut regioes), Err(MapaCheio));
        let mut regioes = [RegiaoDeMemoria::VAZIA; 3];
        assert_eq!(montar(&bytes, 40, &mut regioes), Ok(3));
    }

    #[test]
    fn faixa_no_meio_de_uma_regiao_a_parte_em_tres() {
        let mut regioes: [_; 8] = mapa(&[(0, 0x1000, Reservada), (0x1000, 0x9000, Carregador), (0xA000, 0x1000, Livre)]);
        let quantidade = sobrepor(&mut regioes, 3, 0x3000, 0x2000, Nucleo).unwrap();
        conferir(
            &regioes[..quantidade],
            &[
                (0, 0x1000, Reservada),
                (0x1000, 0x2000, Carregador),
                (0x3000, 0x2000, Nucleo),
                (0x5000, 0x5000, Carregador),
                (0xA000, 0x1000, Livre),
            ],
        );
    }

    #[test]
    fn faixa_igual_a_regiao_so_troca_o_tipo() {
        let mut regioes: [_; 2] = mapa(&[(0, 0x1000, Livre), (0x1000, 0x1000, Carregador)]);
        let quantidade = sobrepor(&mut regioes, 2, 0x1000, 0x1000, PilhaNucleo).unwrap();
        conferir(&regioes[..quantidade], &[(0, 0x1000, Livre), (0x1000, 0x1000, PilhaNucleo)]);
    }

    #[test]
    fn faixa_no_comeco_ou_no_fim_parte_em_duas() {
        let mut regioes: [_; 4] = mapa(&[(0x1000, 0x4000, Carregador)]);
        let quantidade = sobrepor(&mut regioes, 1, 0x1000, 0x1000, Nucleo).unwrap();
        let quantidade = sobrepor(&mut regioes, quantidade, 0x4000, 0x1000, PilhaNucleo).unwrap();
        conferir(
            &regioes[..quantidade],
            &[(0x1000, 0x1000, Nucleo), (0x2000, 0x2000, Carregador), (0x4000, 0x1000, PilhaNucleo)],
        );
    }

    #[test]
    fn faixa_que_atravessa_varias_regioes() {
        let mut regioes: [_; 8] = mapa(&[(0, 0x2000, Livre), (0x2000, 0x2000, Carregador), (0x4000, 0x2000, Livre)]);
        let quantidade = sobrepor(&mut regioes, 3, 0x1000, 0x4000, Nucleo).unwrap();
        conferir(
            &regioes[..quantidade],
            &[
                (0, 0x1000, Livre),
                (0x1000, 0x1000, Nucleo),
                (0x2000, 0x2000, Nucleo),
                (0x4000, 0x1000, Nucleo),
                (0x5000, 0x1000, Livre),
            ],
        );
    }

    #[test]
    fn faixa_fora_do_mapa_nao_muda_nada() {
        let mut regioes: [_; 2] = mapa(&[(0, 0x1000, Livre)]);
        assert_eq!(sobrepor(&mut regioes, 1, 0x5000, 0x1000, Nucleo), Ok(1));
        assert_eq!(sobrepor(&mut regioes, 1, 0x1000, 0x1000, Nucleo), Ok(1));
        assert_eq!(sobrepor(&mut regioes, 1, 0x800, 0, Nucleo), Ok(1));
        conferir(&regioes[..1], &[(0, 0x1000, Livre)]);
    }

    #[test]
    fn mapa_sem_espaco_acusa_que_esta_cheio() {
        let mut regioes: [_; 2] = mapa(&[(0, 0x3000, Livre)]);
        assert_eq!(sobrepor(&mut regioes, 1, 0x1000, 0x1000, Nucleo), Err(MapaCheio));
        let mut regioes: [_; 3] = mapa(&[(0, 0x3000, Livre)]);
        assert_eq!(sobrepor(&mut regioes, 1, 0x1000, 0x1000, Nucleo), Ok(3));
    }

    #[test]
    fn regioes_fora_de_ordem_tambem_sao_partidas() {
        let mut regioes: [_; 6] = mapa(&[(0x8000, 0x2000, Carregador), (0, 0x2000, Livre)]);
        let quantidade = sobrepor(&mut regioes, 2, 0x9000, 0x1000, Nucleo).unwrap();
        conferir(&regioes[..quantidade], &[(0x8000, 0x1000, Carregador), (0x9000, 0x1000, Nucleo), (0, 0x2000, Livre)]);
    }
}
