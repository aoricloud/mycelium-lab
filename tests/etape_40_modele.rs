//! Étape 40 : la section de `MODELE.md` sur la colonie dans un fichier.
//!
//! `la_section_dit_les_nombres_du_code_et_les_limites` : elle est écrite une fois, après celle de l'étape 39 ; ses choix sont ceux
//! du code, ses nombres du champignon ceux de `references/colonie-en-stl.txt`, et l'aperçu a sa ligne.

use std::path::Path;

use mycelium_lab::fichier3d::{COSINUS_DU_COUDE, ESPACE, ESPACE_DU_RACCORD, RAYON};
use mycelium_lab::objet3d::TRAVAIL_MAX;

const TITRE: &str = "\n# La colonie dans un fichier (étape 40, marche 6 de la 3D)\n";

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn la_section_dit_les_nombres_du_code_et_les_limites() {
    let lire = |chemin: &str| {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin))
            .unwrap_or_else(|e| panic!("{chemin} : {e}"))
    };
    let modele = lire("MODELE.md");
    assert_eq!(modele.matches(TITRE).count(), 1, "le titre, une fois");
    let debut = modele.find(TITRE).expect("le titre");
    let avant = modele.find("\n# L'objet écrasé (étape 39, marche 6 de la 3D)\n").expect("l'étape 39");
    assert!(avant < debut, "après l'étape 39");
    let section = &modele[debut + 1..];
    let section =
        section[..section.find("\n# ").unwrap_or(section.len())].split_whitespace().collect::<Vec<_>>().join(" ");

    let virgule = |v: f64| format!("{v:.2}").trim_end_matches('0').replace('.', ",");
    let milliers = |n: u32| format!("{} {:03}", n / 1000, n % 1000);
    let reference = lire("references/colonie-en-stl.txt");
    let fichiers: Vec<(f64, u32)> = reference
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split(' ').collect::<Vec<_>>())
        .map(|mots| (mots[1].parse::<f64>().expect("des octets") / 1e6, mots[2].parse().expect("des triangles")))
        .collect();
    let [colonie, ecrase] = fichiers.as_slice() else { panic!("deux fichiers") };
    let en_mo = |mo: f64| format!("{mo:.1}").replace('.', ",");
    assert_eq!((COSINUS_DU_COUDE, TRAVAIL_MAX), (0.5, 1_000_000_000), "60 degrés, un milliard");
    for phrase in [
        format!(
            "| champignon | {} Mo, {} triangles | {} Mo, {} triangles |",
            en_mo(colonie.0),
            milliers(colonie.1),
            en_mo(ecrase.0),
            milliers(ecrase.1)
        ),
        format!("de **{} case de rayon** : un choix", virgule(RAYON)),
        format!("Un point à moins de {} case du dernier gardé est sauté", virgule(ESPACE)),
        format!("n'est sauté qu'à moins de {} case", virgule(ESPACE_DU_RACCORD * RAYON)),
        "Le tube suit un coude jusqu'à 60 degrés".to_string(),
        "au-delà d'un milliard d'opérations (`TRAVAIL_MAX`, un choix)".to_string(),
        "Le fichier n'est pas une seule surface.".to_string(),
        "ouverts ensemble, les deux se superposent".to_string(),
        "**La colonie déborde de l'objet**".to_string(),
        "ne disent rien d'un mycélium".to_string(),
        "**Pas essayé** : imprimer ces fichiers".to_string(),
    ] {
        assert!(section.contains(&phrase), "la section de l'étape 40 ne dit pas « {phrase} »");
    }
    let apercus = lire("apercus/LISEZ-MOI.md");
    assert_eq!(apercus.matches("| `etape-40-fichier-ecrase.png` |").count(), 1, "l'aperçu a sa ligne");
}
