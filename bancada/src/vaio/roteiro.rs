//! Roteiro do teste do criador no Vaio (RF-08), pelo console do GRUB (premissa P-01).
//!
//! O caminho não grava nada fora de `EFI/iagOS` nem na NVRAM: o GRUB do Ubuntu lança o
//! carregador do iagOS com `chainloader`, digitado no teclado do próprio notebook.

use super::{CARREGADOR, PASTA_DO_IAGOS};

/// Os comandos digitados no console do GRUB.
pub fn comandos_do_grub(uuid: &str) -> [String; 3] {
    [
        format!("search --no-floppy --fs-uuid --set=root {uuid}"),
        format!("chainloader /{PASTA_DO_IAGOS}/{CARREGADOR}"),
        "boot".to_string(),
    ]
}

pub fn texto(uuid: &str, ensaio: bool) -> String {
    let mut texto = String::new();
    if ensaio {
        texto.push_str("ENSAIO: roteiro gerado num ensaio; a partição EFI de verdade não foi tocada.\n\n");
    }
    texto.push_str("ROTEIRO DO TESTE NO VAIO (premissas P-01 e P-02: console do GRUB)\n\n");
    texto.push_str(
        "Antes de começar
  - O notebook precisa estar na tomada: a bateria não segura uma queda de energia.
  - Tenha o celular à mão para fotografar a tela.

Passos
  1. Reinicie o Vaio pelo Ubuntu.
  2. Assim que a tela do fabricante sumir, aperte Esc algumas vezes, até aparecer o menu
     do GRUB (o carregador do Ubuntu).
  3. No menu, aperte a tecla c para abrir o console do GRUB.
  4. Digite as três linhas abaixo, cada uma seguida de Enter:
",
    );
    for comando in comandos_do_grub(uuid) {
        texto.push_str(&format!("       {comando}\n"));
    }
    texto.push_str(
        "  5. Esperado: em poucos segundos, tela escura com o nome «iagOS» no centro.
     Fotografe a tela inteira.
  6. Para voltar ao Ubuntu: segure o botão de energia até o Vaio desligar e ligue de novo.
     O Ubuntu sobe como sempre: a ordem de boot (NVRAM) não foi mexida.
  7. Já no Ubuntu, conte ao agente o que apareceu e entregue a foto (RF-14).

Se algo der errado (fotografe antes de qualquer coisa)
  - «IAGOS:BOOT:FALHA:<motivo>» na tela: o carregador espera 10 s e devolve o controle ao
    GRUB. Digite reboot, ou segure o botão de energia. Motivos mais prováveis:
      nucleo-ausente              o carregador não achou nucleo.elf ao lado dele; pode ser o
                                  chainloader sem o caminho do arquivo
      endereco-do-nucleo-ocupado  o endereço 0x200000 não está livre no firmware do Vaio
                                  (premissa P-03 falsa)
      video-indisponivel          o firmware não entregou saída gráfica
  - O GRUB responde com erro a uma das três linhas (por exemplo «file not found»): fotografe,
    digite reboot e relate.
  - O Esc não abre o GRUB e o Ubuntu sobe direto: a premissa P-02 é falsa; relate.
  - Tela preta sem nada por mais de 1 minuto: segure o botão de energia e relate.

Para desfazer a instalação: cargo bancada vaio remover
",
    );
    texto
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::vaio::UUID_ESPERADO;

    #[test]
    fn traz_os_comandos_da_premissa_e_o_uuid() {
        let texto = texto(UUID_ESPERADO, false);
        assert!(texto.contains("search --no-floppy --fs-uuid --set=root 4599-11D6"));
        assert!(texto.contains("chainloader /EFI/iagOS/iagos.efi"));
        assert!(texto.contains("       boot\n"));
        assert!(texto.contains("Fotografe a tela inteira"));
        assert!(texto.contains("cargo bancada vaio remover"));
        assert!(!texto.contains("ENSAIO"));
        assert!(super::texto(UUID_ESPERADO, true).starts_with("ENSAIO:"));
    }
}
