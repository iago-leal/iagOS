//! JSON mínimo da bancada: só o que o monitor do QEMU e o `veredito.json` pedem.

/// Um texto como literal de JSON, com as aspas.
pub fn texto(valor: &str) -> String {
    let mut saida = String::with_capacity(valor.len() + 2);
    saida.push('"');
    for caractere in valor.chars() {
        match caractere {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

/// Um texto opcional: o literal, ou `null`.
pub fn texto_ou_nulo(valor: Option<&str>) -> String {
    valor.map_or_else(|| "null".to_string(), texto)
}

/// Um inteiro opcional: o número, ou `null`.
pub fn inteiro_ou_nulo(valor: Option<u64>) -> String {
    valor.map_or_else(|| "null".to_string(), |numero| numero.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn texto_simples_ganha_aspas() {
        assert_eq!(texto("panico"), "\"panico\"");
        assert_eq!(texto("Área de trabalho"), "\"Área de trabalho\"");
    }

    #[test]
    fn aspas_barras_e_controles_sao_escapados() {
        assert_eq!(texto("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(texto("linha\n\tfim\r"), "\"linha\\n\\tfim\\r\"");
        assert_eq!(texto("\u{1b}[0m"), "\"\\u001b[0m\"");
    }

    #[test]
    fn ausente_vira_null() {
        assert_eq!(texto_ou_nulo(None), "null");
        assert_eq!(texto_ou_nulo(Some("x")), "\"x\"");
        assert_eq!(inteiro_ou_nulo(None), "null");
        assert_eq!(inteiro_ou_nulo(Some(3500)), "3500");
    }
}
