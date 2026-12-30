//! Étape 31 (M4) : la section de `MODELE.md` sur la pièce écrasée sur la page.

const TITRE: &str = "# La pièce écrasée sur la page (étape 31, marche 4 de la 3D)";

fn lire(chemin: &str) -> String {
    let complet = format!("{}/{chemin}", env!("CARGO_MANIFEST_DIR"));
    let texte = std::fs::read_to_string(&complet).unwrap_or_else(|e| panic!("{complet} : {e}"));
    assert!(texte.lines().next().is_some(), "{complet} est lu, donc il a des lignes");
    texte
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn la_section_de_modele_md_dit_la_page_les_statuts_et_les_limites() {
    let modele = lire("MODELE.md");
    let debut = modele.find(&format!("\n{TITRE}\n")).unwrap_or_else(|| panic!("la section « {TITRE} » manque"));
    assert_eq!(modele.matches(&format!("\n{TITRE}\n")).count(), 1, "le titre de l'étape 31 est écrit une seule fois");
    // Elle vient après celle de l'étape 30, qu'elle ne change pas.
    let etape_30 = modele
        .find("\n# La pièce écrasée et le nuage en volume (étape 30, marche 4 de la 3D)\n")
        .expect("la section de l'étape 30");
    assert!(etape_30 < debut, "la section de l'étape 31 suit celle de l'étape 30");
    let section = &modele[debut + 1..];
    let section = &section[..section.find("\n# ").unwrap_or(section.len())];
    assert!(section.lines().count() > 30, "la section est lue en entier : {} lignes", section.lines().count());
    for mot in [
        "La pièce écrasée",
        "Écraser",
        "Worker",
        "nuage_piece",
        "calculé",
        "mesuré",
        "aucune raideur de colonie n'est publiée",
        "pas 65",
        "4,443",
        "12,62",
    ] {
        assert!(section.contains(mot), "la section de l'étape 31 ne dit pas « {mot} »");
    }

    let lib = lire("src/lib.rs");
    assert!(lib.contains("parmi douze"), "la doc de `vitrine_colonie3d` dans src/lib.rs ne dit pas « parmi douze »");
}
