//! Étape 34 : ce que deux textes disent du bord du cube, `MODELE.md` et la doc de `src/colonie3d.rs`.
//!
//! Le fichier tient en deux tests :
//!
//! 1. `la_section_de_modele_md_dit_la_regle_son_statut_et_ses_limites` : `MODELE.md` porte une seule fois le titre
//!    de l'étape 34, après celui de l'étape 33 ; la section a plus de 30 lignes et dit la règle (`bord mur`, la
//!    conduite de toutes les colonies depuis l'étape 36, `face_touchee_3d`, la règle de l'étape 23, coin concave, la
//!    mémoire, `thigmotropisme 0`), son statut (`provisoire`, `choix`, `mesuré`) et ses limites (`2 000 001 à
//!    2 100 000`, `1 349 fois`, `24 667 fois`, moins d'une fois sur 2 000), et nomme les deux fichiers témoins
//!    (`etape_34_bord.rs`, `etape_34_contact.rs`).
//! 2. `la_doc_du_bord_dit_la_conduite_de_toutes_les_colonies` : dans `src/colonie3d.rs`, la partie « Le bord du cube »
//!    dit que le bord est un mur, comme un obstacle, que la pointe reste où elle est à `thigmotropisme 0`, que c'est un
//!    choix du banc et qu'un scénario ne le règle pas ; et rien, dans le fichier, ne parle plus de la ligne `bord mur`.
//!
//! Il n'emploie aucune fonction de `f64`.

use std::path::Path;

const TITRE: &str = "# Le bord du cube est un mur (étape 34)";

/// Le texte d'un fichier du dépôt, lu sur le disque.
fn lire_fichier(chemin: &str) -> String {
    let chemin_complet = Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin);
    std::fs::read_to_string(&chemin_complet).unwrap_or_else(|erreur| panic!("{} : {erreur}", chemin_complet.display()))
}

/// Le texte sans blancs superflus : chaque suite de blancs devient une espace.
fn sans_blancs(texte: &str) -> String {
    texte.split_whitespace().collect::<Vec<&str>>().join(" ")
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_section_de_modele_md_dit_la_regle_son_statut_et_ses_limites() {
    let modele = lire_fichier("MODELE.md");
    let titre_ecrit = format!("\n{TITRE}\n");
    assert_eq!(
        modele.matches(&titre_ecrit).count(),
        1,
        "le titre de l'étape 34 est écrit une seule fois dans MODELE.md"
    );
    let debut = modele.find(&titre_ecrit).unwrap_or_else(|| panic!("la section « {TITRE} » manque dans MODELE.md"));
    // Elle vient après celle de l'étape 33, qu'elle ne change pas.
    let etape_33 = modele
        .find("\n# La pièce choisie sur la page (étape 33, marche 5 de la 3D)\n")
        .expect("la section de l'étape 33 dans MODELE.md");
    assert!(etape_33 < debut, "la section de l'étape 34 suit celle de l'étape 33 dans MODELE.md");
    let section = &modele[debut + 1..];
    let section = &section[..section.find("\n# ").unwrap_or(section.len())];
    let lignes = section.lines().count();
    assert!(lignes > 30, "la section de l'étape 34 est lue en entier : {lignes} lignes, il en faut plus de 30");
    let section = sans_blancs(section);
    for mot in [
        "`bord mur`",
        "c'est la conduite de toutes les colonies : la ligne n'existe plus",
        "**provisoire**",
        "`face_touchee_3d`",
        "la règle de l'étape 23",
        "coin concave",
        "La mémoire",
        "`thigmotropisme 0`",
        "la pointe reste où elle est, comme devant un obstacle",
        "bit pour bit",
        "Held",
        "**choix**",
        "**mesuré**",
        "2 000 001 à 2 100 000",
        "1 349 fois",
        "24 667 fois",
        "moins d'une fois sur 2 000",
        "`etape_34_bord.rs`",
        "`etape_34_contact.rs`",
    ] {
        assert!(section.contains(mot), "la section de l'étape 34 ne dit pas « {mot} » (ligne cherchée dans MODELE.md)");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_doc_du_bord_dit_la_conduite_de_toutes_les_colonies() {
    let colonie = lire_fichier("src/colonie3d.rs");
    let lignes: Vec<&str> = colonie.lines().collect();
    let titres: Vec<usize> = (0..lignes.len()).filter(|&i| lignes[i] == "//! # Le bord du cube").collect();
    assert_eq!(titres.len(), 1, "une seule partie « Le bord du cube » dans la doc de src/colonie3d.rs");
    let partie: Vec<&str> = lignes[titres[0] + 1..]
        .iter()
        .take_while(|ligne| ligne.starts_with("//!") && !ligne.starts_with("//! # "))
        .map(|ligne| ligne.strip_prefix("//!").unwrap_or(ligne))
        .collect();
    assert!(!partie.is_empty(), "la partie « Le bord du cube » a des lignes");
    let texte = sans_blancs(&partie.join(" "));
    for mot in [
        "**Le bord du cube est un mur**",
        "La pointe s'y conduit comme contre un obstacle, sa mémoire comprise",
        "à `thigmotropisme 0`, elle reste où elle est",
        "un choix du banc",
        "Un scénario ne règle pas cette conduite.",
    ] {
        assert!(texte.contains(mot), "la doc du bord ne dit pas « {mot} » (dans src/colonie3d.rs)");
    }
    assert!(!colonie.contains("bord mur"), "src/colonie3d.rs parle encore de la ligne `bord mur`");
    assert!(!colonie.contains("bord_mur"), "src/colonie3d.rs a encore un champ `bord_mur`");
}
