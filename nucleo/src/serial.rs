//! Porta serial COM1: o diário do núcleo.
//!
//! A porta é escrita por E/S direta. Quem lê é a bancada, que grava a serial da máquina
//! virtual num arquivo. Em hardware sem a porta, as escritas não chegam a lugar nenhum e o
//! núcleo segue: cada byte tem um limite de tentativas.

use core::fmt;

/// Endereço da COM1.
pub const COM1: u16 = 0x3F8;

/// Quantas vezes o núcleo consulta a porta antes de desistir de um byte.
pub const TENTATIVAS_POR_BYTE: u32 = 1000;

const DADOS: u16 = 0;
const INTERRUPCOES: u16 = 1;
const FILA: u16 = 2;
const LINHA: u16 = 3;
const MODEM: u16 = 4;
const ESTADO: u16 = 5;

/// Bit do registrador de estado que indica espaço para mais um byte.
const PRONTA_PARA_ENVIAR: u8 = 0x20;

/// Acesso às portas de E/S do processador. Existe para o código da serial ser testável fora
/// do núcleo.
pub trait Portas {
    fn ler(&mut self, porta: u16) -> u8;
    fn escrever(&mut self, porta: u16, valor: u8);
}

/// As portas de E/S de verdade.
#[cfg(target_arch = "x86_64")]
pub struct PortasDoProcessador;

#[cfg(target_arch = "x86_64")]
impl Portas for PortasDoProcessador {
    fn ler(&mut self, porta: u16) -> u8 {
        let valor: u8;
        unsafe {
            core::arch::asm!("in al, dx", in("dx") porta, out("al") valor,
                options(nomem, nostack, preserves_flags));
        }
        valor
    }

    fn escrever(&mut self, porta: u16, valor: u8) {
        unsafe {
            core::arch::asm!("out dx, al", in("dx") porta, in("al") valor,
                options(nomem, nostack, preserves_flags));
        }
    }
}

pub struct Serial<P: Portas> {
    portas: P,
    base: u16,
}

impl<P: Portas> Serial<P> {
    pub const fn nova(portas: P, base: u16) -> Self {
        Self { portas, base }
    }

    /// Configura 115200 bauds, 8 bits de dados, sem paridade, 1 bit de parada.
    pub fn iniciar(&mut self) {
        let b = self.base;
        self.portas.escrever(b + INTERRUPCOES, 0x00);
        self.portas.escrever(b + LINHA, 0x80); // abre o divisor
        self.portas.escrever(b + DADOS, 0x01); // divisor 1: 115200 bauds
        self.portas.escrever(b + INTERRUPCOES, 0x00);
        self.portas.escrever(b + LINHA, 0x03); // 8N1, fecha o divisor
        self.portas.escrever(b + FILA, 0xC7);
        self.portas.escrever(b + MODEM, 0x03);
    }

    /// Envia um byte. Se a porta não ficar pronta dentro do limite, o byte é descartado.
    pub fn byte(&mut self, valor: u8) {
        for _ in 0..TENTATIVAS_POR_BYTE {
            if self.portas.ler(self.base + ESTADO) & PRONTA_PARA_ENVIAR != 0 {
                self.portas.escrever(self.base + DADOS, valor);
                return;
            }
        }
    }

    pub fn texto(&mut self, texto: &str) {
        for byte in texto.bytes() {
            self.byte(byte);
        }
    }

    /// Escreve o texto e fecha a linha.
    pub fn linha(&mut self, texto: &str) {
        self.texto(texto);
        self.byte(b'\n');
    }

    pub fn portas(&mut self) -> &mut P {
        &mut self.portas
    }
}

impl<P: Portas> fmt::Write for Serial<P> {
    fn write_str(&mut self, texto: &str) -> fmt::Result {
        self.texto(texto);
        Ok(())
    }
}

/// Porta de mentira para os testes: guarda o que foi enviado.
#[cfg(test)]
pub mod falsa {
    use super::*;
    use std::vec::Vec;

    pub struct PortasFalsas {
        /// Bytes enviados ao registrador de dados depois da configuração.
        pub enviados: Vec<u8>,
        /// Todas as escritas, na ordem: (deslocamento a partir da base, valor).
        pub escritas: Vec<(u16, u8)>,
        /// Quantas consultas ao estado respondem «ocupada» antes de cada «pronta».
        pub ocupada_por: u32,
        pub consultas: u32,
        restantes: u32,
        configurada: bool,
    }

    impl PortasFalsas {
        pub fn novas() -> Self {
            Self::ocupadas_por(0)
        }

        pub fn ocupadas_por(ocupada_por: u32) -> Self {
            Self {
                enviados: Vec::new(),
                escritas: Vec::new(),
                ocupada_por,
                consultas: 0,
                restantes: ocupada_por,
                configurada: false,
            }
        }

        pub fn texto(&self) -> &str {
            core::str::from_utf8(&self.enviados).unwrap()
        }
    }

    impl Portas for PortasFalsas {
        fn ler(&mut self, porta: u16) -> u8 {
            assert_eq!(porta, COM1 + ESTADO);
            self.consultas += 1;
            if self.restantes == 0 {
                self.restantes = self.ocupada_por;
                PRONTA_PARA_ENVIAR
            } else {
                self.restantes -= 1;
                0
            }
        }

        fn escrever(&mut self, porta: u16, valor: u8) {
            let deslocamento = porta - COM1;
            self.escritas.push((deslocamento, valor));
            if deslocamento == MODEM {
                self.configurada = true;
            } else if deslocamento == DADOS && self.configurada {
                self.enviados.push(valor);
            }
        }
    }

    pub fn serial() -> Serial<PortasFalsas> {
        let mut serial = Serial::nova(PortasFalsas::novas(), COM1);
        serial.iniciar();
        serial
    }
}

#[cfg(test)]
mod testes {
    use super::falsa::*;
    use super::*;

    #[test]
    fn configuracao_115200_8n1() {
        let mut serial = serial();
        assert_eq!(
            serial.portas().escritas,
            [(1, 0x00), (3, 0x80), (0, 0x01), (1, 0x00), (3, 0x03), (2, 0xC7), (4, 0x03)]
        );
        assert!(serial.portas().enviados.is_empty());
    }

    #[test]
    fn linha_termina_em_nova_linha() {
        let mut serial = serial();
        serial.linha("IAGOS:NUCLEO:INICIO");
        assert_eq!(serial.portas().texto(), "IAGOS:NUCLEO:INICIO\n");
    }

    #[test]
    fn espera_a_porta_ficar_pronta() {
        let mut serial = Serial::nova(PortasFalsas::ocupadas_por(999), COM1);
        serial.iniciar();
        serial.byte(b'a');
        assert_eq!(serial.portas().enviados, b"a");
        assert_eq!(serial.portas().consultas, 1000);
    }

    #[test]
    fn desiste_do_byte_depois_de_mil_tentativas() {
        let mut serial = Serial::nova(PortasFalsas::ocupadas_por(u32::MAX), COM1);
        serial.iniciar();
        serial.texto("ab");
        assert!(serial.portas().enviados.is_empty());
        assert_eq!(serial.portas().consultas, 2 * TENTATIVAS_POR_BYTE);
    }

    #[test]
    fn aceita_formatacao() {
        use core::fmt::Write;
        let mut serial = serial();
        write!(serial, "{}x{}", 1280, 800).unwrap();
        assert_eq!(serial.portas().texto(), "1280x800");
    }
}
