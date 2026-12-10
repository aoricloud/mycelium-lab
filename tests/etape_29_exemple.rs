//! Étape 29 (M4) : les cas d'école des poutres en volume (le tableau de l'exemple `cas_poutres3d`).

#[path = "../examples/cas_poutres3d.rs"]
mod exemple;

use exemple::barres::{DERIVE, LU, tableau};

/// La tolérance des cas d'école : une erreur de formule fait 1e-2 à 1.
const TOLERANCE: f64 = 2e-12;

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn les_valeurs_exactes_des_cas_d_ecole_sont_retrouvees() {
    let cas = exemple::cas();
    assert!(!cas.is_empty(), "aucun cas");
    for c in &cas {
        assert!(c.erreur() <= TOLERANCE, "{} : calculé {:e}, exact {:e}", c.nom, c.calcule, c.exact);
        assert!(c.exact.is_finite() && [LU, DERIVE].contains(&c.statut), "{}", c.nom);
    }
    assert_eq!((cas.len(), cas.iter().filter(|c| c.statut == LU).count()), (61, 7));
    // Quelques valeurs redites ici, pour qu'une valeur changée dans l'exemple ne passe pas avec le code changé de même.
    let valeur = |nom: &str| cas.iter().find(|c| c.nom == nom).unwrap_or_else(|| panic!("pas de cas {nom}")).calcule;
    for (nom, attendue) in [
        ("console oblique fléchie : flèche P L³/(3 EI)", 2401.0 / 9.0),
        ("console oblique fléchie : rotation x", 49.0),
        ("console oblique tordue : rotation T L/GJ", 24.5),
        ("console oblique, moment autour de p : déplacement z", 24.5),
        ("console en L : flèche du bout −P (a³/(3EI) + b³/(3EI) + a b²/GJ)", -1771.0 / 9.0),
        ("console en L : rotation x du bout", -52.5),
        ("arbre en torsion : rotation du bout", 9.0),
        ("réseau cubique (l = 2) : module E*", 1.25),
        ("portique tourné : rotation du nœud poussé", -1.8338451663868864),
    ] {
        assert!((valeur(nom) / attendue - 1.0).abs() < 1e-11, "{nom} : {} et non {attendue}", valeur(nom));
    }
    let tableau = tableau(&cas);
    assert_eq!(tableau.lines().count(), 62);
    assert!(tableau.lines().all(|ligne| ligne.split(" | ").count() == 5), "{tableau}");
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn les_portiques_tournes_ne_sortent_pas_de_leur_plan() {
    let (_, _, s) =
        exemple::portique_tourne(&[(0.0, 0.0), (0.0, 3.0), (4.0, 3.0)], &[(0, 1), (1, 2)], &[0], &[(2, 1, -7.0)]);
    assert_eq!(s.deplacements.len(), 18, "trois nœuds de six degrés de liberté");
    let borne = 1e-12 * 166.0;
    let mut plus_grand_dans_le_plan: f64 = 0.0;
    for noeud in 0..3 {
        let translations = exemple::detourner(&s.deplacements[6 * noeud..6 * noeud + 3]);
        let rotations = exemple::detourner(&s.deplacements[6 * noeud + 3..6 * noeud + 6]);
        assert!(translations[2].abs() < borne, "nœud {noeud} : translation hors du plan {:e}", translations[2]);
        for (axe, r) in rotations.iter().take(2).enumerate() {
            assert!(r.abs() < borne, "nœud {noeud} : rotation {axe} hors du plan {r:e}");
        }
        plus_grand_dans_le_plan = plus_grand_dans_le_plan.max(translations[0].abs()).max(rotations[2].abs());
    }
    assert!(plus_grand_dans_le_plan > 1.0, "le portique n'a pas bougé : {plus_grand_dans_le_plan:e}");
}
