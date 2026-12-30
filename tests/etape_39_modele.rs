//! Étape 39 : la section de `MODELE.md` sur l'objet écrasé.
//!
//! `la_section_dit_les_nombres_du_fichier_et_les_limites` : elle est écrite une fois, après celle de l'étape 38 ; ses nombres sur
//! le champignon sont ceux de `references/objet-ecrase.txt`, et l'aperçu a sa ligne.

use std::path::Path;

const TITRE: &str = "\n# L'objet écrasé (étape 39, marche 6 de la 3D)\n";

#[test]
#[cfg_attr(not(feature = "etape-39"), ignore)]
fn la_section_dit_les_nombres_du_fichier_et_les_limites() {
    let lire = |chemin: &str| {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin))
            .unwrap_or_else(|e| panic!("{chemin} : {e}"))
    };
    let modele = lire("MODELE.md");
    assert_eq!(modele.matches(TITRE).count(), 1, "le titre, une fois");
    let debut = modele.find(TITRE).expect("le titre");
    let avant = modele.find("\n# L'objet déposé sur la page (étape 38, marche 6 de la 3D)\n").expect("l'étape 38");
    assert!(avant < debut, "après l'étape 38");
    let section = &modele[debut + 1..];
    let section =
        section[..section.find("\n# ").unwrap_or(section.len())].split_whitespace().collect::<Vec<_>>().join(" ");

    let fichier = lire("references/objet-ecrase.txt");
    let essais: Vec<Vec<f64>> = fichier
        .lines()
        .filter_map(|l| l.strip_prefix("a-ecraser "))
        .map(|l| l.split(' ').map(|mot| mot.parse().expect("un nombre")).collect())
        .collect();
    let triee = |colonne: usize, issue_1: bool| -> Vec<f64> {
        let mut v: Vec<f64> = essais.iter().filter(|e| !issue_1 || e[1] == 1.0).map(|e| e[colonne]).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let (raideurs, parts) = (triee(2, true), triee(3, false));
    let n = raideurs.len();
    let nombre = |v: f64, decimales: usize| format!("{v:.decimales$}").replace('.', ",");
    let phrases = [
        format!(
            "graines 1 à 100 : {n} relient les deux plaques, avec une raideur de {} à {} µN par case (médiane {})",
            nombre(raideurs[0], 2),
            nombre(raideurs[n - 1], 1),
            nombre((raideurs[(n - 1) / 2] + raideurs[n / 2]) / 2.0, 2)
        ),
        format!("{} s'arrêtent près de leur spore", 100 - n),
        format!("La colonie atteint {:.0} % des cases (médiane)", 100.0 * parts[50]),
        "un pas d'une case au lieu de 0,6, et l'anastomose de `colonie-piece`".to_string(),
        "Un objet de moins de trois couches de cases en hauteur est refusé".to_string(),
        "Une raideur de réseau simulé** : ni celle de l'objet, ni celle d'un vrai matériau".to_string(),
        "l'objet du modèle a au plus 0,224 mm de haut".to_string(),
        "Rien n'est mesuré sur un téléphone".to_string(),
        "en bleu, elle est comprimée, en rouge, tirée".to_string(),
        "**Une seule direction**, `z`, et des plaques d'une couche".to_string(),
    ];
    for phrase in &phrases {
        assert!(section.contains(phrase), "la section de l'étape 39 ne dit pas « {phrase} »");
    }
    assert!((9.0..11.0).contains(&(raideurs[n - 1] / raideurs[0])), "du simple au décuple");
    let apercus = lire("apercus/LISEZ-MOI.md");
    assert_eq!(apercus.matches("| `etape-39-objet-ecrase.png` |").count(), 1, "l'aperçu a sa ligne");
}
