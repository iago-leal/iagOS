//! Porta serial COM1, direto no hardware. O carregador a usa depois de sair dos serviços
//! de boot, quando a saída de texto do firmware deixa de existir.
//!
//! É uma cópia pequena da lógica do núcleo: o carregador não depende dele.

use core::fmt;

const BASE: u16 = 0x3F8;
const PRONTA_PARA_ENVIAR: u8 = 0x20;
const TUDO_ENVIADO: u8 = 0x40;

/// Quantas vezes o carregador pergunta se a porta terminou de enviar o que tinha.
const TENTATIVAS_DE_ESVAZIAR: u32 = 100_000;

/// Quantas vezes o carregador pergunta se a porta aceita um byte antes de desistir dele.
/// Sem esse limite, uma máquina sem porta serial travaria aqui.
const TENTATIVAS_POR_BYTE: u32 = 1000;

/// A porta COM1.
#[derive(Clone, Copy, Debug)]
pub struct Com1;

#[cfg(target_arch = "x86_64")]
impl Com1 {
    fn ler(deslocamento: u16) -> u8 {
        let valor: u8;
        unsafe {
            core::arch::asm!("in al, dx", out("al") valor, in("dx") BASE + deslocamento, options(nomem, nostack, preserves_flags));
        }
        valor
    }

    fn escrever(deslocamento: u16, valor: u8) {
        unsafe {
            core::arch::asm!("out dx, al", in("dx") BASE + deslocamento, in("al") valor, options(nomem, nostack, preserves_flags));
        }
    }

    /// Espera a porta terminar de enviar o que já recebeu, para que uma configuração nova
    /// (a do núcleo, logo depois do salto) não descarte texto no meio do caminho.
    pub fn esvaziar(self) {
        for _ in 0..TENTATIVAS_DE_ESVAZIAR {
            if Self::ler(5) & TUDO_ENVIADO != 0 {
                break;
            }
        }
    }

    /// Configura a porta: 115200 bits por segundo, 8 bits, sem paridade, 1 bit de parada.
    /// Antes, espera sair o texto que o firmware ainda estiver enviando.
    pub fn iniciar(self) {
        self.esvaziar();
        Self::escrever(1, 0x00);
        Self::escrever(3, 0x80);
        Self::escrever(0, 0x01);
        Self::escrever(1, 0x00);
        Self::escrever(3, 0x03);
        Self::escrever(2, 0xC7);
        Self::escrever(4, 0x03);
    }

    /// Envia um texto. Byte que a porta não aceitar a tempo é descartado.
    pub fn texto(self, texto: &str) {
        for byte in texto.bytes() {
            for _ in 0..TENTATIVAS_POR_BYTE {
                if Self::ler(5) & PRONTA_PARA_ENVIAR != 0 {
                    Self::escrever(0, byte);
                    break;
                }
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
impl fmt::Write for Com1 {
    fn write_str(&mut self, texto: &str) -> fmt::Result {
        self.texto(texto);
        Ok(())
    }
}
