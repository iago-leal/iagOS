//! Texto sem alocação: números em decimal e um acumulador de tamanho fixo.

use core::fmt;

/// Maior número de algarismos de um `u64` em decimal.
pub const ALGARISMOS_DE_U64: usize = 20;

/// Escreve `valor` em decimal no fim de `espaco` e devolve o trecho usado.
pub fn decimal(valor: u64, espaco: &mut [u8; ALGARISMOS_DE_U64]) -> &str {
    let mut resto = valor;
    let mut inicio = espaco.len();
    loop {
        inicio -= 1;
        espaco[inicio] = b'0' + (resto % 10) as u8;
        resto /= 10;
        if resto == 0 {
            break;
        }
    }
    // Só algarismos ASCII foram escritos.
    unsafe { core::str::from_utf8_unchecked(&espaco[inicio..]) }
}

/// Acumulador de texto com capacidade fixa. O que não cabe é descartado, sem erro: serve
/// para mensagens de diagnóstico, em que um texto cortado vale mais do que nenhum.
pub struct TextoFixo<const N: usize> {
    bytes: [u8; N],
    usados: usize,
    cortado: bool,
}

impl<const N: usize> TextoFixo<N> {
    pub const fn novo() -> Self {
        Self { bytes: [0; N], usados: 0, cortado: false }
    }

    pub fn como_str(&self) -> &str {
        // `write_str` só guarda caracteres inteiros.
        unsafe { core::str::from_utf8_unchecked(&self.bytes[..self.usados]) }
    }

    /// Diz se algum texto ficou de fora. Depois do primeiro corte, nada mais entra.
    pub fn foi_cortado(&self) -> bool {
        self.cortado
    }
}

impl<const N: usize> Default for TextoFixo<N> {
    fn default() -> Self {
        Self::novo()
    }
}

impl<const N: usize> fmt::Write for TextoFixo<N> {
    fn write_str(&mut self, texto: &str) -> fmt::Result {
        for caractere in texto.chars() {
            let tamanho = caractere.len_utf8();
            if self.cortado || self.usados + tamanho > N {
                self.cortado = true;
                break;
            }
            caractere.encode_utf8(&mut self.bytes[self.usados..]);
            self.usados += tamanho;
        }
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use core::fmt::Write;

    fn em_decimal(valor: u64) -> std::string::String {
        let mut espaco = [0; ALGARISMOS_DE_U64];
        decimal(valor, &mut espaco).into()
    }

    #[test]
    fn decimal_nos_extremos() {
        assert_eq!(em_decimal(0), "0");
        assert_eq!(em_decimal(7), "7");
        assert_eq!(em_decimal(10), "10");
        assert_eq!(em_decimal(1280), "1280");
        assert_eq!(em_decimal(u64::MAX), "18446744073709551615");
    }

    #[test]
    fn decimal_igual_ao_da_biblioteca_padrao() {
        let mut valor = 1u64;
        while valor < u64::MAX / 7 {
            assert_eq!(em_decimal(valor), std::format!("{valor}"));
            valor = valor * 7 + 3;
        }
    }

    #[test]
    fn texto_fixo_guarda_o_que_cabe() {
        let mut texto = TextoFixo::<8>::novo();
        write!(texto, "{}-{}", 12, "abc").unwrap();
        assert_eq!(texto.como_str(), "12-abc");
        assert!(!texto.foi_cortado());
        write!(texto, "defgh").unwrap();
        assert_eq!(texto.como_str(), "12-abcde");
        assert!(texto.foi_cortado());
    }

    #[test]
    fn texto_fixo_nao_corta_caractere_ao_meio() {
        let mut texto = TextoFixo::<4>::novo();
        write!(texto, "açãox").unwrap();
        write!(texto, "y").unwrap();
        assert_eq!(texto.como_str(), "aç");
        assert!(texto.foi_cortado());
    }
}
