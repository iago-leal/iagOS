//! Núcleo mínimo do iagOS: as partes que não dependem de estar na máquina real, e por isso
//! também são compiladas e testadas no computador de desenvolvimento.

#![cfg_attr(not(test), no_std)]

pub mod fonte;
pub mod inicio;
pub mod serial;
pub mod tela;
pub mod texto;
