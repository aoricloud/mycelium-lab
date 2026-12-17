//! Étape 32 (marche 5) : la section de `MODELE.md` sur la recherche de variantes de la pièce.

const TITRE: &str = "# La recherche de variantes de la pièce (étape 32, marche 5 de la 3D)";

fn lire(chemin: &str) -> String {
    let complet = format!("{}/{chemin}", env!("CARGO_MANIFEST_DIR"));
    let texte = std::fs::read_to_string(&complet).unwrap_or_else(|e| panic!("{complet} : {e}"));
    assert!(texte.lines().next().is_some(), "{complet} est lu, donc il a des lignes");
    texte
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn la_section_de_modele_md_dit_la_recherche_de_variantes() {
    let modele = lire("MODELE.md");
    let debut = modele.find(&format!("\n{TITRE}\n")).unwrap_or_else(|| panic!("la section « {TITRE} » manque"));
    assert_eq!(modele.matches(&format!("\n{TITRE}\n")).count(), 1, "le titre de l'étape 32 est écrit une seule fois");
    // Elle vient après celle de l'étape 31, qu'elle ne change pas.
    let etape_31 = modele
        .find("\n# La pièce écrasée sur la page (étape 31, marche 4 de la 3D)\n")
        .expect("la section de l'étape 31");
    assert!(etape_31 < debut, "la section de l'étape 32 suit celle de l'étape 31");
    let section = &modele[debut + 1..];
    let section = &section[..section.find("\n# ").unwrap_or(section.len())];
    assert!(section.lines().count() > 30, "la section est lue en entier : {} lignes", section.lines().count());
    for mot in [
        "variante",
        "colonie-piece",
        "choix",
        "mesuré",
        "ne prédit pas",
        "chimiotropisme",
        "Mann",
        "Tukey",
        "pile ou face",
        "references/recherche-piece.txt",
        "recherche_piece",
        "2026",
        "101 à 140",
    ] {
        assert!(section.contains(mot), "la section de l'étape 32 ne dit pas « {mot} »");
    }
}
