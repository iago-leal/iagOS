//! Tela: desenho direto no quadro de vídeo linear que o firmware entregou.
//!
//! O quadro tem 32 bits por pixel. A ordem das cores muda com o formato, e uma linha pode
//! ocupar na memória mais pixels do que a largura visível (o passo).

use crate::fonte::{self, Glifo};
use passagem::{FormatoDePixel, QuadroDeVideo};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Cor {
    pub const fn nova(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// O valor de 32 bits que representa a cor no formato pedido.
    pub const fn codificar(self, formato: FormatoDePixel) -> u32 {
        let (r, g, b) = (self.r as u32, self.g as u32, self.b as u32);
        match formato {
            FormatoDePixel::Rgb8 => r | (g << 8) | (b << 16),
            FormatoDePixel::Bgr8 => b | (g << 8) | (r << 16),
        }
    }
}

/// Cor de fundo do iagOS.
pub const FUNDO: Cor = Cor::nova(0x10, 0x15, 0x21);
/// Cor do texto.
pub const TEXTO: Cor = Cor::nova(0xE7, 0xED, 0xF5);
/// Cor das mensagens de erro.
pub const ERRO: Cor = Cor::nova(0xEF, 0x8A, 0x7E);

/// Ampliação normal do nome do sistema.
pub const FATOR_GRANDE: usize = 4;

/// Onde e com que ampliação um texto de uma linha fica centralizado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Posicao {
    pub x: usize,
    pub y: usize,
    pub fator: usize,
}

/// Centraliza um texto de `caracteres` glifos numa tela de `largura` por `altura`. Tenta a
/// ampliação normal e, se não couber, o tamanho natural da fonte. Sem espaço nem para isso,
/// devolve `None`.
pub fn centralizar(largura: usize, altura: usize, caracteres: usize) -> Option<Posicao> {
    [FATOR_GRANDE, 1].into_iter().find_map(|fator| {
        let largura_do_texto = caracteres * fonte::LARGURA * fator;
        let altura_do_texto = fonte::ALTURA * fator;
        (largura_do_texto <= largura && altura_do_texto <= altura).then(|| Posicao {
            x: (largura - largura_do_texto) / 2,
            y: (altura - altura_do_texto) / 2,
            fator,
        })
    })
}

pub struct Tela {
    base: *mut u32,
    largura: usize,
    altura: usize,
    passo: usize,
    formato: FormatoDePixel,
}

impl Tela {
    /// # Safety
    ///
    /// `base` precisa apontar para `passo * altura` pixels de 32 bits, graváveis enquanto a
    /// tela existir, e `passo` não pode ser menor que `largura`.
    pub unsafe fn nova(base: *mut u32, largura: usize, altura: usize, passo: usize, formato: FormatoDePixel) -> Self {
        Self { base, largura, altura, passo, formato }
    }

    /// Monta a tela a partir do quadro da passagem de boot. Devolve `None` se o quadro for
    /// incoerente: endereço nulo, dimensão zero, passo menor que a largura ou formato
    /// desconhecido.
    ///
    /// # Safety
    ///
    /// O quadro precisa descrever memória de vídeo de verdade (ver [`Tela::nova`]).
    pub unsafe fn do_quadro(quadro: &QuadroDeVideo) -> Option<Self> {
        let formato = quadro.formato()?;
        if quadro.endereco == 0 || quadro.largura == 0 || quadro.altura == 0 || quadro.passo < quadro.largura {
            return None;
        }
        Some(unsafe {
            Self::nova(
                quadro.endereco as *mut u32,
                quadro.largura as usize,
                quadro.altura as usize,
                quadro.passo as usize,
                formato,
            )
        })
    }

    pub fn largura(&self) -> usize {
        self.largura
    }

    pub fn altura(&self) -> usize {
        self.altura
    }

    /// Pinta um pixel. Fora da área visível, não faz nada.
    pub fn pixel(&mut self, x: usize, y: usize, cor: Cor) {
        if x < self.largura && y < self.altura {
            let valor = cor.codificar(self.formato);
            unsafe { self.base.add(y * self.passo + x).write_volatile(valor) };
        }
    }

    /// Pinta um retângulo, cortado na borda da tela.
    pub fn retangulo(&mut self, x: usize, y: usize, largura: usize, altura: usize, cor: Cor) {
        let valor = cor.codificar(self.formato);
        let fim_x = x.saturating_add(largura).min(self.largura);
        let fim_y = y.saturating_add(altura).min(self.altura);
        for linha in y..fim_y {
            for coluna in x..fim_x {
                unsafe { self.base.add(linha * self.passo + coluna).write_volatile(valor) };
            }
        }
    }

    /// Pinta a área visível inteira. A sobra de cada linha, entre a largura e o passo, não
    /// é tocada.
    pub fn preencher(&mut self, cor: Cor) {
        self.retangulo(0, 0, self.largura, self.altura, cor);
    }

    /// Desenha um glifo com o canto superior esquerdo em (x, y). Cada pixel do glifo vira um
    /// quadrado de `fator` pixels de lado. Só os pixels acesos são pintados.
    pub fn glifo(&mut self, x: usize, y: usize, fator: usize, glifo: &Glifo, cor: Cor) {
        for (linha, bits) in glifo.iter().enumerate() {
            for coluna in 0..fonte::LARGURA {
                if bits & (0x80 >> coluna) != 0 {
                    self.retangulo(x + coluna * fator, y + linha * fator, fator, fator, cor);
                }
            }
        }
    }

    /// Escreve um texto numa linha só, a partir de (x, y).
    pub fn texto(&mut self, x: usize, y: usize, fator: usize, texto: &str, cor: Cor) {
        for (indice, caractere) in texto.chars().enumerate() {
            self.glifo(x + indice * fonte::LARGURA * fator, y, fator, fonte::glifo(caractere), cor);
        }
    }

    /// Escreve um texto a partir de (x, y), mudando de linha na borda direita e em cada
    /// `\n`. O que não couber na altura da tela fica de fora.
    pub fn texto_em_linhas(&mut self, x: usize, y: usize, fator: usize, texto: &str, cor: Cor) {
        let (largura_do_glifo, altura_do_glifo) = (fonte::LARGURA * fator, fonte::ALTURA * fator);
        let (mut coluna, mut linha) = (x, y);
        for caractere in texto.chars() {
            if caractere == '\n' || coluna + largura_do_glifo > self.largura {
                coluna = x;
                linha += altura_do_glifo;
            }
            if linha + altura_do_glifo > self.altura {
                return;
            }
            if caractere != '\n' {
                self.glifo(coluna, linha, fator, fonte::glifo(caractere), cor);
                coluna += largura_do_glifo;
            }
        }
    }
}

/// Quadro de vídeo de mentira para os testes.
#[cfg(test)]
pub mod falsa {
    use super::*;
    use std::vec;
    use std::vec::Vec;

    /// Valor que nenhuma cor produz: o byte mais alto de uma cor codificada é sempre zero.
    pub const INTOCADO: u32 = 0xDEAD_BEEF;

    pub struct Quadro {
        pub pixels: Vec<u32>,
        pub largura: usize,
        pub altura: usize,
        pub passo: usize,
        pub formato: FormatoDePixel,
    }

    impl Quadro {
        pub fn novo(largura: usize, altura: usize, passo: usize, formato: FormatoDePixel) -> Self {
            Self { pixels: vec![INTOCADO; passo * altura], largura, altura, passo, formato }
        }

        pub fn tela(&mut self) -> Tela {
            unsafe { Tela::nova(self.pixels.as_mut_ptr(), self.largura, self.altura, self.passo, self.formato) }
        }

        pub fn em(&self, x: usize, y: usize) -> u32 {
            self.pixels[y * self.passo + x]
        }

        /// Quantos pixels visíveis têm exatamente esta cor.
        pub fn contar(&self, cor: Cor) -> usize {
            let valor = cor.codificar(self.formato);
            (0..self.altura).flat_map(|y| (0..self.largura).map(move |x| (x, y))).filter(|(x, y)| self.em(*x, *y) == valor).count()
        }

        /// Menor retângulo que contém todos os pixels desta cor: (x mínimo, y mínimo,
        /// x máximo, y máximo).
        pub fn limites(&self, cor: Cor) -> Option<(usize, usize, usize, usize)> {
            let valor = cor.codificar(self.formato);
            let mut limites: Option<(usize, usize, usize, usize)> = None;
            for y in 0..self.altura {
                for x in 0..self.largura {
                    if self.em(x, y) == valor {
                        let (x0, y0, x1, y1) = limites.unwrap_or((x, y, x, y));
                        limites = Some((x0.min(x), y0.min(y), x1.max(x), y1.max(y)));
                    }
                }
            }
            limites
        }

        /// Confere que a sobra de cada linha, além da largura visível, não foi escrita.
        pub fn sobra_intocada(&self) -> bool {
            (0..self.altura).all(|y| (self.largura..self.passo).all(|x| self.em(x, y) == INTOCADO))
        }
    }
}

#[cfg(test)]
mod testes {
    use super::falsa::*;
    use super::*;

    const COR: Cor = Cor::nova(0x11, 0x22, 0x33);

    #[test]
    fn codificacao_nos_dois_formatos() {
        assert_eq!(COR.codificar(FormatoDePixel::Rgb8), 0x0033_2211);
        assert_eq!(COR.codificar(FormatoDePixel::Bgr8), 0x0011_2233);
        // Na memória (little-endian), o primeiro byte é o vermelho em Rgb8 e o azul em Bgr8.
        assert_eq!(COR.codificar(FormatoDePixel::Rgb8).to_le_bytes(), [0x11, 0x22, 0x33, 0]);
        assert_eq!(COR.codificar(FormatoDePixel::Bgr8).to_le_bytes(), [0x33, 0x22, 0x11, 0]);
    }

    #[test]
    fn pixel_respeita_o_passo_nos_dois_formatos() {
        for formato in [FormatoDePixel::Rgb8, FormatoDePixel::Bgr8] {
            let mut quadro = Quadro::novo(10, 4, 16, formato);
            quadro.tela().pixel(3, 2, COR);
            assert_eq!(quadro.pixels[2 * 16 + 3], COR.codificar(formato));
            assert_eq!(quadro.contar(COR), 1);
            assert!(quadro.sobra_intocada());
        }
    }

    #[test]
    fn pixel_fora_da_tela_nao_escreve() {
        let mut quadro = Quadro::novo(10, 4, 16, FormatoDePixel::Bgr8);
        let mut tela = quadro.tela();
        tela.pixel(10, 0, COR);
        tela.pixel(15, 0, COR);
        tela.pixel(0, 4, COR);
        assert!(quadro.pixels.iter().all(|pixel| *pixel == INTOCADO));
    }

    #[test]
    fn preencher_pinta_so_a_area_visivel() {
        let mut quadro = Quadro::novo(10, 4, 16, FormatoDePixel::Rgb8);
        quadro.tela().preencher(FUNDO);
        assert_eq!(quadro.contar(FUNDO), 40);
        assert!(quadro.sobra_intocada());
    }

    #[test]
    fn retangulo_e_cortado_na_borda() {
        let mut quadro = Quadro::novo(10, 4, 12, FormatoDePixel::Rgb8);
        quadro.tela().retangulo(8, 3, 100, 100, COR);
        assert_eq!(quadro.contar(COR), 2);
        assert_eq!(quadro.limites(COR), Some((8, 3, 9, 3)));
        assert!(quadro.sobra_intocada());
    }

    #[test]
    fn glifo_ampliado_ocupa_quadrados_inteiros() {
        let mut quadro = Quadro::novo(40, 70, 48, FormatoDePixel::Bgr8);
        let mut glifo = [0u8; 16];
        glifo[1] = 0b0100_0000;
        glifo[15] = 0b0000_0001;
        quadro.tela().glifo(4, 2, 4, &glifo, COR);
        assert_eq!(quadro.contar(COR), 32);
        assert_eq!(quadro.limites(COR), Some((4 + 4, 2 + 4, 4 + 31, 2 + 63)));
        assert_eq!(quadro.em(8, 6), COR.codificar(FormatoDePixel::Bgr8));
        assert_eq!(quadro.em(11, 9), COR.codificar(FormatoDePixel::Bgr8));
        assert_eq!(quadro.em(12, 6), INTOCADO);
    }

    #[test]
    fn texto_avanca_um_glifo_por_caractere() {
        let mut quadro = Quadro::novo(64, 16, 64, FormatoDePixel::Rgb8);
        quadro.tela().texto(0, 0, 1, "||", COR);
        // A barra vertical acende as colunas 3 e 4 de cada glifo.
        assert_eq!(quadro.limites(COR), Some((3, 0, 12, 13)));
        assert_eq!(quadro.contar(COR), 2 * 2 * 14);
    }

    #[test]
    fn centraliza_com_ampliacao_normal() {
        assert_eq!(centralizar(1280, 800, 5), Some(Posicao { x: 560, y: 368, fator: 4 }));
        assert_eq!(centralizar(160, 64, 5), Some(Posicao { x: 0, y: 0, fator: 4 }));
        // Sobra ímpar: o desvio do centro é de meio pixel, dentro da tolerância de 1.
        assert_eq!(centralizar(1367, 769, 5), Some(Posicao { x: 603, y: 352, fator: 4 }));
    }

    #[test]
    fn tela_pequena_usa_o_tamanho_natural() {
        assert_eq!(centralizar(159, 600, 5), Some(Posicao { x: 59, y: 292, fator: 1 }));
        assert_eq!(centralizar(640, 63, 5), Some(Posicao { x: 300, y: 23, fator: 1 }));
        assert_eq!(centralizar(40, 16, 5), Some(Posicao { x: 0, y: 0, fator: 1 }));
    }

    #[test]
    fn tela_pequena_demais_nao_recebe_texto() {
        assert_eq!(centralizar(39, 600, 5), None);
        assert_eq!(centralizar(640, 15, 5), None);
    }

    #[test]
    fn texto_em_linhas_quebra_na_borda_e_para_no_fim() {
        let mut quadro = Quadro::novo(20, 34, 24, FormatoDePixel::Rgb8);
        // Cabem 2 glifos por linha e 2 linhas: o quinto caractere fica de fora.
        quadro.tela().texto_em_linhas(0, 0, 1, "|||||", COR);
        assert_eq!(quadro.contar(COR), 4 * 2 * 14);
        assert_eq!(quadro.limites(COR), Some((3, 0, 12, 29)));
        assert!(quadro.sobra_intocada());
    }

    #[test]
    fn texto_em_linhas_obedece_a_nova_linha() {
        let mut quadro = Quadro::novo(64, 32, 64, FormatoDePixel::Rgb8);
        quadro.tela().texto_em_linhas(8, 0, 1, "|\n|", COR);
        assert_eq!(quadro.limites(COR), Some((11, 0, 12, 29)));
    }

    #[test]
    fn quadro_incoerente_nao_vira_tela() {
        let bom = QuadroDeVideo { endereco: 0x1000, largura: 10, altura: 4, passo: 16, formato: 2 };
        assert!(unsafe { Tela::do_quadro(&bom) }.is_some());
        for ruim in [
            QuadroDeVideo { endereco: 0, ..bom },
            QuadroDeVideo { largura: 0, ..bom },
            QuadroDeVideo { altura: 0, ..bom },
            QuadroDeVideo { passo: 9, ..bom },
            QuadroDeVideo { formato: 3, ..bom },
        ] {
            assert!(unsafe { Tela::do_quadro(&ruim) }.is_none());
        }
    }
}
