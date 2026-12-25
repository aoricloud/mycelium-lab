//! Étape 31 (M4) : le nuage de la pièce écrasée. Le fichier `references/nuage-piece.txt` est relu ligne par ligne,
//! chaque ligne étant recalculée sans passer par l'exemple (sauf les tests 1 et 6, qui le comparent), puis la page est
//! servie par le pont `vitrine_colonie3d` : ses quarante points, aucune colonie écartée, sa droite et le facteur des
//! ponts.
//!
//! La règle d'une ligne : la colonie de la scène `scenarios/colonie-piece.txt` pour la graine, jouée par
//! `avancer_n(duree)`, puis `ecraser(&colonie, HYPHE, 1, 1.0)`. Un essai qui a une solution donne
//! `point <graine> <pas> <densité> <K> <nœuds> <sans>`, où la densité est `Cavite3d::de(&colonie).densite(...)`,
//! `K` la raideur de l'essai, les nœuds ceux du réseau élagué, et `<sans>` la raideur du même essai sans les ponts
//! d'anastomose (ou `-` si elle n'est pas un nombre fini strictement positif). Un essai sans solution donne
//! `ecartee <graine> <pas> 2`, un mécanisme 3, un réseau trop grand 4, un autre refus 5. Chaque `f64` est écrit par
//! `{}`, le texte le plus court qui redonne le même nombre.
//!
//! Parmi les fonctions de `f64`, seulement `+ - * /`, `abs`, `max`, `min`, `floor`, `round`, `to_bits`, `to_le_bytes`,
//! `from_bits` et les comparaisons.

#[path = "../examples/nuage_piece.rs"]
#[allow(dead_code)]
mod exemple;

use std::cmp::Ordering;
use std::path::PathBuf;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{ErreurReseau3d, HYPHE, Plaques, ecraser, elaguer, extraire, pousser};
use mycelium_lab::nuage::{Droite, ajuster};
use mycelium_lab::nuage3d::Cavite3d;
use mycelium_lab::vitrine_colonie3d::{
    lire_nuage_piece, mycelium_nuage_colonies, mycelium_nuage_droite, mycelium_nuage_ecartee, mycelium_nuage_ecartees,
    mycelium_nuage_facteur_des_ponts, mycelium_nuage_point, mycelium_nuage_points,
};

/// Le fichier du nuage, sous la racine du dépôt.
const FICHIER: &str = "references/nuage-piece.txt";

/// La scène de la pièce, sous la racine du dépôt.
const SCENE: &str = "scenarios/colonie-piece.txt";

/// La première ligne du fichier, celle de la graine 1 : un point, redit ici pour qu'une valeur changée dans l'exemple
/// ne passe pas avec le code changé de même.
const LIGNE_DE_LA_GRAINE_1: &str = "point 1 100 1.9085320727733233 28.25272448279334 37799 2.5546824412507334";

fn racine() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Le texte du fichier, lu sur le disque (jamais par `include_str!`).
fn lire_fichier() -> String {
    let chemin = racine().join(FICHIER);
    std::fs::read_to_string(&chemin).unwrap_or_else(|erreur| panic!("{} se lit : {erreur}", chemin.display()))
}

/// Les lignes du fichier qui ne sont ni vides ni des commentaires, dans l'ordre du fichier.
fn lignes_du_fichier() -> Vec<String> {
    lire_fichier()
        .lines()
        .filter(|ligne| !ligne.trim().is_empty() && !ligne.trim_start().starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// La colonie de la scène de la pièce pour cette graine, jouée jusqu'à sa durée.
fn colonie_du_disque(graine: u64) -> Colonie3d {
    let chemin = racine().join(SCENE);
    let texte =
        std::fs::read_to_string(&chemin).unwrap_or_else(|erreur| panic!("{} se lit : {erreur}", chemin.display()));
    let scenario =
        lire_scenario_colonie3d(&texte).unwrap_or_else(|erreur| panic!("{SCENE} ne se lit pas : {erreur:?}"));
    let mut colonie =
        Colonie3d::nouvelle(&scenario, graine).unwrap_or_else(|erreur| panic!("graine {graine} : {erreur:?}"));
    colonie.avancer_n(colonie.duree());
    colonie
}

/// La raideur du même essai sans les ponts d'anastomose, écrite par `{}` ; `-` si elle n'est pas un nombre fini
/// strictement positif (ou si la chaîne d'extraction échoue).
fn sans_les_ponts(colonie: &Colonie3d) -> String {
    let plaques = Plaques { profondeur: colonie.scenario().profondeur, epaisseur: 1 };
    let essai = extraire(colonie.segments(), &[], HYPHE, plaques)
        .and_then(|entier| elaguer(&entier))
        .and_then(|elague| pousser(&elague, 1.0));
    match essai {
        Ok(poussee) if poussee.raideur > 0.0 && poussee.raideur < f64::INFINITY => format!("{}", poussee.raideur),
        _ => "-".to_string(),
    }
}

/// La ligne d'une graine, écrite par la règle du cahier sans appeler l'exemple.
fn ligne_calculee(graine: u64) -> String {
    let colonie = colonie_du_disque(graine);
    let pas = colonie.temps();
    let densite = Cavite3d::de(&colonie).densite(colonie.segments());
    match ecraser(&colonie, HYPHE, 1, 1.0) {
        Ok(essai) if essai.poussee.solution.is_some() => {
            let densite = densite.unwrap_or_else(|| panic!("graine {graine} : la densité du point existe"));
            format!(
                "point {} {} {} {} {} {}\n",
                graine,
                pas,
                densite,
                essai.poussee.raideur,
                essai.graphe.noeuds.len(),
                sans_les_ponts(&colonie)
            )
        }
        Ok(_) => format!("ecartee {graine} {pas} 2\n"),
        Err(ErreurReseau3d::Mecanisme) => format!("ecartee {graine} {pas} 3\n"),
        Err(ErreurReseau3d::TropGrand { .. }) => format!("ecartee {graine} {pas} 4\n"),
        Err(ErreurReseau3d::DonneeInvalide(_)) => format!("ecartee {graine} {pas} 5\n"),
    }
}

/// Un point du fichier, ses six champs lus tels quels.
#[derive(Clone, Copy)]
struct PointDuFichier {
    graine: f64,
    pas: f64,
    densite: f64,
    raideur: f64,
    noeuds: f64,
    sans_ponts: f64,
}

/// Une colonie écartée du fichier, ses trois champs lus tels quels.
#[derive(Clone, Copy)]
struct EcarteeDuFichier {
    graine: f64,
    pas: f64,
    issue: f64,
}

/// Le fichier relu par le test : ses points et ses colonies écartées, dans l'ordre du fichier.
fn relire_le_fichier() -> (Vec<PointDuFichier>, Vec<EcarteeDuFichier>) {
    let texte = lire_fichier();
    let mut points = Vec::new();
    let mut ecartees = Vec::new();
    for ligne in texte.lines() {
        if ligne.trim().is_empty() || ligne.trim_start().starts_with('#') {
            continue;
        }
        let champs: Vec<&str> = ligne.split_whitespace().collect();
        match champs.first().copied() {
            Some("point") => {
                assert_eq!(champs.len(), 7, "ligne point à sept champs : « {ligne} »");
                points.push(PointDuFichier {
                    graine: champs[1].parse().unwrap_or_else(|_| panic!("graine de « {ligne} »")),
                    pas: champs[2].parse().unwrap_or_else(|_| panic!("pas de « {ligne} »")),
                    densite: champs[3].parse().unwrap_or_else(|_| panic!("densité de « {ligne} »")),
                    raideur: champs[4].parse().unwrap_or_else(|_| panic!("raideur de « {ligne} »")),
                    noeuds: champs[5].parse().unwrap_or_else(|_| panic!("nœuds de « {ligne} »")),
                    sans_ponts: if champs[6] == "-" {
                        f64::NAN
                    } else {
                        champs[6].parse().unwrap_or_else(|_| panic!("raideur sans les ponts de « {ligne} »"))
                    },
                });
            }
            Some("ecartee") => {
                assert_eq!(champs.len(), 4, "ligne ecartee à quatre champs : « {ligne} »");
                ecartees.push(EcarteeDuFichier {
                    graine: champs[1].parse().unwrap_or_else(|_| panic!("graine de « {ligne} »")),
                    pas: champs[2].parse().unwrap_or_else(|_| panic!("pas de « {ligne} »")),
                    issue: champs[3].parse().unwrap_or_else(|_| panic!("issue de « {ligne} »")),
                });
            }
            _ => panic!("mot inconnu dans « {ligne} »"),
        }
    }
    (points, ecartees)
}

/// La médiane des rapports `raideur / sans_ponts` des points où `sans_ponts` est un nombre fini strictement positif :
/// les rapports rangés, celui du milieu (pour un nombre impair), la demi-somme des deux du milieu (pour un nombre
/// pair) ; `NaN` sans aucun rapport.
fn mediane_des_rapports(points: &[PointDuFichier]) -> f64 {
    let mut rapports: Vec<f64> = points
        .iter()
        .filter(|point| point.sans_ponts > 0.0 && point.sans_ponts < f64::INFINITY)
        .map(|point| point.raideur / point.sans_ponts)
        .collect();
    rapports.sort_by(|a, b| {
        if a < b {
            Ordering::Less
        } else if a > b {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
    let n = rapports.len();
    match n {
        0 => f64::NAN,
        _ if n % 2 == 1 => rapports[n / 2],
        _ => (rapports[n / 2 - 1] + rapports[n / 2]) / 2.0,
    }
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn le_fichier_du_nuage_a_son_en_tete_et_une_ligne_par_graine() {
    let texte = lire_fichier();
    assert!(texte.starts_with(exemple::ENTETE), "le fichier ne commence pas par l'en-tête de l'exemple");

    let lignes = lignes_du_fichier();
    assert_eq!(lignes.len(), 40, "le fichier n'a pas 40 lignes hors commentaires : {}", lignes.len());

    for (rang, ligne) in lignes.iter().enumerate() {
        let graine = rang + 1;
        let champs: Vec<&str> = ligne.split_whitespace().collect();
        assert!(champs.len() >= 4, "ligne {graine} : « {ligne} »");
        assert!(matches!(champs[0], "point" | "ecartee"), "ligne {graine} : premier mot « {} »", champs[0]);
        assert_eq!(champs[1], graine.to_string(), "ligne {graine} : la graine n'est pas {graine}");
        assert_eq!(champs[2], "100", "ligne {graine} : le pas n'est pas 100");
    }

    let avec_fin: Vec<String> = lignes.iter().map(|ligne| format!("{ligne}\n")).collect();
    assert_eq!(texte, exemple::fichier(&avec_fin), "le fichier n'est pas l'en-tête suivi de ses lignes");

    assert_eq!(lignes[0], LIGNE_DE_LA_GRAINE_1, "la ligne de la graine 1");
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn les_graines_1_a_10_redonnent_leur_ligne_au_bit_pres() {
    verifier_les_graines(1..=10);
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn les_graines_11_a_20_redonnent_leur_ligne_au_bit_pres() {
    verifier_les_graines(11..=20);
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn les_graines_21_a_30_redonnent_leur_ligne_au_bit_pres() {
    verifier_les_graines(21..=30);
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn les_graines_31_a_40_redonnent_leur_ligne_au_bit_pres() {
    verifier_les_graines(31..=40);
}

/// Recalcule chaque ligne d'une suite de graines et la compare à celle du fichier, octet pour octet.
fn verifier_les_graines(graines: std::ops::RangeInclusive<u64>) {
    let lignes = lignes_du_fichier();
    assert_eq!(lignes.len(), 40, "le fichier n'a pas 40 lignes hors commentaires");
    for graine in graines {
        let attendue = &lignes[(graine - 1) as usize];
        assert_eq!(ligne_calculee(graine), format!("{attendue}\n"), "graine {graine} : ligne différente du fichier");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn l_exemple_ecrit_les_memes_lignes() {
    let lignes = lignes_du_fichier();
    assert_eq!(lignes.len(), 40, "le fichier n'a pas 40 lignes hors commentaires");
    // La graine 1, la 5 et la 18, comme à l'étape 31 ; la 39, la colonie la moins dense du nuage.
    for graine in [1u64, 5, 18, 39] {
        let attendue = &lignes[(graine - 1) as usize];
        assert_eq!(exemple::ligne(graine), format!("{attendue}\n"), "graine {graine} : l'exemple diffère du fichier");
    }
    // Aucune des quarante n'est écartée ; avec la graine 5 014 372, la pièce ne touche pas ses deux plaques.
    let ecartee = "ecartee 5014372 100 2\n";
    assert_eq!(exemple::ligne(5_014_372), ecartee, "l'exemple écrit une colonie écartée");
    assert_eq!(ligne_calculee(5_014_372), ecartee, "la règle du cahier aussi");
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn le_pont_lit_le_nuage_du_fichier_et_en_tire_la_droite_et_le_facteur() {
    let (points, ecartees) = relire_le_fichier();
    assert_eq!(points.len(), 40, "le fichier n'a pas 40 points");
    assert_eq!(ecartees.len(), 0, "le fichier a des colonies écartées");
    assert_eq!((mycelium_nuage_colonies(), mycelium_nuage_points(), mycelium_nuage_ecartees()), (40, 40, 0));

    // Chaque champ du pont, au bit du champ lu dans le fichier.
    for (i, point) in points.iter().enumerate() {
        let attendus = [point.graine, point.pas, point.densite, point.raideur, point.noeuds, point.sans_ponts];
        for (k, attendu) in attendus.iter().enumerate() {
            assert_eq!(mycelium_nuage_point(i as u32, k as u32).to_bits(), attendu.to_bits(), "point {i}, champ {k}");
        }
    }
    for (i, ecartee) in ecartees.iter().enumerate() {
        let attendus = [ecartee.graine, ecartee.pas, ecartee.issue];
        for (k, attendu) in attendus.iter().enumerate() {
            assert_eq!(
                mycelium_nuage_ecartee(i as u32, k as u32).to_bits(),
                attendu.to_bits(),
                "écartée {i}, champ {k}"
            );
        }
    }

    // Aucune graine écartée : au-delà de la dernière, la lecture rend `NaN`.
    assert_eq!(mycelium_nuage_ecartee(0, 0).to_bits(), f64::NAN.to_bits(), "une colonie écartée qui n'existe pas");

    // La droite du pont, au bit de `ajuster` sur les points du fichier.
    let paires: Vec<(f64, f64)> = points.iter().map(|point| (point.densite, point.raideur)).collect();
    let droite: Droite = ajuster(&paires).expect("la droite des 40 points s'ajuste");
    for (k, attendu) in [(0u32, droite.pente), (1, droite.ordonnee), (2, droite.r2)] {
        assert_eq!(mycelium_nuage_droite(k).to_bits(), attendu.to_bits(), "droite, champ {k}");
    }
    assert_eq!(mycelium_nuage_droite(3), 40.0, "la droite compte les 40 points");
    assert_eq!(droite.points, 40, "la droite compte les 40 points");

    // Le facteur des ponts, au bit de la médiane écrite à part.
    let mediane = mediane_des_rapports(&points);
    assert_eq!(
        mycelium_nuage_facteur_des_ponts().to_bits(),
        mediane.to_bits(),
        "le facteur des ponts n'est pas la médiane des rapports"
    );

    // Les nombres figés, à 1e-9.
    assert!((droite.pente - 4.442680360879946).abs() < 1e-9, "pente {}", droite.pente);
    assert!((droite.ordonnee - 0.4908068729024433).abs() < 1e-9, "ordonnée {}", droite.ordonnee);
    assert!((droite.r2 - 0.3708926367792754).abs() < 1e-9, "R² {}", droite.r2);
    assert!((mediane - 12.623782367911414).abs() < 1e-9, "facteur {mediane}");
    let rapports: Vec<f64> = {
        let mut rapports: Vec<f64> = points
            .iter()
            .filter(|point| point.sans_ponts > 0.0 && point.sans_ponts < f64::INFINITY)
            .map(|point| point.raideur / point.sans_ponts)
            .collect();
        rapports.sort_by(|a, b| {
            if a < b {
                Ordering::Less
            } else if a > b {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        });
        rapports
    };
    assert_eq!(rapports.len(), 40, "les rapports des 40 points");
    let plus_petit = *rapports.first().expect("au moins un rapport");
    let plus_grand = *rapports.last().expect("au moins un rapport");
    assert!((plus_petit - 4.492673705494534).abs() < 1e-9, "plus petit rapport {plus_petit}");
    assert!((plus_grand - 46.63289314255802).abs() < 1e-9, "plus grand rapport {plus_grand}");

    // Ce que la page écrit.
    assert_eq!((droite.pente * 100.0).round(), 444.0, "la page écrit la pente en centièmes");
    assert_eq!((droite.r2 * 100.0).round(), 37.0, "la page écrit le R² en centièmes");
    assert_eq!(mediane.round(), 13.0, "la page écrit le facteur arrondi");
    assert_eq!(plus_petit.round(), 4.0, "le plus petit rapport arrondi");
    assert_eq!(plus_grand.round(), 47.0, "le plus grand rapport arrondi");
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn une_ligne_mal_ecrite_est_refusee_et_le_facteur_est_la_mediane() {
    // Le numéro (à partir de 1) de la première ligne qui ne se lit pas.
    for (texte, numero) in [
        ("# rien\npoint 1 100 1 2 3\n", 2usize),
        ("point 1 100 1 2 3 4 5\n", 1),
        ("point 1 100 1 deux 3 4\n", 1),
        ("point 1 100 0 2 3 4\n", 1),
        ("point 1 100 1 -2 3 4\n", 1),
        ("point 1 100 inf 2 3 4\n", 1),
        ("point -1 100 1 2 3 4\n", 1),
        ("\necartee 1 100 1\n", 2),
        ("ecartee 1 100 6\n", 1),
        ("ecartee 1 100\n", 1),
        ("pointe 1 100 1 2 3 4\n", 1),
    ] {
        assert_eq!(lire_nuage_piece(texte), Err(numero), "{texte:?}");
    }

    // Quatre points : les rapports 2, 4 et 10 (le quatrième n'a pas de raideur sans les ponts) ;
    // la médiane vaut 4.
    let quatre = "point 1 9 1 2 3 1\npoint 2 9 2 8 3 2\npoint 3 9 4 30 3 3\npoint 4 9 8 5 3 -\n";
    let nuage = lire_nuage_piece(quatre).expect("le nuage à quatre points se lit");
    assert_eq!(nuage.facteur_des_ponts.to_bits(), 4.0f64.to_bits(), "la médiane des rapports 2, 4 et 10");
    assert_eq!(nuage.points[3].sans_ponts.to_bits(), f64::NAN.to_bits(), "le quatrième sans_ponts est NaN");
    let quatre_paires = [(1.0, 2.0), (2.0, 8.0), (4.0, 30.0), (8.0, 5.0)];
    assert_eq!(nuage.droite, ajuster(&quatre_paires).ok(), "la droite des quatre points");

    // Cinq points : le rapport 7 s'ajoute, et la médiane devient la demi-somme de 4 et 7.
    let cinq = format!("{quatre}point 5 9 16 7 3 1\n");
    let nuage = lire_nuage_piece(&cinq).expect("le nuage à cinq points se lit");
    assert_eq!(nuage.facteur_des_ponts, (4.0 + 7.0) / 2.0, "la médiane des rapports 2, 4, 7 et 10");

    // Un seul point sans raideur sans les ponts : aucun rapport, pas de droite.
    let seul = "point 1 9 1 2 3 -\n";
    let nuage = lire_nuage_piece(seul).expect("le nuage à un point se lit");
    assert_eq!(nuage.facteur_des_ponts.to_bits(), f64::NAN.to_bits(), "aucun rapport : le facteur est NaN");
    assert!(nuage.droite.is_none(), "un seul point n'a pas de droite");
}
