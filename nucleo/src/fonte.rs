//! Fonte do iagOS: 95 glifos de 8×16 pixels para o ASCII imprimível (0x20 a 0x7E).
//!
//! Cada glifo é desenhado aqui mesmo, numa grade de 5 colunas por 7 linhas, uma linha da
//! grade por grupo de algarismos (`1` é pixel aceso). As letras que descem abaixo da linha
//! de base (`g`, `j`, `p`, `q`, `y`) têm uma oitava linha: sem ela, o `g` se confunde com
//! o `9`. A conversão para 8×16 acontece na compilação: cada linha da grade vira duas
//! linhas do glifo, o traço ganha um pixel de espessura e sobra uma coluna vazia de cada
//! lado. As duas últimas linhas do glifo ficam para a oitava linha da grade; nos outros
//! glifos, elas são o espaço entre uma linha de texto e a seguinte.

/// Largura de um glifo, em pixels.
pub const LARGURA: usize = 8;
/// Altura de um glifo, em pixels.
pub const ALTURA: usize = 16;

/// Primeiro caractere com glifo.
pub const PRIMEIRO: u8 = 0x20;
/// Último caractere com glifo.
pub const ULTIMO: u8 = 0x7E;
/// Quantidade de glifos.
pub const QUANTIDADE: usize = (ULTIMO - PRIMEIRO) as usize + 1;

/// Um glifo: 16 linhas de 8 pixels. O bit mais alto é o pixel da esquerda.
pub type Glifo = [u8; ALTURA];

const COLUNAS_DA_GRADE: usize = 5;
const LINHAS_DA_GRADE: usize = 7;
/// Com a linha a mais das letras que descem abaixo da linha de base.
const LINHAS_COM_DESCIDA: usize = LINHAS_DA_GRADE + 1;

#[rustfmt::skip]
const DESENHOS: [&str; QUANTIDADE] = [
    /* ' ' */ "00000 00000 00000 00000 00000 00000 00000",
    /* '!' */ "00100 00100 00100 00100 00000 00000 00100",
    /* '"' */ "01010 01010 01010 00000 00000 00000 00000",
    /* '#' */ "01010 01010 11111 01010 11111 01010 01010",
    /* '$' */ "00100 01111 10100 01110 00101 11110 00100",
    /* '%' */ "11000 11001 00010 00100 01000 10011 00011",
    /* '&' */ "01100 10010 10100 01000 10101 10010 01101",
    /* ''' */ "01100 00100 01000 00000 00000 00000 00000",
    /* '(' */ "00010 00100 01000 01000 01000 00100 00010",
    /* ')' */ "01000 00100 00010 00010 00010 00100 01000",
    /* '*' */ "00000 00100 10101 01110 10101 00100 00000",
    /* '+' */ "00000 00100 00100 11111 00100 00100 00000",
    /* ',' */ "00000 00000 00000 00000 01100 00100 01000",
    /* '-' */ "00000 00000 00000 11111 00000 00000 00000",
    /* '.' */ "00000 00000 00000 00000 00000 01100 01100",
    /* '/' */ "00000 00001 00010 00100 01000 10000 00000",
    /* '0' */ "01110 10001 10011 10101 11001 10001 01110",
    /* '1' */ "00100 01100 00100 00100 00100 00100 01110",
    /* '2' */ "01110 10001 00001 00010 00100 01000 11111",
    /* '3' */ "11111 00010 00100 00010 00001 10001 01110",
    /* '4' */ "00010 00110 01010 10010 11111 00010 00010",
    /* '5' */ "11111 10000 11110 00001 00001 10001 01110",
    /* '6' */ "00110 01000 10000 11110 10001 10001 01110",
    /* '7' */ "11111 00001 00010 00100 01000 01000 01000",
    /* '8' */ "01110 10001 10001 01110 10001 10001 01110",
    /* '9' */ "01110 10001 10001 01111 00001 00010 01100",
    /* ':' */ "00000 01100 01100 00000 01100 01100 00000",
    /* ';' */ "00000 01100 01100 00000 01100 00100 01000",
    /* '<' */ "00010 00100 01000 10000 01000 00100 00010",
    /* '=' */ "00000 00000 11111 00000 11111 00000 00000",
    /* '>' */ "01000 00100 00010 00001 00010 00100 01000",
    /* '?' */ "01110 10001 00001 00010 00100 00000 00100",
    /* '@' */ "01110 10001 00001 01101 10101 10101 01110",
    /* 'A' */ "01110 10001 10001 10001 11111 10001 10001",
    /* 'B' */ "11110 10001 10001 11110 10001 10001 11110",
    /* 'C' */ "01110 10001 10000 10000 10000 10001 01110",
    /* 'D' */ "11100 10010 10001 10001 10001 10010 11100",
    /* 'E' */ "11111 10000 10000 11110 10000 10000 11111",
    /* 'F' */ "11111 10000 10000 11110 10000 10000 10000",
    /* 'G' */ "01110 10001 10000 10111 10001 10001 01111",
    /* 'H' */ "10001 10001 10001 11111 10001 10001 10001",
    /* 'I' */ "01110 00100 00100 00100 00100 00100 01110",
    /* 'J' */ "00111 00010 00010 00010 00010 10010 01100",
    /* 'K' */ "10001 10010 10100 11000 10100 10010 10001",
    /* 'L' */ "10000 10000 10000 10000 10000 10000 11111",
    /* 'M' */ "10001 11011 10101 10101 10001 10001 10001",
    /* 'N' */ "10001 10001 11001 10101 10011 10001 10001",
    /* 'O' */ "01110 10001 10001 10001 10001 10001 01110",
    /* 'P' */ "11110 10001 10001 11110 10000 10000 10000",
    /* 'Q' */ "01110 10001 10001 10001 10101 10010 01101",
    /* 'R' */ "11110 10001 10001 11110 10100 10010 10001",
    /* 'S' */ "01111 10000 10000 01110 00001 00001 11110",
    /* 'T' */ "11111 00100 00100 00100 00100 00100 00100",
    /* 'U' */ "10001 10001 10001 10001 10001 10001 01110",
    /* 'V' */ "10001 10001 10001 10001 10001 01010 00100",
    /* 'W' */ "10001 10001 10001 10101 10101 10101 01010",
    /* 'X' */ "10001 10001 01010 00100 01010 10001 10001",
    /* 'Y' */ "10001 10001 10001 01010 00100 00100 00100",
    /* 'Z' */ "11111 00001 00010 00100 01000 10000 11111",
    /* '[' */ "01110 01000 01000 01000 01000 01000 01110",
    /* '\' */ "00000 10000 01000 00100 00010 00001 00000",
    /* ']' */ "01110 00010 00010 00010 00010 00010 01110",
    /* '^' */ "00100 01010 10001 00000 00000 00000 00000",
    /* '_' */ "00000 00000 00000 00000 00000 00000 11111",
    /* '`' */ "01000 00100 00010 00000 00000 00000 00000",
    /* 'a' */ "00000 00000 01110 00001 01111 10001 01111",
    /* 'b' */ "10000 10000 10110 11001 10001 10001 11110",
    /* 'c' */ "00000 00000 01110 10000 10000 10001 01110",
    /* 'd' */ "00001 00001 01101 10011 10001 10001 01111",
    /* 'e' */ "00000 00000 01110 10001 11111 10000 01110",
    /* 'f' */ "00110 01001 01000 11100 01000 01000 01000",
    /* 'g' */ "00000 00000 01111 10001 10001 01111 00001 01110",
    /* 'h' */ "10000 10000 10110 11001 10001 10001 10001",
    /* 'i' */ "00100 00000 01100 00100 00100 00100 01110",
    /* 'j' */ "00010 00000 00110 00010 00010 00010 10010 01100",
    /* 'k' */ "10000 10000 10010 10100 11000 10100 10010",
    /* 'l' */ "01100 00100 00100 00100 00100 00100 01110",
    /* 'm' */ "00000 00000 11010 10101 10101 10001 10001",
    /* 'n' */ "00000 00000 10110 11001 10001 10001 10001",
    /* 'o' */ "00000 00000 01110 10001 10001 10001 01110",
    /* 'p' */ "00000 00000 11110 10001 10001 11110 10000 10000",
    /* 'q' */ "00000 00000 01111 10001 10001 01111 00001 00001",
    /* 'r' */ "00000 00000 10110 11001 10000 10000 10000",
    /* 's' */ "00000 00000 01110 10000 01110 00001 11110",
    /* 't' */ "01000 01000 11100 01000 01000 01001 00110",
    /* 'u' */ "00000 00000 10001 10001 10001 10011 01101",
    /* 'v' */ "00000 00000 10001 10001 10001 01010 00100",
    /* 'w' */ "00000 00000 10001 10001 10101 10101 01010",
    /* 'x' */ "00000 00000 10001 01010 00100 01010 10001",
    /* 'y' */ "00000 00000 10001 10001 10001 01111 00001 01110",
    /* 'z' */ "00000 00000 11111 00010 00100 01000 11111",
    /* '{' */ "00010 00100 00100 01000 00100 00100 00010",
    /* '|' */ "00100 00100 00100 00100 00100 00100 00100",
    /* '}' */ "01000 00100 00100 00010 00100 00100 01000",
    /* '~' */ "00000 00000 01000 10101 00010 00000 00000",
];

/// Converte um desenho da grade num glifo de 8×16.
const fn converter(desenho: &str) -> Glifo {
    let texto = desenho.as_bytes();
    let linhas = (texto.len() + 1) / (COLUNAS_DA_GRADE + 1);
    assert!(texto.len() == linhas * (COLUNAS_DA_GRADE + 1) - 1, "desenho com tamanho errado");
    assert!(linhas == LINHAS_DA_GRADE || linhas == LINHAS_COM_DESCIDA, "desenho com linhas a mais ou a menos");
    let mut glifo = [0u8; ALTURA];
    let mut linha = 0;
    while linha < linhas {
        let inicio = linha * (COLUNAS_DA_GRADE + 1);
        let mut bits = 0u8;
        let mut coluna = 0;
        while coluna < COLUNAS_DA_GRADE {
            bits = match texto[inicio + coluna] {
                b'1' => (bits << 1) | 1,
                b'0' => bits << 1,
                _ => panic!("o desenho só aceita 0 e 1"),
            };
            coluna += 1;
        }
        assert!(linha == linhas - 1 || texto[inicio + COLUNAS_DA_GRADE] == b' ', "falta o espaço entre as linhas");
        // Traço com dois pixels de espessura, nas colunas 1 a 6.
        let pixels = (bits << 2) | (bits << 1);
        glifo[2 * linha] = pixels;
        glifo[2 * linha + 1] = pixels;
        linha += 1;
    }
    glifo
}

const fn converter_todos() -> [Glifo; QUANTIDADE] {
    let mut glifos = [[0u8; ALTURA]; QUANTIDADE];
    let mut indice = 0;
    while indice < QUANTIDADE {
        glifos[indice] = converter(DESENHOS[indice]);
        indice += 1;
    }
    glifos
}

static GLIFOS: [Glifo; QUANTIDADE] = converter_todos();

/// O glifo de um caractere. O que está fora do ASCII imprimível vira `?`.
pub fn glifo(caractere: char) -> &'static Glifo {
    let codigo = caractere as u32;
    let codigo = if codigo >= PRIMEIRO as u32 && codigo <= ULTIMO as u32 { codigo as u8 } else { b'?' };
    &GLIFOS[(codigo - PRIMEIRO) as usize]
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn noventa_e_cinco_glifos() {
        assert_eq!(QUANTIDADE, 95);
        assert_eq!(GLIFOS.len(), 95);
    }

    #[test]
    fn so_o_espaco_e_vazio() {
        assert!(glifo(' ').iter().all(|linha| *linha == 0));
        for codigo in (PRIMEIRO + 1)..=ULTIMO {
            let aceso = glifo(codigo as char).iter().any(|linha| *linha != 0);
            assert!(aceso, "o caractere {:?} está sem desenho", codigo as char);
        }
    }

    #[test]
    fn nao_ha_dois_glifos_iguais() {
        for a in PRIMEIRO..=ULTIMO {
            for b in (a + 1)..=ULTIMO {
                assert_ne!(glifo(a as char), glifo(b as char), "{:?} e {:?} têm o mesmo desenho", a as char, b as char);
            }
        }
    }

    #[test]
    fn margens_ficam_vazias() {
        for codigo in PRIMEIRO..=ULTIMO {
            let g = glifo(codigo as char);
            assert!(g.iter().all(|linha| linha & 0b1000_0001 == 0));
            // Só as letras que descem abaixo da linha de base usam as duas últimas linhas.
            let desce = matches!(codigo, b'g' | b'j' | b'p' | b'q' | b'y');
            assert_eq!([g[14], g[15]] != [0, 0], desce, "{:?}", codigo as char);
        }
    }

    #[test]
    fn conversao_dobra_a_altura_e_engrossa_o_traco() {
        let g = converter("10000 00001 00100 00000 11111 00000 01010");
        assert_eq!([g[0], g[1]], [0b0110_0000; 2]);
        assert_eq!([g[2], g[3]], [0b0000_0110; 2]);
        assert_eq!([g[4], g[5]], [0b0001_1000; 2]);
        assert_eq!([g[6], g[7]], [0; 2]);
        assert_eq!([g[8], g[9]], [0b0111_1110; 2]);
        assert_eq!([g[12], g[13]], [0b0011_1100; 2]);
        assert_eq!([g[14], g[15]], [0; 2]);
    }

    #[test]
    fn a_oitava_linha_desce_abaixo_da_linha_de_base() {
        let g = converter("00000 00000 00000 00000 00000 00000 00000 01110");
        assert!(g[..14].iter().all(|linha| *linha == 0));
        assert_eq!([g[14], g[15]], [0b0011_1100; 2]);
        // O `g` não pode se confundir com o `9`: começa mais baixo e termina mais baixo.
        assert_eq!(glifo('g')[0], 0);
        assert_ne!(glifo('9')[0], 0);
        assert_ne!(glifo('g')[15], 0);
        assert_eq!(glifo('9')[15], 0);
    }

    #[test]
    fn fora_da_faixa_vira_interrogacao() {
        assert_eq!(glifo('é'), glifo('?'));
        assert_eq!(glifo('\n'), glifo('?'));
        assert_eq!(glifo('\u{7f}'), glifo('?'));
    }
}
