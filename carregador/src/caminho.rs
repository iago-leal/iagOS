//! Caminho do núcleo dentro da partição: a mesma pasta de onde o carregador foi lançado.

const BARRA: u16 = b'\\' as u16;

/// Nome do arquivo do núcleo, ao lado do carregador.
pub const NOME_DO_NUCLEO: &str = "nucleo.elf";

/// Junta mais um pedaço a um caminho em montagem. O firmware pode entregar o caminho do
/// carregador em vários pedaços, com ou sem barra nas pontas. `usado` é quanto de
/// `caminho` já está preenchido. Devolve o novo tamanho, ou `None` se não couber.
pub fn juntar(caminho: &mut [u16], mut usado: usize, pedaco: impl IntoIterator<Item = u16>) -> Option<usize> {
    let mut primeiro = true;
    for unidade in pedaco {
        if unidade == 0 {
            break;
        }
        if primeiro {
            primeiro = false;
            let termina_em_barra = usado > 0 && caminho[usado - 1] == BARRA;
            if usado > 0 && !termina_em_barra && unidade != BARRA {
                *caminho.get_mut(usado)? = BARRA;
                usado += 1;
            } else if termina_em_barra && unidade == BARRA {
                continue;
            }
        }
        *caminho.get_mut(usado)? = unidade;
        usado += 1;
    }
    Some(usado)
}

/// Troca o nome do arquivo do carregador pelo do núcleo, mantendo a pasta. Recebe o
/// caminho do carregador sem o terminador e escreve em `saida` o caminho do núcleo, com o
/// terminador nulo. Devolve o tamanho escrito, contando o terminador, ou `None` se não
/// couber.
pub fn caminho_do_nucleo(carregador: &[u16], saida: &mut [u16]) -> Option<usize> {
    let pasta = carregador.iter().rposition(|&unidade| unidade == BARRA).map_or(0, |barra| barra + 1);
    let tamanho = pasta + NOME_DO_NUCLEO.len() + 1;
    if tamanho > saida.len() {
        return None;
    }
    saida[..pasta].copy_from_slice(&carregador[..pasta]);
    for (destino, byte) in saida[pasta..].iter_mut().zip(NOME_DO_NUCLEO.bytes()) {
        *destino = byte as u16;
    }
    saida[tamanho - 1] = 0;
    Some(tamanho)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::string::String;
    use std::vec::Vec;

    fn ucs2(texto: &str) -> Vec<u16> {
        texto.encode_utf16().collect()
    }

    fn nucleo_para(carregador: &str) -> String {
        let mut saida = [0xFFFFu16; 64];
        let tamanho = caminho_do_nucleo(&ucs2(carregador), &mut saida).unwrap();
        assert_eq!(saida[tamanho - 1], 0);
        String::from_utf16(&saida[..tamanho - 1]).unwrap()
    }

    #[test]
    fn nucleo_fica_na_pasta_do_carregador() {
        assert_eq!(nucleo_para(r"\EFI\BOOT\BOOTX64.EFI"), r"\EFI\BOOT\nucleo.elf");
        assert_eq!(nucleo_para(r"\EFI\iagOS\iagos.efi"), r"\EFI\iagOS\nucleo.elf");
    }

    #[test]
    fn carregador_na_raiz() {
        assert_eq!(nucleo_para(r"\iagos.efi"), r"\nucleo.elf");
        assert_eq!(nucleo_para("iagos.efi"), "nucleo.elf");
        assert_eq!(nucleo_para(""), "nucleo.elf");
    }

    #[test]
    fn caminho_que_nao_cabe() {
        let mut saida = [0u16; 16];
        assert_eq!(caminho_do_nucleo(&ucs2(r"\EFI\BOOT\BOOTX64.EFI"), &mut saida), None);
        let mut saida = [0u16; 21];
        assert_eq!(caminho_do_nucleo(&ucs2(r"\EFI\BOOT\BOOTX64.EFI"), &mut saida), Some(21));
    }

    fn juntar_tudo(pedacos: &[&str]) -> Option<String> {
        let mut caminho = [0u16; 24];
        let mut usado = 0;
        for pedaco in pedacos {
            // O firmware entrega cada pedaço com o terminador nulo.
            usado = juntar(&mut caminho, usado, ucs2(pedaco).into_iter().chain([0, 0x41]))?;
        }
        Some(String::from_utf16(&caminho[..usado]).unwrap())
    }

    #[test]
    fn pedaco_unico_passa_inteiro() {
        assert_eq!(juntar_tudo(&[r"\EFI\BOOT\BOOTX64.EFI"]).unwrap(), r"\EFI\BOOT\BOOTX64.EFI");
    }

    #[test]
    fn pedacos_ganham_uma_barra_entre_eles() {
        assert_eq!(juntar_tudo(&[r"\EFI", "BOOT", "BOOTX64.EFI"]).unwrap(), r"\EFI\BOOT\BOOTX64.EFI");
        assert_eq!(juntar_tudo(&[r"\EFI\", r"\BOOT\", "A.EFI"]).unwrap(), r"\EFI\BOOT\A.EFI");
        assert_eq!(juntar_tudo(&[r"\EFI", r"\BOOT", r"\A.EFI"]).unwrap(), r"\EFI\BOOT\A.EFI");
        assert_eq!(juntar_tudo(&["", r"\EFI", "", "A.EFI"]).unwrap(), r"\EFI\A.EFI");
    }

    #[test]
    fn caminho_longo_demais_nao_cabe() {
        assert_eq!(juntar_tudo(&[r"\EFI\BOOT", r"UMA\PASTA\COMPRIDA", "A.EFI"]), None);
        assert_eq!(juntar_tudo(&[r"\EFI\BOOT\UMA\PASTA\LONG", "A"]), None);
    }
}
