//! Étape 35 : la section de `MODELE.md` sur le calcul plus léger.
//!
//! `la_section_de_modele_md_dit_les_deux_corrections_leurs_mesures_et_leurs_limites` : `MODELE.md` porte une seule fois le
//! titre de l'étape 35, après celui de l'étape 34 ; la section dit les deux corrections et où elles sont dans le code, que les
//! nombres ne changent pas, les mesures et leur statut, et les limites ; elle nomme les trois fichiers de tests.
//!
//! Aucune fonction de `f64`.

use std::path::Path;

const TITRE: &str = "# Le calcul plus léger (étape 35)";

/// Le texte d'un fichier du dépôt, lu sur le disque.
fn lire_fichier(chemin: &str) -> String {
    let complet = Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin);
    std::fs::read_to_string(&complet).unwrap_or_else(|erreur| panic!("{} : {erreur}", complet.display()))
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
fn la_section_de_modele_md_dit_les_deux_corrections_leurs_mesures_et_leurs_limites() {
    let modele = lire_fichier("MODELE.md");
    let titre_ecrit = format!("\n{TITRE}\n");
    assert_eq!(modele.matches(&titre_ecrit).count(), 1, "le titre de l'étape 35 est écrit une seule fois");
    let debut = modele.find(&titre_ecrit).unwrap_or_else(|| panic!("la section « {TITRE} » manque dans MODELE.md"));
    let etape_34 = modele.find("\n# Le bord du cube est un mur (étape 34)\n").expect("la section de l'étape 34");
    assert!(etape_34 < debut, "la section de l'étape 35 suit celle de l'étape 34");
    let section = &modele[debut + 1..];
    let section = &section[..section.find("\n# ").unwrap_or(section.len())];
    let lignes = section.lines().count();
    assert!(lignes > 30, "la section de l'étape 35 est lue en entier : {lignes} lignes, il en faut plus de 30");
    let section = section.split_whitespace().collect::<Vec<&str>>().join(" ");
    for mot in [
        "aucun nombre ne change, bit pour bit",
        "`MatriceCreuse::depuis_blocs`",
        "`matrice_de_raideur`",
        "`retrancher`",
        "144 termes de chaque poutre",
        "**mesuré**",
        "Edge 159",
        "| 308 Mo, 7,8 s | 179 Mo, 7,6 s | 179 Mo, 4,2 s |",
        "| 299 Mo, 1,8 s | 155 Mo, 1,3 s | 155 Mo, 1,3 s |",
        "`etape_35_assemblage.rs`",
        "`etape_35_memoire.rs`",
        "`etape_35_factorisation.rs`",
        "n'est mesuré que dans Edge",
    ] {
        assert!(section.contains(mot), "la section de l'étape 35 ne dit pas « {mot} » (cherché dans MODELE.md)");
    }
}
