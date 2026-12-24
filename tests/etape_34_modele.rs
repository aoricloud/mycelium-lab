//! Étape 34 : ce que deux textes disent du bord du cube, `MODELE.md` et la doc de `src/colonie3d.rs`.
//!
//! Le fichier tient en deux tests :
//!
//! 1. `la_section_de_modele_md_dit_la_regle_son_statut_et_ses_limites` : `MODELE.md` porte une seule fois le titre
//!    de l'étape 34, après celui de l'étape 33 ; la section a plus de 30 lignes et dit la règle (`bord mur`, la
//!    conduite par défaut, `face_touchee_3d`, la règle de l'étape 23, coin concave, la mémoire, `thigmotropisme 0`),
//!    son statut (`provisoire`, `choix`, `mesuré`) et ses limites (`2 000 001 à 2 100 000`, `1 349 fois`, `24 667
//!    fois`, moins d'une fois sur 2 000), et nomme les deux fichiers témoins (`etape_34_bord.rs`,
//!    `etape_34_contact.rs`).
//! 2. `la_doc_de_la_ligne_dit_qu_elle_est_provisoire_et_sans_effet_a_thigmotropisme_zero` : dans `src/colonie3d.rs`,
//!    l'article de la ligne `bord mur` dit qu'elle est facultative et au plus une fois, que l'attente au bord est la
//!    conduite par défaut, qu'à `thigmotropisme 0` elle ne fait rien, que la lecture ne le signale pas, et qu'elle
//!    est provisoire.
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
        "la conduite par défaut",
        "**provisoire**",
        "`face_touchee_3d`",
        "la règle de l'étape 23",
        "coin concave",
        "La mémoire",
        "`thigmotropisme 0`",
        "la ligne ne fait rien",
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
fn la_doc_de_la_ligne_dit_qu_elle_est_provisoire_et_sans_effet_a_thigmotropisme_zero() {
    let colonie = lire_fichier("src/colonie3d.rs");
    let debut_ligne: Vec<&str> = colonie.lines().filter(|ligne| ligne.starts_with("//! - `bord mur`")).collect();
    assert_eq!(
        debut_ligne.len(),
        1,
        "une seule ligne de src/colonie3d.rs commence par « //! - `bord mur` », trouvé {}",
        debut_ligne.len()
    );
    let lignes: Vec<&str> = colonie.lines().collect();
    let depart = lignes
        .iter()
        .position(|ligne| ligne.starts_with("//! - `bord mur`"))
        .expect("la ligne « //! - `bord mur` » dans src/colonie3d.rs");
    let mut article = vec![lignes[depart]];
    for ligne in &lignes[depart + 1..] {
        if !ligne.starts_with("//!   ") {
            break;
        }
        article.push(ligne);
    }
    let texte = article.iter().map(|ligne| ligne.strip_prefix("//!").unwrap_or(ligne)).collect::<Vec<&str>>().join(" ");
    let texte = sans_blancs(&texte);
    for mot in [
        "au plus une fois",
        "la conduite par défaut",
        "À `thigmotropisme 0`",
        "ne fait rien",
        "la lecture ne le signale pas",
        "provisoire",
    ] {
        assert!(texte.contains(mot), "l'article de la ligne `bord mur` ne dit pas « {mot} » (dans src/colonie3d.rs)");
    }
}
