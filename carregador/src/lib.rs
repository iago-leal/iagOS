//! Carregador do iagOS: as partes que não falam com o firmware, e por isso também são
//! compiladas e testadas no computador de desenvolvimento.
//!
//! A conversa com o firmware fica toda em `firmware.rs`, que só existe no binário.

#![cfg_attr(not(test), no_std)]

pub mod caminho;
pub mod elf;
pub mod memoria;
pub mod serial;
pub mod video;
