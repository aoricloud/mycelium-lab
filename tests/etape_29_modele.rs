//! Étape 29 (M4) : la section de `MODELE.md` sur le solveur creux et les poutres en volume.

const TITRE: &str = "# Le solveur creux et les poutres en volume (étape 29, marche 4 de la 3D)";

fn lire(chemin: &str) -> String {
    let complet = format!("{}/{chemin}", env!("CARGO_MANIFEST_DIR"));
    let texte = std::fs::read_to_string(&complet).unwrap_or_else(|e| panic!("{complet} : {e}"));
    assert!(texte.lines().next().is_some(), "{complet} est lu, donc il a des lignes");
    texte
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_section_de_modele_md_dit_la_methode_les_statuts_et_les_limites() {
    let modele = lire("MODELE.md");
    let debut = modele.find(&format!("\n{TITRE}\n")).unwrap_or_else(|| panic!("la section « {TITRE} » manque"));
    assert_eq!(modele.matches(&format!("\n{TITRE}\n")).count(), 1, "le titre de l'étape 29 est écrit une seule fois");
    // Elle vient après celle de l'étape 28, qu'elle ne change pas.
    let etape_28 = modele.find("\n# Les moules sur la page (étape 28, marche 3 de la 3D)\n").expect("l'étape 28");
    assert!(etape_28 < debut, "la section de l'étape 29 suit celle de l'étape 28");
    let section = &modele[debut + 1..];
    let section = &section[..section.find("\n# ").unwrap_or(section.len())];
    assert!(section.lines().count() > 30, "la section est lue en entier : {} lignes", section.lines().count());
    for mot in [
        "lu à la source",
        "dérivé",
        "choix",
        "Politechnika Warszawska",
        "pas lus",
        "TERMES_MAX",
        "20 000 000",
        "degré minimal",
        "au bit près",
        "cas_poutres3d",
        "étape 30",
    ] {
        assert!(section.contains(mot), "la section de l'étape 29 ne dit pas « {mot} »");
    }
}
