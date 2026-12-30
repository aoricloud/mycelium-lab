//! Étape 33 (marche 5) : la section de `MODELE.md` sur la pièce choisie sur la page, et la doc de `src/lib.rs`.
//!
//! Le fichier tient en un test :
//!
//! 1. `la_section_de_modele_md_dit_la_scene_le_classement_les_statuts_et_les_limites` : `MODELE.md` porte une seule
//!    fois le titre de l'étape 33, après celui de l'étape 32 ; la section a plus de 30 lignes et dit la scène 10
//!    d'alors (`colonie-piece-77`, `variante 77`, `640 cases`, `graine 150`), le classement dans le module
//!    (`recherche-raideur.txt`, `vitrine_recherche`), la page (`Écraser les deux`, `seconde instance`, `l'une après
//!    l'autre`, `page-wasm.mjs`), les statuts (`calculé`, `mesuré`) et les limites (`« tenir »`, `pas d'un vrai
//!    matériau`), et que l'étape 36 a changé la pièce et retiré le classement ; `src/lib.rs` dit « parmi douze » et ne
//!    déclare plus `vitrine_recherche`.
//!
//! Il n'emploie aucune fonction de `f64`.

use std::path::Path;

const TITRE: &str = "# La pièce choisie sur la page (étape 33, marche 5 de la 3D)";

/// Le texte d'un fichier du dépôt, lu sur le disque.
fn lire_fichier(chemin: &str) -> String {
    let chemin_complet = Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin);
    std::fs::read_to_string(&chemin_complet).unwrap_or_else(|erreur| panic!("{} : {erreur}", chemin_complet.display()))
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_section_de_modele_md_dit_la_scene_le_classement_les_statuts_et_les_limites() {
    let modele = lire_fichier("MODELE.md");
    let titre_ecrit = format!("\n{TITRE}\n");
    assert_eq!(
        modele.matches(&titre_ecrit).count(),
        1,
        "le titre de l'étape 33 est écrit une seule fois dans MODELE.md"
    );
    let debut = modele.find(&titre_ecrit).unwrap_or_else(|| panic!("la section « {TITRE} » manque dans MODELE.md"));
    // Elle vient après celle de l'étape 32, qu'elle ne change pas.
    let etape_32 = modele
        .find("\n# La recherche de variantes de la pièce (étape 32, marche 5 de la 3D)\n")
        .expect("la section de l'étape 32 dans MODELE.md");
    assert!(etape_32 < debut, "la section de l'étape 33 suit celle de l'étape 32 dans MODELE.md");
    let section = &modele[debut + 1..];
    let section = &section[..section.find("\n# ").unwrap_or(section.len())];
    let lignes = section.lines().count();
    assert!(lignes > 30, "la section de l'étape 33 est lue en entier : {lignes} lignes, il en faut plus de 30");
    for mot in [
        "colonie-piece-77",
        "variante 77",
        "recherche-raideur.txt",
        "vitrine_recherche",
        "Écraser les deux",
        "seconde instance",
        "l'une après l'autre",
        "« tenir »",
        "pas d'un vrai matériau",
        "calculé",
        "mesuré",
        "40 sur 40",
        "pas 37",
        "640 cases",
        "graine 150",
        "page-wasm.mjs",
        "**Depuis l'étape 36, la scène 10 montre une autre pièce, la 9850, et le classement a quitté la page**",
        "a retiré le fichier, l'extrait et les six fonctions",
    ] {
        assert!(section.contains(mot), "la section de l'étape 33 ne dit pas « {mot} » (ligne cherchée dans MODELE.md)");
    }

    let lib = lire_fichier("src/lib.rs");
    assert!(lib.contains("parmi douze"), "la doc de `vitrine_colonie3d` dans src/lib.rs ne dit pas « parmi douze »");
    assert!(!lib.contains("vitrine_recherche"), "src/lib.rs parle encore de `vitrine_recherche`, retiré à l'étape 36");
}
