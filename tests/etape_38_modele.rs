//! Étape 38 : la section de `MODELE.md` sur l'objet déposé sur la page.
//!
//! `la_section_dit_le_chemin_du_fichier_et_les_limites` : elle est écrite une fois, après celle de l'étape 37 ; le
//! délai de garde qu'elle donne est celui du code, et l'aperçu a sa ligne.

use std::path::Path;

const TITRE: &str = "\n# L'objet déposé sur la page (étape 38, marche 6 de la 3D)\n";

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn la_section_dit_le_chemin_du_fichier_et_les_limites() {
    let lire = |chemin: &str| {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin))
            .unwrap_or_else(|e| panic!("{chemin} : {e}"))
    };
    let modele = lire("MODELE.md");
    assert_eq!(modele.matches(TITRE).count(), 1, "le titre, une fois");
    let debut = modele.find(TITRE).expect("le titre");
    let etape_37 =
        modele.find("\n# L'objet déposé, découpé en cases (étape 37, marche 6 de la 3D)\n").expect("l'étape 37");
    assert!(etape_37 < debut, "après l'étape 37");
    let section = &modele[debut + 1..];
    let section =
        section[..section.find("\n# ").unwrap_or(section.len())].split_whitespace().collect::<Vec<_>>().join(" ");
    for phrase in [
        "plus de 32 Mo, il est refusé",
        "(`docs/decoupe.js`), avec sa propre instance du module, lit le fichier dans le navigateur",
        "Rien ne part ailleurs",
        "Elle n'existe que si un objet est posé.",
        "Un fil qui n'a pas répondu en 20 secondes est arrêté.",
        "Un fichier refusé laisse l'objet d'avant",
        "Statut **mesuré**",
        "On ne peut pas encore écraser son objet",
        "Rien n'est mesuré sur un téléphone",
    ] {
        assert!(section.contains(phrase), "la section de l'étape 38 ne dit pas « {phrase} »");
    }
    assert!(lire("docs/colonie.js").contains("const GARDE_DECOUPE = 20;"));
    let apercus = lire("apercus/LISEZ-MOI.md");
    assert_eq!(apercus.matches("| `etape-38-objet-cote.png` |").count(), 1, "l'aperçu a sa ligne");
}
