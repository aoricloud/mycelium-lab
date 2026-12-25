//! Étape 30 (M4) : le nuage de la raideur d'une colonie en volume selon sa densité. La densité par case libre, la cavité
//! d'une colonie, un point ou une raison (jamais rien), la droite d'un nuage fait à la main, puis un petit nuage simulé
//! dont les comptes, la pente et le `R²` sont figés comme une non-régression (aucune pente de colonie n'est publiée).

use mycelium_lab::colonie3d::{Colonie3d, Segment3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, ecraser};
use mycelium_lab::nuage::{ErreurAjustement, Point};
use mycelium_lab::nuage3d::{Cavite3d, Comptes3d, Ecarte3d, Nuage3d, Raison3d};

/// Les segments d'une liste d'hyphes, chacune une suite de points : le segment va d'un point au suivant, `apex` est le
/// rang de l'hyphe et `temps` vaut 1.
fn hyphes(liste: &[&[(f64, f64, f64)]]) -> Vec<Segment3d> {
    let mut segments = Vec::new();
    for (rang, points) in liste.iter().enumerate() {
        for paire in points.windows(2) {
            let ((x0, y0, z0), (x1, y1, z1)) = (paire[0], paire[1]);
            segments.push(Segment3d { apex: rang as u32, temps: 1, x0, y0, z0, x1, y1, z1 });
        }
    }
    segments
}

/// La pièce de l'étape 30 (`scenarios/colonie-piece.txt`) à cette graine, avancée de `pas`, telle qu'elle poussait avant que
/// le bord du cube soit un mur (étape 36) : la même scène à `thigmotropisme 0`, où une pointe attend au bord. Ce que ce
/// fichier juge, c'est le nuage, pas la scène : ses nombres figés restent ceux de l'étape 30.
fn piece(graine: u64, pas: u32) -> Colonie3d {
    let texte = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios/colonie-piece.txt")).unwrap();
    assert_eq!(texte.lines().filter(|ligne| *ligne == "thigmotropisme 35").count(), 1, "la ligne à éteindre");
    let texte = texte.replace("\nthigmotropisme 35\n", "\nthigmotropisme 0\n");
    let scenario = lire_scenario_colonie3d(&texte).unwrap();
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).unwrap();
    colonie.avancer_n(pas);
    colonie
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_densite_est_la_longueur_par_case_libre() {
    let boite = |libres: Vec<bool>| Cavite3d { largeur: 4, hauteur: 4, profondeur: 5, libres };
    let libre = boite(vec![true; 80]);
    // Une hyphe droite de longueur 4, et une autre faite de deux segments 1-2-2 de longueur 3 : 10 sur 80 cases.
    let dessin = hyphes(&[&[(2.0, 2.0, 0.5), (2.0, 2.0, 4.5)], &[(0.0, 0.0, 0.5), (1.0, 2.0, 2.5), (2.0, 4.0, 4.5)]]);
    assert_eq!(dessin.len(), 3);
    assert_eq!(libre.cases_libres(), 80);
    assert_eq!(libre.densite(&dessin), Some(10.0 / 80.0));
    assert_eq!(libre.densite(&[]), Some(0.0));
    // La case (3, 3, 3) bloquée (rang (3·4+3)·4+3 = 63) : 79 cases libres, la même longueur sur une case de moins.
    let mut cases = vec![true; 80];
    cases[(3 * 4 + 3) * 4 + 3] = false;
    let bloquee = boite(cases);
    assert_eq!(bloquee.cases_libres(), 79);
    assert_eq!(bloquee.densite(&dessin), Some(10.0 / 79.0));
    // Une fin dans la case bloquée : pas de densité.
    assert_eq!(bloquee.densite(&hyphes(&[&[(2.0, 2.0, 0.5), (3.5, 3.5, 3.5)]])), None);
    // Une fin hors de la boîte fermée, ou qui n'est pas un nombre : pas de densité.
    for fin in [(4.5, 2.0, 0.5), (2.0, -0.1, 0.5), (2.0, 2.0, f64::NAN)] {
        assert_eq!(bloquee.densite(&hyphes(&[&[(2.0, 2.0, 0.5), fin]])), None, "{fin:?}");
    }
    // Une fin sur la face haute de la boîte, dans les trois directions à la fois, n'a pas de case et n'est pas refusée.
    let au_coin = hyphes(&[&[(0.5, 0.5, 0.5), (4.0, 4.0, 5.0)]]);
    assert_eq!(au_coin.len(), 1);
    assert_eq!(bloquee.densite(&au_coin), Some(au_coin[0].longueur() / 79.0));
    // Une liste de cases qui n'a pas 4 × 4 × 5 cases, ou aucune case libre : pas de densité.
    assert_eq!(boite(vec![true; 79]).densite(&dessin), None);
    assert_eq!(boite(vec![false; 80]).densite(&dessin), None);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_cavite_range_ses_cases_x_puis_y_puis_z() {
    // Une boîte sans symétrie, 2 × 3 × 4, dont la case (1, 2, 3) est bloquée : rang (3·3+2)·2+1 = 23, la dernière.
    let mut cases = vec![true; 24];
    cases[(3 * 3 + 2) * 2 + 1] = false;
    assert!(!cases[23]);
    let boite = Cavite3d { largeur: 2, hauteur: 3, profondeur: 4, libres: cases };
    assert_eq!(boite.cases_libres(), 23);
    let lignes = [
        // Dans la case bloquée.
        ((0.5, 0.5, 0.5), (1.5, 2.5, 3.5), None),
        ((0.5, 0.5, 0.5), (0.5, 0.5, 3.5), Some(3.0 / 23.0)),
        ((0.5, 2.5, 3.5), (0.5, 2.5, 0.5), Some(3.0 / 23.0)),
        ((1.5, 2.5, 2.5), (1.5, 0.5, 2.5), Some(2.0 / 23.0)),
        ((1.5, 1.5, 3.5), (1.5, 1.5, 0.5), Some(3.0 / 23.0)),
        // La face haute en `x`, en `y`, en `z`.
        ((2.0, 2.5, 3.5), (2.0, 0.5, 3.5), Some(2.0 / 23.0)),
        ((1.5, 3.0, 3.5), (0.5, 3.0, 3.5), Some(1.0 / 23.0)),
        ((1.5, 2.5, 4.0), (1.5, 0.5, 4.0), Some(2.0 / 23.0)),
        // Hors de la boîte, d'un milliardième.
        ((1.5, 2.5, 4.0), (1.5, 2.5, 4.0 + 1e-9), None),
    ];
    for (debut, fin, attendue) in lignes {
        assert_eq!(boite.densite(&hyphes(&[&[debut, fin]])), attendue, "{debut:?} {fin:?}");
    }
    // La cavité d'une colonie : le cube 6 × 5 × 4 et un obstacle de deux cases, (4, 2, 3) et (5, 2, 3).
    let texte = "cube 6 5 4\nsubstrat 1.0 0.15\nobstacle 4 2 3 5 2 3\nspore 1 1 1\ncroissance 0.4 6 35 20\n\
                 couplage 0.1 0.5\nduree 5\nthigmotropisme 35\n";
    let scenario = lire_scenario_colonie3d(texte).unwrap();
    let cavite = Cavite3d::de(&Colonie3d::nouvelle(&scenario, 1).unwrap());
    let dimensions = (cavite.largeur, cavite.hauteur, cavite.profondeur, cavite.libres.len(), cavite.cases_libres());
    assert_eq!(dimensions, (6, 5, 4, 120, 118));
    let bloquees: Vec<usize> = (0..cavite.libres.len()).filter(|&i| !cavite.libres[i]).collect();
    assert_eq!(bloquees, [(3 * 5 + 2) * 6 + 4, (3 * 5 + 2) * 6 + 5]);
    assert_eq!(bloquees, [106, 107]);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_cavite_d_une_colonie_simulee() {
    // Le mur percé : deux couches de 32 × 32 cases bloquées, moins la fenêtre de 4 × 4 cases dans chacune.
    let texte = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios/colonie-mur.txt")).unwrap();
    let scenario = lire_scenario_colonie3d(&texte).unwrap();
    let cavite = Cavite3d::de(&Colonie3d::nouvelle(&scenario, 1).unwrap());
    assert_eq!((cavite.largeur, cavite.hauteur, cavite.profondeur), (32, 32, 32));
    assert_eq!(cavite.cases_libres(), 32 * 32 * 32 - 2 * 32 * 32 + 2 * 16);
    // La pièce, sans obstacle : 16 × 16 × 16 = 4096 cases, la somme des longueurs dans l'ordre des segments, à partir de 0.
    let c = piece(1, 80);
    assert!(!c.segments().is_empty(), "la colonie a des segments");
    let mut somme = 0.0;
    for s in c.segments() {
        somme += s.longueur();
    }
    assert!(somme > 0.0, "la somme des longueurs est positive");
    assert_eq!(Cavite3d::de(&c).densite(c.segments()), Some(somme / 4096.0));
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn une_colonie_est_un_point_ou_une_raison_jamais_rien() {
    let mecanisme = Raison3d::Mecanisme;
    let trop_grande = Raison3d::TropGrande { termes_de_l: 30_000_000 };
    let refus_densite = Raison3d::Refus("densité : absente, nulle ou non finie".to_string());
    let refus_raideur = Raison3d::Refus("raideur : un nombre fini strictement positif est attendu".to_string());
    let autre = Raison3d::Refus("autre".to_string());
    let mut nuage = Nuage3d::default();
    // La graine 1 est un point.
    nuage.ranger(1, 60, Some(0.5), Ok((2.0, 10)));
    // Les graines 2 à 17, dans cet ordre : la densité, l'issue, et la raison attendue.
    let lignes = [
        (2, Some(0.5), Ok((0.0, 10)), Raison3d::NeTraversePas),
        (3, Some(0.5), Err(mecanisme.clone()), mecanisme),
        (4, Some(0.5), Err(trop_grande.clone()), trop_grande),
        (5, None, Ok((2.0, 10)), refus_densite.clone()),
        (6, Some(0.0), Ok((2.0, 10)), refus_densite.clone()),
        (7, Some(0.5), Ok((f64::NAN, 10)), refus_raideur.clone()),
        (8, Some(0.5), Ok((-1.0, 10)), refus_raideur.clone()),
        // `K = 0` passe avant la densité.
        (9, None, Ok((0.0, 10)), Raison3d::NeTraversePas),
        (10, Some(0.5), Err(autre.clone()), autre),
        // La raideur passe avant la densité.
        (11, None, Ok((f64::NAN, 10)), refus_raideur.clone()),
        (12, None, Ok((-1.0, 10)), refus_raideur.clone()),
        (13, Some(0.5), Ok((f64::INFINITY, 10)), refus_raideur),
        (14, Some(f64::INFINITY), Ok((2.0, 10)), refus_densite.clone()),
        (15, Some(f64::NAN), Ok((2.0, 10)), refus_densite.clone()),
        (16, Some(-0.5), Ok((2.0, 10)), refus_densite),
        (17, None, Ok((-0.0, 10)), Raison3d::NeTraversePas),
    ];
    assert_eq!(lignes.len(), 16);
    let mut attendus = Vec::new();
    for (graine, densite, issue, raison) in lignes {
        nuage.ranger(graine, 60, densite, issue);
        attendus.push(Ecarte3d { graine, pas: 60, raison });
    }
    assert_eq!(nuage.points, vec![Point { graine: 1, pas: 60, densite: 0.5, raideur: 2.0, noeuds: 10 }]);
    assert_eq!(nuage.ecartes, attendus);
    let comptes = Comptes3d { retenus: 1, ne_traversent_pas: 3, trop_grandes: 1, mecanismes: 1, refus: 11 };
    assert_eq!(nuage.comptes(), comptes);
    // Leur somme est le nombre de colonies rangées : aucune n'est perdue.
    let rangees =
        comptes.retenus + comptes.ne_traversent_pas + comptes.trop_grandes + comptes.mecanismes + comptes.refus;
    assert_eq!(rangees, 17);
}

/// Le nuage fait à la main : `K = 3 ρ²` pour `ρ` de 0,5 à 4 (et 0,25), au pas 100, un nœud chacun.
fn nuage_a_la_main(ordre: &[usize]) -> Nuage3d {
    let lignes = [(1, 0.5), (2, 1.0), (3, 2.0), (4, 4.0), (5, 0.25)];
    let mut nuage = Nuage3d::default();
    for &i in ordre {
        let (graine, rho) = lignes[i];
        nuage.ranger(graine, 100, Some(rho), Ok((3.0 * rho * rho, 1)));
    }
    nuage
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_droite_d_un_nuage_fait_a_la_main() {
    let nuage = nuage_a_la_main(&[0, 1, 2, 3, 4]);
    assert_eq!(nuage.comptes().retenus, 5);
    let droite = nuage.droite().unwrap();
    assert!((droite.pente - 2.0).abs() < 1e-12, "{droite:?}");
    assert!((droite.r2 - 1.0).abs() < 1e-12, "{droite:?}");
    assert_eq!(droite.points, 5);
    assert!((droite.ordonnee - mycelium_lab::mesures::logarithme(3.0)).abs() < 1e-12, "{droite:?}");
    // Les points à rebours : la même droite, au bit près.
    assert_eq!(nuage_a_la_main(&[4, 3, 2, 1, 0]).droite(), nuage.droite());
    // Un seul point : pas de pente.
    let mut seul = Nuage3d::default();
    seul.ranger(1, 100, Some(1.0), Ok((1.0, 1)));
    assert_eq!(seul.comptes().retenus, 1);
    assert_eq!(seul.droite(), Err(ErreurAjustement::DensitesIdentiques));
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn un_petit_nuage_simule() {
    let mut nuage = Nuage3d::default();
    for graine in 1..=8 {
        for pas in [70, 90] {
            let c = piece(graine, pas);
            let rho = Cavite3d::de(&c).densite(c.segments());
            let issue = ecraser(&c, HYPHE, 1, 1.0).map(|e| (e.poussee.raideur, e.graphe.noeuds.len()));
            nuage.ranger(graine, pas, rho, issue.map_err(Raison3d::from));
        }
    }
    let comptes = Comptes3d { retenus: 14, ne_traversent_pas: 2, trop_grandes: 0, mecanismes: 0, refus: 0 };
    assert_eq!(nuage.comptes(), comptes, "{:?}", nuage.ecartes);
    let droite = nuage.droite().unwrap();
    assert_eq!(droite.points, 14);
    assert!((droite.pente - 2.061131614).abs() < 1e-6, "pente {}", droite.pente);
    assert!((droite.r2 - 0.919438475).abs() < 1e-6, "R² {}", droite.r2);
    // La colonie de la graine 3 au pas 90, écrasée seule : la raideur du point du nuage, au bit près.
    let point = nuage.points.iter().find(|p| (p.graine, p.pas) == (3, 90)).expect("la graine 3 au pas 90 est un point");
    let seule = ecraser(&piece(3, 90), HYPHE, 1, 1.0).unwrap();
    assert_eq!(seule.poussee.raideur, point.raideur);
    assert_eq!(seule.graphe.noeuds.len(), point.noeuds);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn les_paires_sont_les_points_dans_leur_ordre() {
    let nuage = nuage_a_la_main(&[0, 1, 2, 3, 4]);
    // Ces produits sont exacts : 3 · 0,25 = 0,75, 3 · 4 = 12, 3 · 16 = 48, 3 · 0,0625 = 0,1875.
    assert_eq!(nuage.paires(), [(0.5, 0.75), (1.0, 3.0), (2.0, 12.0), (4.0, 48.0), (0.25, 0.1875)]);
    let rien = Nuage3d::default();
    assert_eq!(rien.paires(), Vec::<(f64, f64)>::new());
}
