//! O quadro de vídeo, do jeito que o firmware o entrega, para o formato da passagem.

use passagem::{FormatoDePixel, QuadroDeVideo};

/// Cor de fundo do iagOS, em vermelho, verde e azul. É a mesma do núcleo, repetida aqui
/// porque o carregador não depende dele.
pub const FUNDO: (u8, u8, u8) = (0x10, 0x15, 0x21);

/// Formato de pixel informado pelo firmware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatoDoFirmware {
    /// Vermelho, verde, azul e um byte reservado.
    Rgb,
    /// Azul, verde, vermelho e um byte reservado.
    Bgr,
    /// Máscara de bits própria ou tela sem acesso direto.
    Outro,
}

/// O que o módulo de fronteira descobre sobre a tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoDoFirmware {
    /// Endereço do primeiro pixel.
    pub endereco: u64,
    /// Pixels visíveis por linha.
    pub largura: u32,
    /// Linhas visíveis.
    pub altura: u32,
    /// Pixels por linha na memória, contando os não visíveis.
    pub passo: u32,
    /// Formato de cada pixel.
    pub formato: FormatoDoFirmware,
}

/// Monta o quadro de vídeo da passagem. Devolve `None` se o formato não for um dos dois
/// que o iagOS desenha.
pub const fn quadro(video: &VideoDoFirmware) -> Option<QuadroDeVideo> {
    let formato = match video.formato {
        FormatoDoFirmware::Rgb => FormatoDePixel::Rgb8,
        FormatoDoFirmware::Bgr => FormatoDePixel::Bgr8,
        FormatoDoFirmware::Outro => return None,
    };
    Some(QuadroDeVideo {
        endereco: video.endereco,
        largura: video.largura,
        altura: video.altura,
        passo: video.passo,
        formato: formato as u32,
    })
}

/// Pinta a tela inteira com a cor de fundo: o sinal de vida que aparece também na máquina
/// sem porta serial. Quadro de formato desconhecido ou incoerente não é tocado.
///
/// # Safety
///
/// O quadro precisa descrever memória de vídeo gravável, com `passo * altura` pixels.
pub unsafe fn pintar_fundo(quadro: &QuadroDeVideo) {
    let (r, g, b) = (FUNDO.0 as u32, FUNDO.1 as u32, FUNDO.2 as u32);
    let pixel = match quadro.formato() {
        Some(FormatoDePixel::Rgb8) => r | g << 8 | b << 16,
        Some(FormatoDePixel::Bgr8) => b | g << 8 | r << 16,
        None => return,
    };
    if quadro.endereco == 0 || quadro.passo < quadro.largura {
        return;
    }
    let base = quadro.endereco as *mut u32;
    for linha in 0..quadro.altura as usize {
        for coluna in 0..quadro.largura as usize {
            unsafe { base.add(linha * quadro.passo as usize + coluna).write_volatile(pixel) };
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::vec;

    fn video(formato: FormatoDoFirmware) -> VideoDoFirmware {
        VideoDoFirmware { endereco: 0x8000_0000, largura: 1280, altura: 800, passo: 1280, formato }
    }

    #[test]
    fn formatos_aceitos_viram_o_quadro_da_passagem() {
        let quadro_rgb = quadro(&video(FormatoDoFirmware::Rgb)).unwrap();
        assert_eq!(quadro_rgb.formato(), Some(FormatoDePixel::Rgb8));
        let quadro_bgr = quadro(&video(FormatoDoFirmware::Bgr)).unwrap();
        assert_eq!(quadro_bgr.formato(), Some(FormatoDePixel::Bgr8));
        assert_eq!(
            (quadro_bgr.endereco, quadro_bgr.largura, quadro_bgr.altura, quadro_bgr.passo),
            (0x8000_0000, 1280, 800, 1280)
        );
    }

    #[test]
    fn outro_formato_e_recusado() {
        assert!(quadro(&video(FormatoDoFirmware::Outro)).is_none());
    }

    #[test]
    fn fundo_respeita_o_formato_e_o_passo() {
        for (formato, esperado) in [(FormatoDoFirmware::Rgb, 0x0021_1510), (FormatoDoFirmware::Bgr, 0x0010_1521)] {
            let mut pixels = vec![0xDEAD_BEEFu32; 6 * 3];
            let video =
                VideoDoFirmware { endereco: pixels.as_mut_ptr() as u64, largura: 4, altura: 3, passo: 6, formato };
            unsafe { pintar_fundo(&quadro(&video).unwrap()) };
            for (indice, &pixel) in pixels.iter().enumerate() {
                assert_eq!(pixel, if indice % 6 < 4 { esperado } else { 0xDEAD_BEEF });
            }
        }
    }

    #[test]
    fn quadro_incoerente_nao_e_tocado() {
        let mut pixels = vec![0xDEAD_BEEFu32; 16];
        let mut quadro = quadro(&VideoDoFirmware {
            endereco: pixels.as_mut_ptr() as u64,
            largura: 4,
            altura: 4,
            passo: 2,
            formato: FormatoDoFirmware::Rgb,
        })
        .unwrap();
        unsafe { pintar_fundo(&quadro) };
        quadro.passo = 4;
        quadro.formato = 0;
        unsafe { pintar_fundo(&quadro) };
        assert!(pixels.iter().all(|&pixel| pixel == 0xDEAD_BEEF));
    }
}
