//! Fronteira com a biblioteca `png`: o resto da bancada só conhece `Imagem` e `Comparacao`.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// Uma foto da tela, em RGB de 8 bits por canal, linha a linha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imagem {
    pub largura: u32,
    pub altura: u32,
    pub rgb: Vec<u8>,
}

/// Resultado da comparação pixel a pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Comparacao {
    Igual,
    ResolucaoDiferente,
    PixelsDiferentes { quantidade: usize, primeiro: (u32, u32) },
}

/// Lê um arquivo PNG.
pub fn ler(caminho: &Path) -> Result<Imagem, String> {
    let erro = |texto: String| format!("{}: {texto}", caminho.display());
    let arquivo = File::open(caminho).map_err(|e| erro(e.to_string()))?;
    let mut decodificador = png::Decoder::new(BufReader::new(arquivo));
    decodificador.set_transformations(png::Transformations::normalize_to_color8());
    let mut leitor = decodificador.read_info().map_err(|e| erro(e.to_string()))?;
    let tamanho = leitor.output_buffer_size().ok_or_else(|| erro("imagem grande demais".to_string()))?;
    let mut dados = vec![0u8; tamanho];
    let quadro = leitor.next_frame(&mut dados).map_err(|e| erro(e.to_string()))?;
    dados.truncate(quadro.buffer_size());
    let rgb = match quadro.color_type {
        png::ColorType::Rgb => dados,
        png::ColorType::Rgba => dados.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect(),
        png::ColorType::Grayscale => dados.iter().flat_map(|c| [*c, *c, *c]).collect(),
        png::ColorType::GrayscaleAlpha => dados.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0]]).collect(),
        png::ColorType::Indexed => return Err(erro("paleta não convertida".to_string())),
    };
    let imagem = Imagem { largura: quadro.width, altura: quadro.height, rgb };
    if imagem.rgb.len() != imagem.largura as usize * imagem.altura as usize * 3 {
        return Err(erro("tamanho dos dados não bate com a resolução".to_string()));
    }
    Ok(imagem)
}

/// Compara duas imagens pixel a pixel.
pub fn comparar(foto: &Imagem, referencia: &Imagem) -> Comparacao {
    if (foto.largura, foto.altura) != (referencia.largura, referencia.altura) {
        return Comparacao::ResolucaoDiferente;
    }
    let mut quantidade = 0;
    let mut primeiro = None;
    for (indice, (a, b)) in foto.rgb.chunks_exact(3).zip(referencia.rgb.chunks_exact(3)).enumerate() {
        if a != b {
            quantidade += 1;
            primeiro.get_or_insert((indice as u32 % foto.largura, indice as u32 / foto.largura));
        }
    }
    match primeiro {
        None => Comparacao::Igual,
        Some(primeiro) => Comparacao::PixelsDiferentes { quantidade, primeiro },
    }
}

/// Grava um PNG em RGB de 8 bits. Só os testes da bancada gravam imagens.
#[cfg(test)]
pub fn gravar_rgb(caminho: &Path, largura: u32, altura: u32, rgb: &[u8]) {
    let mut codificador = png::Encoder::new(std::io::BufWriter::new(File::create(caminho).unwrap()), largura, altura);
    codificador.set_color(png::ColorType::Rgb);
    codificador.set_depth(png::BitDepth::Eight);
    codificador.write_header().unwrap().write_image_data(rgb).unwrap();
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::BufWriter;
    use std::path::PathBuf;

    fn gravar(caminho: &Path, largura: u32, altura: u32, cor: png::ColorType, dados: &[u8]) {
        let mut codificador = png::Encoder::new(BufWriter::new(File::create(caminho).unwrap()), largura, altura);
        codificador.set_color(cor);
        codificador.set_depth(png::BitDepth::Eight);
        codificador.write_header().unwrap().write_image_data(dados).unwrap();
    }

    /// Arquivo de teste que some junto com a variável; a pasta some com o último deles.
    struct Temporario(PathBuf);

    impl std::ops::Deref for Temporario {
        type Target = Path;

        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Temporario {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
            let _ = self.0.parent().map(std::fs::remove_dir);
        }
    }

    fn temporario(nome: &str) -> Temporario {
        let pasta = std::env::temp_dir().join(format!("iagos-bancada-imagem-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        Temporario(pasta.join(nome))
    }

    fn lisa(largura: u32, altura: u32, cor: [u8; 3]) -> Imagem {
        Imagem { largura, altura, rgb: cor.repeat((largura * altura) as usize) }
    }

    #[test]
    fn le_o_que_foi_gravado() {
        let caminho = temporario("rgb.png");
        let dados = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        gravar(&caminho, 2, 2, png::ColorType::Rgb, &dados);
        assert_eq!(ler(&caminho), Ok(Imagem { largura: 2, altura: 2, rgb: dados.to_vec() }));
    }

    #[test]
    fn outros_formatos_viram_rgb() {
        let caminho = temporario("rgba.png");
        gravar(&caminho, 2, 1, png::ColorType::Rgba, &[1, 2, 3, 255, 4, 5, 6, 0]);
        assert_eq!(ler(&caminho).unwrap().rgb, vec![1, 2, 3, 4, 5, 6]);
        let caminho = temporario("cinza.png");
        gravar(&caminho, 2, 1, png::ColorType::Grayscale, &[7, 9]);
        assert_eq!(ler(&caminho).unwrap().rgb, vec![7, 7, 7, 9, 9, 9]);
    }

    #[test]
    fn arquivo_ruim_vira_erro_com_o_caminho() {
        let caminho = temporario("ruim.png");
        std::fs::write(&*caminho, b"isto nao e um png").unwrap();
        assert!(ler(&caminho).unwrap_err().contains("ruim.png"));
        assert!(ler(&temporario("nao-existe.png")).unwrap_err().contains("nao-existe.png"));
    }

    #[test]
    fn imagens_iguais_sao_iguais() {
        assert_eq!(comparar(&lisa(4, 3, [16, 21, 33]), &lisa(4, 3, [16, 21, 33])), Comparacao::Igual);
    }

    #[test]
    fn um_pixel_diferente_basta() {
        let referencia = lisa(4, 3, [16, 21, 33]);
        let mut foto = referencia.clone();
        foto.rgb[(2 * 4 + 1) * 3 + 2] = 34;
        assert_eq!(comparar(&foto, &referencia), Comparacao::PixelsDiferentes { quantidade: 1, primeiro: (1, 2) });
        assert_eq!(
            comparar(&lisa(4, 3, [17, 21, 33]), &referencia),
            Comparacao::PixelsDiferentes { quantidade: 12, primeiro: (0, 0) }
        );
    }

    #[test]
    fn resolucao_diferente_nao_compara_pixels() {
        // EC-05: mesma quantidade de pixels, outra forma.
        assert_eq!(comparar(&lisa(3, 4, [0, 0, 0]), &lisa(4, 3, [0, 0, 0])), Comparacao::ResolucaoDiferente);
        assert_eq!(comparar(&lisa(1024, 768, [0, 0, 0]), &lisa(1280, 800, [0, 0, 0])), Comparacao::ResolucaoDiferente);
    }
}
