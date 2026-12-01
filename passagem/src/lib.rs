//! Passagem de boot: o contrato entre o carregador e o núcleo do iagOS.
//!
//! O carregador preenche uma [`PassagemDeBoot`] antes de saltar para o núcleo e entrega o
//! endereço dela no primeiro argumento da entrada. O núcleo valida a assinatura, a versão e o
//! tamanho antes de ler qualquer outro campo.
//!
//! Todos os campos têm largura fixa e as estruturas são `repr(C)`: o layout não depende do
//! compilador nem do alvo. Os tipos enumerados viajam como `u32` cru, porque o valor vem de
//! outro programa e precisa ser conferido antes de virar `enum`.

#![no_std]

use core::mem::size_of;

/// Assinatura fixa no início da passagem.
pub const ASSINATURA: [u8; 8] = *b"IAGOSBOO";

/// Versão do contrato. Muda sempre que o layout ou o significado de um campo mudar.
pub const VERSAO: u32 = 1;

/// Motivo de falha que o núcleo emite quando a passagem não confere.
pub const MOTIVO_PASSAGEM_INVALIDA: &str = "passagem-invalida";

/// Formato de pixel do quadro de vídeo, sempre com 32 bits por pixel.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatoDePixel {
    /// Bytes na memória: vermelho, verde, azul, reservado.
    Rgb8 = 1,
    /// Bytes na memória: azul, verde, vermelho, reservado.
    Bgr8 = 2,
}

impl FormatoDePixel {
    pub const fn de_u32(valor: u32) -> Option<Self> {
        match valor {
            1 => Some(Self::Rgb8),
            2 => Some(Self::Bgr8),
            _ => None,
        }
    }

    pub const fn nome(self) -> &'static str {
        match self {
            Self::Rgb8 => "Rgb8",
            Self::Bgr8 => "Bgr8",
        }
    }
}

/// Tipo de uma região do mapa de memória, na visão do iagOS.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoDeRegiao {
    /// Memória comum, sem dono.
    Livre = 1,
    /// Memória que o iagOS não deve tocar.
    Reservada = 2,
    /// Memória do processo de boot: a passagem, o mapa e o que o firmware deixou em uso até
    /// o núcleo assumir (tabelas de páginas, por exemplo).
    Carregador = 3,
    /// Imagem do núcleo.
    Nucleo = 4,
    /// Pilha inicial do núcleo.
    PilhaNucleo = 5,
    /// Serviços do firmware que continuam valendo depois do boot.
    Firmware = 6,
    /// Tabelas ACPI e memória não volátil da ACPI.
    Acpi = 7,
    /// Memória que o firmware declarou com defeito.
    Defeituosa = 8,
}

impl TipoDeRegiao {
    /// Todos os tipos, na ordem dos valores.
    pub const TODOS: [Self; 8] = [
        Self::Livre,
        Self::Reservada,
        Self::Carregador,
        Self::Nucleo,
        Self::PilhaNucleo,
        Self::Firmware,
        Self::Acpi,
        Self::Defeituosa,
    ];

    pub const fn de_u32(valor: u32) -> Option<Self> {
        match valor {
            1 => Some(Self::Livre),
            2 => Some(Self::Reservada),
            3 => Some(Self::Carregador),
            4 => Some(Self::Nucleo),
            5 => Some(Self::PilhaNucleo),
            6 => Some(Self::Firmware),
            7 => Some(Self::Acpi),
            8 => Some(Self::Defeituosa),
            _ => None,
        }
    }
}

/// Quadro de vídeo linear entregue pelo firmware.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuadroDeVideo {
    /// Endereço físico do primeiro pixel.
    pub endereco: u64,
    /// Largura visível, em pixels.
    pub largura: u32,
    /// Altura visível, em pixels.
    pub altura: u32,
    /// Pixels por linha na memória (maior ou igual à largura).
    pub passo: u32,
    /// Valor de [`FormatoDePixel`].
    pub formato: u32,
}

impl QuadroDeVideo {
    pub const fn formato(&self) -> Option<FormatoDePixel> {
        FormatoDePixel::de_u32(self.formato)
    }
}

/// Uma região contígua do mapa de memória.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegiaoDeMemoria {
    /// Endereço físico inicial.
    pub inicio: u64,
    /// Tamanho em bytes.
    pub tamanho: u64,
    /// Valor de [`TipoDeRegiao`].
    pub tipo: u32,
    /// Sempre zero.
    pub reservado: u32,
}

impl RegiaoDeMemoria {
    pub const VAZIA: Self = Self { inicio: 0, tamanho: 0, tipo: 0, reservado: 0 };

    pub const fn nova(inicio: u64, tamanho: u64, tipo: TipoDeRegiao) -> Self {
        Self { inicio, tamanho, tipo: tipo as u32, reservado: 0 }
    }

    pub const fn tipo(&self) -> Option<TipoDeRegiao> {
        TipoDeRegiao::de_u32(self.tipo)
    }

    /// Primeiro endereço depois da região.
    pub const fn fim(&self) -> u64 {
        self.inicio.saturating_add(self.tamanho)
    }

    pub const fn contem(&self, endereco: u64) -> bool {
        endereco >= self.inicio && endereco < self.fim()
    }
}

/// O que o carregador entrega ao núcleo.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassagemDeBoot {
    /// Sempre [`ASSINATURA`].
    pub assinatura: [u8; 8],
    /// Sempre [`VERSAO`].
    pub versao: u32,
    /// `size_of::<PassagemDeBoot>()`, em bytes.
    pub tamanho: u32,
    pub video: QuadroDeVideo,
    /// Endereço físico da primeira [`RegiaoDeMemoria`].
    pub memoria_regioes: u64,
    /// Número de regiões.
    pub memoria_quantidade: u64,
    /// Endereço físico mais baixo da pilha do núcleo.
    pub pilha_inicio: u64,
    /// Tamanho da pilha, em bytes.
    pub pilha_tamanho: u64,
}

/// Por que uma passagem foi recusada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroDePassagem {
    /// O ponteiro recebido é nulo.
    Nula,
    /// Os oito primeiros bytes não são a assinatura.
    Assinatura,
    /// A versão recebida, diferente da que este código conhece.
    Versao(u32),
    /// O tamanho recebido, diferente do tamanho da estrutura.
    Tamanho(u32),
}

impl PassagemDeBoot {
    /// Tamanho da estrutura, o valor esperado no campo `tamanho`.
    pub const TAMANHO: u32 = size_of::<Self>() as u32;

    /// Monta uma passagem com assinatura, versão e tamanho corretos.
    pub const fn nova(
        video: QuadroDeVideo,
        memoria_regioes: u64,
        memoria_quantidade: u64,
        pilha_inicio: u64,
        pilha_tamanho: u64,
    ) -> Self {
        Self {
            assinatura: ASSINATURA,
            versao: VERSAO,
            tamanho: Self::TAMANHO,
            video,
            memoria_regioes,
            memoria_quantidade,
            pilha_inicio,
            pilha_tamanho,
        }
    }

    /// Confere assinatura, versão e tamanho, nessa ordem.
    pub const fn validar(&self) -> Result<(), ErroDePassagem> {
        let mut i = 0;
        while i < ASSINATURA.len() {
            if self.assinatura[i] != ASSINATURA[i] {
                return Err(ErroDePassagem::Assinatura);
            }
            i += 1;
        }
        if self.versao != VERSAO {
            return Err(ErroDePassagem::Versao(self.versao));
        }
        if self.tamanho != Self::TAMANHO {
            return Err(ErroDePassagem::Tamanho(self.tamanho));
        }
        Ok(())
    }

    /// Valida a passagem que está no endereço recebido e devolve uma referência a ela.
    ///
    /// # Safety
    ///
    /// Se não for nulo, `ponteiro` precisa apontar para memória legível, alinhada e com ao
    /// menos `size_of::<PassagemDeBoot>()` bytes, que não mude enquanto a referência viver.
    pub unsafe fn de_ponteiro<'a>(ponteiro: *const Self) -> Result<&'a Self, ErroDePassagem> {
        if ponteiro.is_null() {
            return Err(ErroDePassagem::Nula);
        }
        let passagem = unsafe { &*ponteiro };
        passagem.validar()?;
        Ok(passagem)
    }

    /// As regiões do mapa de memória.
    ///
    /// # Safety
    ///
    /// `memoria_regioes` e `memoria_quantidade` precisam descrever uma lista legível de
    /// [`RegiaoDeMemoria`], que não mude enquanto a fatia viver.
    pub unsafe fn regioes(&self) -> &[RegiaoDeMemoria] {
        if self.memoria_regioes == 0 || self.memoria_quantidade == 0 {
            return &[];
        }
        unsafe {
            core::slice::from_raw_parts(
                self.memoria_regioes as *const RegiaoDeMemoria,
                self.memoria_quantidade as usize,
            )
        }
    }

    /// Primeiro endereço depois da pilha: o valor inicial do ponteiro de pilha.
    pub const fn pilha_topo(&self) -> u64 {
        self.pilha_inicio.saturating_add(self.pilha_tamanho)
    }

    /// Diz se um ponteiro de pilha está na faixa reservada. O topo conta, porque a pilha
    /// cresce para baixo a partir dele.
    pub const fn pilha_contem(&self, ponteiro_de_pilha: u64) -> bool {
        ponteiro_de_pilha > self.pilha_inicio && ponteiro_de_pilha <= self.pilha_topo()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use core::mem::{align_of, offset_of};

    const VIDEO: QuadroDeVideo = QuadroDeVideo {
        endereco: 0x8000_0000,
        largura: 1280,
        altura: 800,
        passo: 1280,
        formato: FormatoDePixel::Bgr8 as u32,
    };

    fn passagem() -> PassagemDeBoot {
        PassagemDeBoot::nova(VIDEO, 0x1000, 3, 0x9000, 0x1_0000)
    }

    #[test]
    fn tamanhos_das_estruturas() {
        assert_eq!(size_of::<QuadroDeVideo>(), 24);
        assert_eq!(size_of::<RegiaoDeMemoria>(), 24);
        assert_eq!(size_of::<PassagemDeBoot>(), 72);
        assert_eq!(align_of::<PassagemDeBoot>(), 8);
        assert!(size_of::<PassagemDeBoot>() <= 4096);
    }

    #[test]
    fn posicoes_dos_campos() {
        assert_eq!(offset_of!(PassagemDeBoot, assinatura), 0);
        assert_eq!(offset_of!(PassagemDeBoot, versao), 8);
        assert_eq!(offset_of!(PassagemDeBoot, tamanho), 12);
        assert_eq!(offset_of!(PassagemDeBoot, video), 16);
        assert_eq!(offset_of!(PassagemDeBoot, memoria_regioes), 40);
        assert_eq!(offset_of!(PassagemDeBoot, memoria_quantidade), 48);
        assert_eq!(offset_of!(PassagemDeBoot, pilha_inicio), 56);
        assert_eq!(offset_of!(PassagemDeBoot, pilha_tamanho), 64);

        assert_eq!(offset_of!(QuadroDeVideo, endereco), 0);
        assert_eq!(offset_of!(QuadroDeVideo, largura), 8);
        assert_eq!(offset_of!(QuadroDeVideo, altura), 12);
        assert_eq!(offset_of!(QuadroDeVideo, passo), 16);
        assert_eq!(offset_of!(QuadroDeVideo, formato), 20);

        assert_eq!(offset_of!(RegiaoDeMemoria, inicio), 0);
        assert_eq!(offset_of!(RegiaoDeMemoria, tamanho), 8);
        assert_eq!(offset_of!(RegiaoDeMemoria, tipo), 16);
        assert_eq!(offset_of!(RegiaoDeMemoria, reservado), 20);
    }

    #[test]
    fn construtor_preenche_o_cabecalho() {
        let p = passagem();
        assert_eq!(&p.assinatura, b"IAGOSBOO");
        assert_eq!(p.versao, 1);
        assert_eq!(p.tamanho as usize, size_of::<PassagemDeBoot>());
        assert_eq!(p.validar(), Ok(()));
    }

    #[test]
    fn assinatura_errada() {
        let mut p = passagem();
        p.assinatura[7] = b'X';
        assert_eq!(p.validar(), Err(ErroDePassagem::Assinatura));
    }

    #[test]
    fn versao_errada_devolve_a_versao_recebida() {
        let mut p = passagem();
        p.versao = 7;
        assert_eq!(p.validar(), Err(ErroDePassagem::Versao(7)));
    }

    #[test]
    fn tamanho_errado_devolve_o_tamanho_recebido() {
        let mut p = passagem();
        p.tamanho = 56;
        assert_eq!(p.validar(), Err(ErroDePassagem::Tamanho(56)));
    }

    #[test]
    fn a_assinatura_e_conferida_antes_da_versao() {
        let mut p = passagem();
        p.assinatura = [0; 8];
        p.versao = 9;
        p.tamanho = 1;
        assert_eq!(p.validar(), Err(ErroDePassagem::Assinatura));
    }

    #[test]
    fn ponteiro_nulo_e_ponteiro_valido() {
        assert_eq!(
            unsafe { PassagemDeBoot::de_ponteiro(core::ptr::null()) },
            Err(ErroDePassagem::Nula)
        );
        let p = passagem();
        assert_eq!(unsafe { PassagemDeBoot::de_ponteiro(&p) }, Ok(&p));
    }

    #[test]
    fn regioes_a_partir_do_endereco() {
        let lista = [
            RegiaoDeMemoria::nova(0, 0x1000, TipoDeRegiao::Reservada),
            RegiaoDeMemoria::nova(0x1000, 0x9000, TipoDeRegiao::Livre),
        ];
        let p = PassagemDeBoot::nova(VIDEO, lista.as_ptr() as u64, 2, 0, 0);
        assert_eq!(unsafe { p.regioes() }, &lista);
        let vazia = PassagemDeBoot::nova(VIDEO, 0, 0, 0, 0);
        assert!(unsafe { vazia.regioes() }.is_empty());
    }

    #[test]
    fn faixa_da_pilha() {
        let p = passagem();
        assert_eq!(p.pilha_topo(), 0x1_9000);
        assert!(p.pilha_contem(0x1_9000));
        assert!(p.pilha_contem(0x9008));
        assert!(!p.pilha_contem(0x9000));
        assert!(!p.pilha_contem(0x1_9008));
    }

    #[test]
    fn tipos_vao_e_voltam_pelo_u32() {
        for (indice, tipo) in TipoDeRegiao::TODOS.iter().enumerate() {
            assert_eq!(*tipo as u32, indice as u32 + 1);
            assert_eq!(TipoDeRegiao::de_u32(*tipo as u32), Some(*tipo));
        }
        assert_eq!(TipoDeRegiao::de_u32(0), None);
        assert_eq!(TipoDeRegiao::de_u32(9), None);
        assert_eq!(FormatoDePixel::de_u32(1), Some(FormatoDePixel::Rgb8));
        assert_eq!(FormatoDePixel::de_u32(2), Some(FormatoDePixel::Bgr8));
        assert_eq!(FormatoDePixel::de_u32(0), None);
        assert_eq!(FormatoDePixel::de_u32(3), None);
        assert_eq!(VIDEO.formato(), Some(FormatoDePixel::Bgr8));
    }

    #[test]
    fn regiao_sabe_o_proprio_fim() {
        let r = RegiaoDeMemoria::nova(0x1000, 0x2000, TipoDeRegiao::Livre);
        assert_eq!(r.fim(), 0x3000);
        assert!(r.contem(0x1000));
        assert!(r.contem(0x2fff));
        assert!(!r.contem(0x3000));
        assert_eq!(r.tipo(), Some(TipoDeRegiao::Livre));
        assert_eq!(RegiaoDeMemoria::VAZIA.tipo(), None);
    }
}
