//! Fotografia da partição EFI e da NVRAM: o que se compara antes e depois de cada gravação.
//!
//! O percurso não segue atalhos. As entradas ficam em ordem de caminho, separadas em «fora» e
//! «dentro» de `EFI/iagOS`, sem diferenciar maiúsculas de minúsculas, como no FAT.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::PASTA_DO_IAGOS;
use crate::sha256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Arquivo,
    Pasta,
    Atalho,
}

impl Tipo {
    fn nome(self) -> &'static str {
        match self {
            Tipo::Arquivo => "arquivo",
            Tipo::Pasta => "pasta",
            Tipo::Atalho => "atalho",
        }
    }
}

/// Um arquivo, pasta ou atalho da partição.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entrada {
    /// Relativo à raiz da partição, com `/`.
    pub caminho: String,
    pub tipo: Tipo,
    /// Em bytes; zero para pasta.
    pub tamanho: u64,
    /// SHA-256 do arquivo, destino do atalho (`-> destino`) ou `-` para pasta.
    pub sha256: String,
}

/// Estado da partição e da NVRAM num instante.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fotografia {
    pub fora: Vec<Entrada>,
    pub dentro: Vec<Entrada>,
    pub nvram: String,
}

/// Uma diferença fora de `EFI/iagOS`, ou na NVRAM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Diferenca {
    Alterado(String),
    Criado(String),
    Apagado(String),
    NvramAlterada,
}

impl Diferenca {
    pub fn texto(&self) -> String {
        match self {
            Diferenca::Alterado(caminho) => format!("alterado: {caminho}"),
            Diferenca::Criado(caminho) => format!("criado: {caminho}"),
            Diferenca::Apagado(caminho) => format!("apagado: {caminho}"),
            Diferenca::NvramAlterada => "NVRAM alterada (saída do efibootmgr -v diferente)".to_string(),
        }
    }
}

/// O caminho está em `EFI/iagOS` (a própria pasta ou algo dentro dela)?
pub fn dentro_da_pasta_do_iagos(caminho: &str) -> bool {
    let caminho = caminho.to_ascii_lowercase();
    let pasta = PASTA_DO_IAGOS.to_ascii_lowercase();
    caminho == pasta || caminho.strip_prefix(&pasta).is_some_and(|resto| resto.starts_with('/'))
}

/// Percorre a partição a partir da raiz, sem seguir atalhos.
pub fn percorrer(raiz: &Path) -> Result<Vec<Entrada>, String> {
    let mut entradas = Vec::new();
    visitar(raiz, "", &mut entradas)?;
    entradas.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(entradas)
}

fn visitar(raiz: &Path, relativo: &str, entradas: &mut Vec<Entrada>) -> Result<(), String> {
    let pasta = super::absoluto(raiz, relativo);
    let lista = fs::read_dir(&pasta).map_err(|erro| format!("{}: {erro}", pasta.display()))?;
    for item in lista {
        let item = item.map_err(|erro| format!("{}: {erro}", pasta.display()))?;
        let nome = item.file_name().to_string_lossy().into_owned();
        let caminho = if relativo.is_empty() { nome } else { format!("{relativo}/{nome}") };
        let absoluto = item.path();
        let dados = fs::symlink_metadata(&absoluto).map_err(|erro| format!("{}: {erro}", absoluto.display()))?;
        if dados.file_type().is_symlink() {
            let destino = fs::read_link(&absoluto).map_err(|erro| format!("{}: {erro}", absoluto.display()))?;
            entradas.push(Entrada {
                caminho,
                tipo: Tipo::Atalho,
                tamanho: 0,
                sha256: format!("-> {}", destino.display()),
            });
        } else if dados.is_dir() {
            entradas.push(Entrada { caminho: caminho.clone(), tipo: Tipo::Pasta, tamanho: 0, sha256: "-".to_string() });
            visitar(raiz, &caminho, entradas)?;
        } else {
            let sha256 = sha256::de_arquivo(&absoluto).map_err(|erro| format!("{}: {erro}", absoluto.display()))?;
            entradas.push(Entrada { caminho, tipo: Tipo::Arquivo, tamanho: dados.len(), sha256 });
        }
    }
    Ok(())
}

/// Fotografa a partição; a NVRAM vem pronta, lida pela máquina.
pub fn tirar(raiz: &Path, nvram: String) -> Result<Fotografia, String> {
    let (dentro, fora) = percorrer(raiz)?.into_iter().partition(|entrada| dentro_da_pasta_do_iagos(&entrada.caminho));
    Ok(Fotografia { fora, dentro, nvram })
}

/// Diferenças fora de `EFI/iagOS` e na NVRAM. O que muda dentro da pasta não conta.
pub fn comparar(antes: &Fotografia, depois: &Fotografia) -> Vec<Diferenca> {
    let indice = |entradas: &[Entrada]| -> BTreeMap<String, Entrada> {
        entradas.iter().map(|entrada| (entrada.caminho.clone(), entrada.clone())).collect()
    };
    let (velho, novo) = (indice(&antes.fora), indice(&depois.fora));
    let mut diferencas = Vec::new();
    for (caminho, entrada) in &velho {
        match novo.get(caminho) {
            None => diferencas.push(Diferenca::Apagado(caminho.clone())),
            Some(outra) if outra != entrada => diferencas.push(Diferenca::Alterado(caminho.clone())),
            Some(_) => {}
        }
    }
    diferencas.extend(novo.keys().filter(|caminho| !velho.contains_key(*caminho)).cloned().map(Diferenca::Criado));
    diferencas.sort_by_key(|diferenca| match diferenca {
        Diferenca::Alterado(caminho) | Diferenca::Criado(caminho) | Diferenca::Apagado(caminho) => caminho.clone(),
        Diferenca::NvramAlterada => String::new(),
    });
    if antes.nvram != depois.nvram {
        diferencas.push(Diferenca::NvramAlterada);
    }
    diferencas
}

/// Uma linha por entrada: tipo, tamanho, SHA-256 e caminho.
pub fn linhas(entradas: &[Entrada]) -> String {
    entradas
        .iter()
        .map(|entrada| {
            let tamanho = if entrada.tipo == Tipo::Pasta { "-".to_string() } else { entrada.tamanho.to_string() };
            format!("{:<8} {:>10}  {:<64}  {}\n", entrada.tipo.nome(), tamanho, entrada.sha256, entrada.caminho)
        })
        .collect()
}

impl Fotografia {
    /// O texto de `antes.txt` e `depois.txt`.
    pub fn texto(&self, ensaio: bool, momento: &str, data: &str, montagem: &Path) -> String {
        let modo = if ensaio { "ENSAIO" } else { "real" };
        let mut texto = format!(
            "# iagOS: fotografia da partição EFI\n# modo: {modo}\n# momento: {momento}\n# data: {data}\n# montagem: {}\n\n",
            montagem.display()
        );
        texto.push_str(&format!("[fora de {PASTA_DO_IAGOS}]\n"));
        texto.push_str(&linhas(&self.fora));
        texto.push_str(&format!("\n[{PASTA_DO_IAGOS}]\n"));
        texto.push_str(&linhas(&self.dentro));
        texto.push_str("\n[nvram]\n");
        texto.push_str(&self.nvram);
        if !self.nvram.ends_with('\n') {
            texto.push('\n');
        }
        texto
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::vaio::apoio::Pasta;

    #[test]
    fn separa_a_pasta_do_iagos_sem_diferenciar_maiusculas() {
        assert!(dentro_da_pasta_do_iagos("EFI/iagOS"));
        assert!(dentro_da_pasta_do_iagos("EFI/iagOS/iagos.efi"));
        assert!(dentro_da_pasta_do_iagos("efi/IAGOS/nucleo.elf"));
        assert!(!dentro_da_pasta_do_iagos("EFI/iagOS2/x"));
        assert!(!dentro_da_pasta_do_iagos("EFI/ubuntu/grubx64.efi"));
        assert!(!dentro_da_pasta_do_iagos("EFI"));
    }

    #[test]
    fn percorre_em_ordem_com_hash_e_sem_seguir_atalho() {
        let pasta = Pasta::de_ensaio("fotografia-percurso");
        std::os::unix::fs::symlink("/boot/efi", pasta.caminho().join("EFI/atalho")).unwrap();
        let entradas = percorrer(pasta.caminho()).unwrap();
        let caminhos: Vec<&str> = entradas.iter().map(|entrada| entrada.caminho.as_str()).collect();
        let mut ordenados = caminhos.clone();
        ordenados.sort();
        assert_eq!(caminhos, ordenados);
        let grub = entradas.iter().find(|entrada| entrada.caminho == "EFI/ubuntu/grub.cfg").unwrap();
        assert_eq!(grub.tipo, Tipo::Arquivo);
        assert_eq!(grub.sha256, sha256::hex(&sha256::de_bytes(&fs::read(pasta.caminho().join("EFI/ubuntu/grub.cfg")).unwrap())));
        let atalho = entradas.iter().find(|entrada| entrada.caminho == "EFI/atalho").unwrap();
        assert_eq!((atalho.tipo, atalho.sha256.as_str()), (Tipo::Atalho, "-> /boot/efi"));
        assert!(entradas.iter().all(|entrada| !entrada.caminho.starts_with("EFI/atalho/")));
    }

    #[test]
    fn acusa_cada_tipo_de_diferenca() {
        let pasta = Pasta::de_ensaio("fotografia-diferencas");
        let raiz = pasta.caminho();
        let antes = tirar(raiz, "BootOrder: 0000\n".into()).unwrap();
        assert!(comparar(&antes, &tirar(raiz, "BootOrder: 0000\n".into()).unwrap()).is_empty());

        fs::write(raiz.join("EFI/ubuntu/grub.cfg"), "alterado").unwrap();
        fs::write(raiz.join("EFI/ubuntu/novo.txt"), "novo").unwrap();
        fs::remove_file(raiz.join("EFI/BOOT/fbx64.efi")).unwrap();
        fs::create_dir(raiz.join("EFI/iagOS")).unwrap();
        fs::write(raiz.join("EFI/iagOS/iagos.efi"), "dentro não conta").unwrap();
        let depois = tirar(raiz, "BootOrder: 2001,0000\n".into()).unwrap();

        assert_eq!(depois.dentro.len(), 2);
        assert_eq!(
            comparar(&antes, &depois),
            vec![
                Diferenca::Apagado("EFI/BOOT/fbx64.efi".into()),
                Diferenca::Alterado("EFI/ubuntu/grub.cfg".into()),
                Diferenca::Criado("EFI/ubuntu/novo.txt".into()),
                Diferenca::NvramAlterada,
            ]
        );
    }

    #[test]
    fn texto_tem_cabecalho_secoes_e_nvram() {
        let pasta = Pasta::de_ensaio("fotografia-texto");
        let foto = tirar(pasta.caminho(), "BootCurrent: 0000".into()).unwrap();
        let texto = foto.texto(true, "antes", "2026-11-30T23-10-00Z", pasta.caminho());
        assert!(texto.starts_with("# iagOS: fotografia da partição EFI\n# modo: ENSAIO\n# momento: antes\n"));
        for secao in ["[fora de EFI/iagOS]", "[EFI/iagOS]", "[nvram]\nBootCurrent: 0000\n"] {
            assert!(texto.contains(secao), "{secao}");
        }
        assert!(texto.contains("pasta             -  -"));
        assert!(texto.contains("EFI/ubuntu/grubx64.efi"));
    }
}
