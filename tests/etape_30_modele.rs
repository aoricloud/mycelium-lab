//! Étape 30 (M4) : la section de `MODELE.md` sur la pièce écrasée et le nuage en volume.

const TITRE: &str = "# La pièce écrasée et le nuage en volume (étape 30, marche 4 de la 3D)";

fn lire(chemin: &str) -> String {
    let complet = format!("{}/{chemin}", env!("CARGO_MANIFEST_DIR"));
    let texte = std::fs::read_to_string(&complet).unwrap_or_else(|e| panic!("{complet} : {e}"));
    assert!(texte.lines().next().is_some(), "{complet} est lu, donc il a des lignes");
    texte
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_section_de_modele_md_dit_les_choix_les_statuts_les_mesures_et_les_limites() {
    let modele = lire("MODELE.md");
    let debut = modele.find(&format!("\n{TITRE}\n")).unwrap_or_else(|| panic!("la section « {TITRE} » manque"));
    assert_eq!(modele.matches(&format!("\n{TITRE}\n")).count(), 1, "le titre de l'étape 30 est écrit une seule fois");
    // Elle vient après celle de l'étape 29, qu'elle ne change pas.
    let etape_29 = modele
        .find("\n# Le solveur creux et les poutres en volume (étape 29, marche 4 de la 3D)\n")
        .expect("la section de l'étape 29");
    assert!(etape_29 < debut, "la section de l'étape 30 suit celle de l'étape 29");
    let section = &modele[debut + 1..];
    let section = &section[..section.find("\n# ").unwrap_or(section.len())];
    assert!(section.lines().count() > 30, "la section est lue en entier : {} lignes", section.lines().count());
    for mot in [
        "lu à la source",
        "calculé",
        "choix",
        "dérivé",
        "Brinkmann",
        "aucune raideur de colonie n'est publiée",
        "COURT",
        "colonie-piece",
        "mesure_ecrasement",
        "N/m",
        "28,252724483",
    ] {
        assert!(section.contains(mot), "la section de l'étape 30 ne dit pas « {mot} »");
    }
}
