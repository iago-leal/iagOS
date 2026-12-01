//! SHA-256 (FIPS 180-4), escrito aqui para não trazer biblioteca nova (decisão 0009).
//!
//! Serve à instalação no Vaio: a impressão digital de cada arquivo da partição EFI.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Constantes de rodada: os 32 primeiros bits das partes fracionárias das raízes cúbicas dos
/// 64 primeiros primos.
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
    0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
    0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
    0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

/// Estado inicial: os 32 primeiros bits das partes fracionárias das raízes quadradas dos 8
/// primeiros primos.
const INICIAL: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];

/// Tamanho do bloco de leitura de arquivo.
const LEITURA: usize = 64 * 1024;

/// Cálculo incremental: alimenta-se com `atualizar` e encerra-se com `finalizar`.
pub struct Sha256 {
    estado: [u32; 8],
    bloco: [u8; 64],
    no_bloco: usize,
    total: u64,
}

impl Sha256 {
    pub fn novo() -> Sha256 {
        Sha256 { estado: INICIAL, bloco: [0; 64], no_bloco: 0, total: 0 }
    }

    pub fn atualizar(&mut self, mut dados: &[u8]) {
        self.total = self.total.wrapping_add(dados.len() as u64);
        while !dados.is_empty() {
            let cabe = (64 - self.no_bloco).min(dados.len());
            self.bloco[self.no_bloco..self.no_bloco + cabe].copy_from_slice(&dados[..cabe]);
            self.no_bloco += cabe;
            dados = &dados[cabe..];
            if self.no_bloco == 64 {
                comprimir(&mut self.estado, &self.bloco);
                self.no_bloco = 0;
            }
        }
    }

    pub fn finalizar(mut self) -> [u8; 32] {
        let bits = self.total.wrapping_mul(8);
        self.bloco[self.no_bloco] = 0x80;
        self.bloco[self.no_bloco + 1..].fill(0);
        if self.no_bloco >= 56 {
            comprimir(&mut self.estado, &self.bloco);
            self.bloco.fill(0);
        }
        self.bloco[56..].copy_from_slice(&bits.to_be_bytes());
        comprimir(&mut self.estado, &self.bloco);
        let mut saida = [0u8; 32];
        for (pedaco, palavra) in saida.chunks_exact_mut(4).zip(self.estado) {
            pedaco.copy_from_slice(&palavra.to_be_bytes());
        }
        saida
    }
}

fn comprimir(estado: &mut [u32; 8], bloco: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (i, pedaco) in bloco.chunks_exact(4).enumerate() {
        w[i] = u32::from_be_bytes([pedaco[0], pedaco[1], pedaco[2], pedaco[3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *estado;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let escolha = (e & f) ^ (!e & g);
        let t1 = h.wrapping_add(s1).wrapping_add(escolha).wrapping_add(K[i]).wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maioria = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(maioria);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    for (valor, novo) in estado.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *valor = valor.wrapping_add(novo);
    }
}

/// Hash de bytes em memória (hoje só os testes precisam dele).
#[cfg(test)]
pub fn de_bytes(dados: &[u8]) -> [u8; 32] {
    let mut calculo = Sha256::novo();
    calculo.atualizar(dados);
    calculo.finalizar()
}

/// Hash em hexadecimal minúsculo, como o do `sha256sum`.
pub fn hex(hash: &[u8; 32]) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Hash de um arquivo, em hexadecimal, lido em blocos.
pub fn de_arquivo(caminho: &Path) -> io::Result<String> {
    let mut arquivo = File::open(caminho)?;
    let mut calculo = Sha256::novo();
    let mut bloco = vec![0u8; LEITURA];
    loop {
        let lido = arquivo.read(&mut bloco)?;
        if lido == 0 {
            return Ok(hex(&calculo.finalizar()));
        }
        calculo.atualizar(&bloco[..lido]);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::process::Command;

    fn de_texto(texto: &[u8]) -> String {
        hex(&de_bytes(texto))
    }

    #[test]
    fn vetores_do_padrao() {
        assert_eq!(de_texto(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(de_texto(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            de_texto(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn um_milhao_de_a_em_pedacos_desiguais() {
        let dados = vec![b'a'; 1_000_000];
        let mut calculo = Sha256::novo();
        for pedaco in dados.chunks(997) {
            calculo.atualizar(pedaco);
        }
        assert_eq!(hex(&calculo.finalizar()), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    #[test]
    fn bordas_do_preenchimento() {
        // 55, 56 e 64 bytes: o comprimento cabe ou não no último bloco.
        for tamanho in [55usize, 56, 63, 64, 65, 119, 120] {
            let dados = vec![0x5au8; tamanho];
            let mut inteiro = Sha256::novo();
            inteiro.atualizar(&dados);
            let mut aos_poucos = Sha256::novo();
            for byte in &dados {
                aos_poucos.atualizar(std::slice::from_ref(byte));
            }
            assert_eq!(inteiro.finalizar(), aos_poucos.finalizar(), "tamanho {tamanho}");
        }
    }

    #[test]
    fn arquivo_confere_com_o_sha256sum() {
        let pasta = std::env::temp_dir().join(format!("iagos-bancada-sha256-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("dados.bin");
        let dados: Vec<u8> = (0..200_003u32).map(|i| (i * 31 % 251) as u8).collect();
        std::fs::write(&arquivo, &dados).unwrap();

        let nosso = de_arquivo(&arquivo).unwrap();
        assert_eq!(nosso, hex(&de_bytes(&dados)));
        if let Ok(saida) = Command::new("sha256sum").arg(&arquivo).output() {
            let texto = String::from_utf8_lossy(&saida.stdout);
            assert_eq!(texto.split_whitespace().next(), Some(nosso.as_str()));
        }
        std::fs::remove_dir_all(&pasta).unwrap();
    }
}
