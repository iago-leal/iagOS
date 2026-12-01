//! Entrega o roteiro de ligação ao ligador quando o núcleo é compilado para a máquina real.

use std::env;

fn main() {
    println!("cargo:rerun-if-changed=ligacao.ld");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("none") {
        let pasta = env::var("CARGO_MANIFEST_DIR").expect("o cargo informa a pasta do pacote");
        println!("cargo:rustc-link-arg-bin=nucleo=-T{pasta}/ligacao.ld");
    }
}
