//! Étape 33 : la scène 10 de la page, la variante 77 de la recherche de la pièce, sa colonie de référence, le pont
//! qui la pousse et l'écrase, et la graine 150 avec laquelle elle ne relie pas ses plaques.
//!
//! Le fichier tient en quatre tests :
//!
//! 1. `la_scene_10_est_la_variante_77_de_la_recherche` : la ligne `selection raideur` de
//!    `references/recherche-piece.txt` porte le mot `77` ; `scenarios/colonie-piece-77.txt` n'a que ses commentaires
//!    en plus du `texte` de la variante 77 et se relit en elle ; `texte_de_la_scene` donne la scène 10, la scène 9
//!    (qui se relit en `Variante::ordinaire()`) et rien pour la 11 ; les scènes 0 à 8 ne se relisent pas comme une
//!    variante ; le moule, le substrat, les gouttes, le chimiotropisme et les cases de la variante 77 et de
//!    l'ordinaire sont figés.
//! 2. `la_reference_de_la_scene_10_est_sa_colonie_de_la_graine_1` : la colonie de la scène 10, lue sur le disque,
//!    développée, lue et construite à la graine 1, dure 100 pas et a, après `avancer_n(100)`, l'empreinte de
//!    `references/colonie-piece-77.empreinte` ; la colonie de la variante 77 à la graine 1 a la même.
//! 3. `la_scene_10_du_pont_pousse_et_ecrase_la_colonie_de_la_recherche` : sous le verrou, le seul test qui touche le
//!    pont ; `choisir` accepte 10 et refuse 11 et `u32::MAX` ; pour les graines 1 et 101 de la variante 77, le pont
//!    et le code natif partent du même état, ont la même empreinte aux pas multiples de 25 et au premier contact des
//!    plaques, et le pont rend, à la fin, le temps, les segments, la densité, l'issue, la raideur et les nœuds de la
//!    mesure de la recherche ; la graine 150 ne touche jamais les deux plaques, ne relie pas et a une raideur nulle ;
//!    la scène 9, graine 1, a l'empreinte de `references/colonie-piece.empreinte` et l'issue et la raideur de la
//!    variante 0, graine 1.
//! 4. `la_piece_choisie_ne_tient_pas_avec_toute_graine` : sans le pont, la colonie de la variante 77 à la graine 150,
//!    avancée pas à pas, ne touche jamais les deux plaques, dure 100 pas, et `ecraser` rend `Ok` sans solution avec
//!    une raideur nulle ; `mesurer` de la graine 150 donne `(2, None, 441, 216)` et une raideur `Some(0.0)`,
//!    `mesurer` de la graine 173 donne `(1, 2894)` et la raideur `9.671605585198805` ; le fichier de la recherche ne
//!    porte ni la mesure de la graine 150 ni celle de la graine 173.
//!
//! Ils n'emploient, parmi les fonctions de `f64`, que `to_bits` (et les comparaisons).

use std::path::Path;
use std::sync::Mutex;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, Plaque, Plaques, ecraser};
use mycelium_lab::moule3d::developper_3d;
use mycelium_lab::recherche::{Mesure, Moule, Variante, colonie, lire, lire_mesure, mesurer, texte};
use mycelium_lab::vitrine_colonie3d::{
    mycelium_colonie_avancer, mycelium_colonie_choisir, mycelium_colonie_demarrer, mycelium_colonie_densite,
    mycelium_colonie_ecraser, mycelium_colonie_empreinte_mot, mycelium_colonie_nb_segments,
    mycelium_colonie_piece_noeuds, mycelium_colonie_plaques_touchees, mycelium_colonie_raideur, mycelium_colonie_temps,
    texte_de_la_scene,
};

/// Le verrou du pont : un seul test touche son état global, et il le tient.
static VERROU: Mutex<()> = Mutex::new(());

/// Le numéro de la variante de la scène 10 dans la recherche.
const VARIANTE: usize = 77;

/// Le texte d'un fichier du dépôt, lu sur le disque.
fn lire_fichier(chemin: &str) -> String {
    let chemin_complet = Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin);
    std::fs::read_to_string(&chemin_complet).unwrap_or_else(|erreur| panic!("{} : {erreur}", chemin_complet.display()))
}

/// L'empreinte d'un fichier de `references/`, ôtée de ses blancs : 64 caractères hexadécimaux.
fn empreinte_de_reference(nom: &str) -> String {
    let chemin = format!("references/{nom}");
    let texte = lire_fichier(&chemin);
    let empreinte: String = texte.chars().filter(|caractere| !caractere.is_whitespace()).collect();
    assert_eq!(empreinte.len(), 64, "{chemin} : l'empreinte fait 64 caractères, pas {}", empreinte.len());
    assert!(
        empreinte.chars().all(|caractere| caractere.is_ascii_hexdigit()),
        "{chemin} : l'empreinte « {empreinte} » porte un caractère qui n'est pas hexadécimal"
    );
    empreinte
}

/// La variante `n` de `references/recherche-piece.txt` : la suite de la ligne `variante <n> `, relue par `lire`.
fn variante_de_la_recherche(n: usize) -> Variante {
    let recherche = lire_fichier("references/recherche-piece.txt");
    let prefixe = format!("variante {n} ");
    let ligne = recherche
        .lines()
        .find(|ligne| ligne.starts_with(&prefixe))
        .unwrap_or_else(|| panic!("references/recherche-piece.txt : variante {n}, aucune ligne « {prefixe}… »"));
    let suite = &ligne[prefixe.len()..];
    lire(suite).unwrap_or_else(|erreur| panic!("variante {n} : la suite « {suite} » ne se relit pas : {erreur:?}"))
}

/// La mesure de la variante `n` pour la graine `graine` dans `references/recherche-piece.txt` : la ligne
/// `mesure <n> <graine> ` d'avant la première ligne `selection ` si `graine <= 6`, d'après sinon, relue par
/// `lire_mesure`, dont le numéro vaut `n`.
fn mesure_de_la_recherche(n: usize, graine: u64) -> Mesure {
    let recherche = lire_fichier("references/recherche-piece.txt");
    let mut de_la_recherche = Vec::new();
    let mut neuves = Vec::new();
    let mut apres_selection = false;
    for ligne in recherche.lines() {
        if ligne.starts_with("selection ") {
            apres_selection = true;
        } else if apres_selection {
            neuves.push(ligne);
        } else {
            de_la_recherche.push(ligne);
        }
    }
    let lignes = if graine <= 6 { &de_la_recherche } else { &neuves };
    assert!(
        !lignes.is_empty(),
        "references/recherche-piece.txt : aucune ligne de mesure pour la graine {graine} (variante {n})"
    );
    let prefixe = format!("mesure {n} {graine} ");
    let ligne = lignes.iter().find(|ligne| ligne.starts_with(&prefixe)).unwrap_or_else(|| {
        panic!("references/recherche-piece.txt : variante {n}, graine {graine}, aucune ligne « {prefixe}… »")
    });
    let (numero, mesure) = lire_mesure(ligne)
        .unwrap_or_else(|| panic!("variante {n}, graine {graine} : la ligne « {ligne} » ne se relit pas"));
    assert_eq!(numero, n, "variante {n}, graine {graine} : la ligne « {ligne} » se relit en variante {numero}");
    assert_eq!(
        mesure.graine, graine,
        "variante {n}, graine {graine} : la ligne « {ligne} » porte la graine {}",
        mesure.graine
    );
    mesure
}

/// L'empreinte de la colonie du pont : ses huit mots `mycelium_colonie_empreinte_mot(i)`, chacun sur huit chiffres
/// hexadécimaux.
fn empreinte_du_pont() -> String {
    (0..8u32).map(|i| format!("{:08x}", mycelium_colonie_empreinte_mot(i))).collect()
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_scene_10_est_la_variante_77_de_la_recherche() {
    let recherche = lire_fichier("references/recherche-piece.txt");
    let selection = recherche
        .lines()
        .find(|ligne| ligne.starts_with("selection raideur "))
        .unwrap_or_else(|| panic!("references/recherche-piece.txt : aucune ligne « selection raideur »"));
    assert!(
        selection.split_whitespace().any(|mot| mot == "77"),
        "references/recherche-piece.txt : la ligne « {selection} » ne porte pas le mot 77"
    );

    let v77 = variante_de_la_recherche(VARIANTE);
    let fichier = lire_fichier("scenarios/colonie-piece-77.txt");
    assert!(
        fichier.lines().next().is_some_and(|ligne| ligne.starts_with('#')),
        "scenarios/colonie-piece-77.txt : le fichier ne commence pas par une ligne #"
    );
    let sans_commentaires: String =
        fichier.lines().filter(|ligne| !ligne.starts_with('#')).map(|ligne| format!("{ligne}\n")).collect();
    assert_eq!(
        sans_commentaires,
        texte(&v77),
        "scenarios/colonie-piece-77.txt : les lignes hors commentaires ne valent pas le texte de la variante 77"
    );
    assert_eq!(
        lire(&fichier),
        Ok(v77.clone()),
        "scenarios/colonie-piece-77.txt : le fichier ne se relit pas en variante 77"
    );

    assert_eq!(
        texte_de_la_scene(10),
        Some(fichier.as_str()),
        "la scène 10 n'est pas le fichier scenarios/colonie-piece-77.txt"
    );
    let fichier_de_la_piece = lire_fichier("scenarios/colonie-piece.txt");
    assert_eq!(
        texte_de_la_scene(9),
        Some(fichier_de_la_piece.as_str()),
        "la scène 9 n'est pas le fichier scenarios/colonie-piece.txt"
    );
    assert_eq!(
        lire(&fichier_de_la_piece),
        Ok(Variante::ordinaire()),
        "scenarios/colonie-piece.txt ne se relit pas en Variante::ordinaire()"
    );
    assert_eq!(
        variante_de_la_recherche(0),
        Variante::ordinaire(),
        "la variante 0 de references/recherche-piece.txt n'est pas Variante::ordinaire()"
    );
    assert_eq!(texte_de_la_scene(11), None, "la scène 11 existe alors qu'elle ne devrait pas");
    for numero in 0..=8u32 {
        let scene = texte_de_la_scene(numero).unwrap_or_else(|| panic!("la scène {numero} n'est pas embarquée"));
        assert!(lire(scene).is_err(), "la scène {numero} se relit comme une variante, ce qui ne devrait pas");
    }

    assert_eq!(
        v77.moule,
        Moule::Tube { x0: 3, y0: 3, x1: 7, y1: 11, epaisseur: 2 },
        "variante {VARIANTE} : le moule n'est pas le tube attendu"
    );
    assert_eq!(v77.substrat.to_bits(), 1.74f64.to_bits(), "variante {VARIANTE} : le substrat n'a pas les bits de 1.74");
    assert_eq!(
        Variante::ordinaire().substrat.to_bits(),
        1.0f64.to_bits(),
        "variante 0 : le substrat n'a pas les bits de 1.0"
    );
    assert_eq!(v77.gouttes.len(), 2, "variante {VARIANTE} : le nombre de gouttes n'est pas 2");
    assert!(!v77.chimiotropisme, "variante {VARIANTE} : le chimiotropisme est allumé");
    assert_eq!(v77.moule.cases().len(), 640, "variante {VARIANTE} : le moule ne donne pas 640 cases");
    assert_eq!(Variante::ordinaire().moule.cases().len(), 4096, "variante 0 : le moule ne donne pas 4096 cases");
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_reference_de_la_scene_10_est_sa_colonie_de_la_graine_1() {
    let fichier = lire_fichier("scenarios/colonie-piece-77.txt");
    let developpe = developper_3d(&fichier)
        .unwrap_or_else(|erreur| panic!("scenarios/colonie-piece-77.txt : developper_3d échoue : {erreur:?}"));
    let scenario = lire_scenario_colonie3d(&developpe).unwrap_or_else(|erreur| {
        panic!("scenarios/colonie-piece-77.txt : lire_scenario_colonie3d échoue : {erreur:?}")
    });
    let mut native = Colonie3d::nouvelle(&scenario, 1)
        .unwrap_or_else(|erreur| panic!("scènes 10, graine 1 : Colonie3d::nouvelle échoue : {erreur:?}"));
    assert_eq!(native.duree(), 100, "scène 10, graine 1 : la durée n'est pas 100");
    native.avancer_n(100);
    let reference = empreinte_de_reference("colonie-piece-77.empreinte");
    assert_eq!(
        reference, "a93a9070b01577c9233e7760a20c2847e1d481a7145b1743c56c18cd1460aa5d",
        "references/colonie-piece-77.empreinte n'est pas l'empreinte attendue"
    );
    assert_eq!(
        native.empreinte(),
        reference,
        "scène 10, graine 1 : l'empreinte après 100 pas n'est pas celle de references/colonie-piece-77.empreinte"
    );
    let v77 = variante_de_la_recherche(VARIANTE);
    let mut de_la_recherche =
        colonie(&v77, 1).unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine 1 : colonie échoue : {erreur:?}"));
    de_la_recherche.avancer_n(100);
    assert_eq!(
        de_la_recherche.empreinte(),
        reference,
        "variante {VARIANTE}, graine 1 : l'empreinte après 100 pas n'est pas celle de la référence"
    );
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_scene_10_du_pont_pousse_et_ecrase_la_colonie_de_la_recherche() {
    let _garde = VERROU.lock().unwrap_or_else(|empoisonne| empoisonne.into_inner());
    assert_eq!(mycelium_colonie_choisir(10), 1, "choisir(10) ne rend pas 1");
    assert_eq!(mycelium_colonie_choisir(11), 0, "choisir(11) ne rend pas 0");
    assert_eq!(mycelium_colonie_choisir(u32::MAX), 0, "choisir(u32::MAX) ne rend pas 0");

    let v77 = variante_de_la_recherche(VARIANTE);
    for graine in [1u64, 101] {
        let attendue = mesure_de_la_recherche(VARIANTE, graine);
        let mut native = colonie(&v77, graine)
            .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine {graine} : colonie échoue : {erreur:?}"));
        mycelium_colonie_demarrer(graine as u32);
        assert_eq!(
            empreinte_du_pont(),
            native.empreinte(),
            "variante {VARIANTE}, graine {graine} : l'empreinte du pont au pas 0 diffère du natif"
        );
        let mut premier_contact: Option<u32> = None;
        for pas in 1..=100u32 {
            mycelium_colonie_avancer(1);
            native.avancer();
            if premier_contact.is_none() && mycelium_colonie_plaques_touchees() == 3 {
                premier_contact = Some(pas);
            }
            if pas % 25 == 0 || premier_contact == Some(pas) {
                assert_eq!(
                    empreinte_du_pont(),
                    native.empreinte(),
                    "variante {VARIANTE}, graine {graine}, pas {pas} : l'empreinte du pont diffère du natif"
                );
            }
        }
        assert_eq!(
            premier_contact, attendue.premier_contact,
            "variante {VARIANTE}, graine {graine} : le premier contact du pont diffère de la mesure"
        );
        assert_eq!(
            mycelium_colonie_temps(),
            100,
            "variante {VARIANTE}, graine {graine} : le temps du pont n'est pas 100"
        );
        assert_eq!(
            mycelium_colonie_nb_segments() as usize,
            attendue.segments,
            "variante {VARIANTE}, graine {graine} : les segments du pont diffèrent de la mesure"
        );
        let densite = attendue
            .densite
            .unwrap_or_else(|| panic!("variante {VARIANTE}, graine {graine} : la densité attendue manque"));
        assert_eq!(
            mycelium_colonie_densite().to_bits(),
            densite.to_bits(),
            "variante {VARIANTE}, graine {graine} : la densité du pont diffère de la mesure"
        );
        assert_eq!(
            mycelium_colonie_ecraser(),
            attendue.issue,
            "variante {VARIANTE}, graine {graine} : l'issue de l'essai du pont diffère de la mesure"
        );
        let raideur = attendue
            .raideur
            .unwrap_or_else(|| panic!("variante {VARIANTE}, graine {graine} : la raideur attendue manque"));
        assert_eq!(
            mycelium_colonie_raideur().to_bits(),
            raideur.to_bits(),
            "variante {VARIANTE}, graine {graine} : la raideur du pont diffère de la mesure"
        );
        assert_eq!(
            mycelium_colonie_piece_noeuds() as usize,
            attendue.noeuds,
            "variante {VARIANTE}, graine {graine} : les nœuds du pont diffèrent de la mesure"
        );
    }
    assert_eq!(
        mesure_de_la_recherche(VARIANTE, 1).premier_contact,
        Some(37),
        "variante {VARIANTE}, graine 1 : le premier contact de la mesure n'est pas le pas 37"
    );

    mycelium_colonie_demarrer(150);
    for pas in 1..=100u32 {
        mycelium_colonie_avancer(1);
        assert_ne!(
            mycelium_colonie_plaques_touchees(),
            3,
            "variante {VARIANTE}, graine 150, pas {pas} : le pont touche les deux plaques"
        );
    }
    assert_eq!(
        mycelium_colonie_ecraser(),
        2,
        "variante {VARIANTE}, graine 150 : l'issue de l'essai du pont n'est pas 2"
    );
    assert_eq!(
        mycelium_colonie_raideur().to_bits(),
        0.0f64.to_bits(),
        "variante {VARIANTE}, graine 150 : la raideur du pont n'a pas les bits de 0.0"
    );

    assert_eq!(mycelium_colonie_choisir(9), 1, "choisir(9) ne rend pas 1");
    mycelium_colonie_demarrer(1);
    mycelium_colonie_avancer(100);
    assert_eq!(
        empreinte_du_pont(),
        empreinte_de_reference("colonie-piece.empreinte"),
        "scène 9, graine 1 : l'empreinte du pont n'est pas celle de references/colonie-piece.empreinte"
    );
    let zero = mesure_de_la_recherche(0, 1);
    assert_eq!(
        mycelium_colonie_ecraser(),
        zero.issue,
        "scène 9, graine 1 : l'issue de l'essai du pont diffère de la mesure de la variante 0"
    );
    let raideur_zero = zero.raideur.unwrap_or_else(|| panic!("variante 0, graine 1 : la raideur attendue manque"));
    assert_eq!(
        mycelium_colonie_raideur().to_bits(),
        raideur_zero.to_bits(),
        "scène 9, graine 1 : la raideur du pont diffère de la mesure de la variante 0"
    );
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_piece_choisie_ne_tient_pas_avec_toute_graine() {
    let v77 = variante_de_la_recherche(VARIANTE);
    let mut c = colonie(&v77, 150)
        .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine 150 : colonie échoue : {erreur:?}"));
    let plaques = Plaques { profondeur: 16, epaisseur: 1 };
    for pas in 1..=100u32 {
        c.avancer();
        let mut bas = false;
        let mut haut = false;
        for segment in c.segments() {
            for z in [segment.z0, segment.z1] {
                match plaques.plaque(z) {
                    Plaque::Bas => bas = true,
                    Plaque::Haut => haut = true,
                    Plaque::Aucune => {}
                }
            }
        }
        assert!(
            !(bas && haut),
            "variante {VARIANTE}, graine 150, pas {pas} : des bouts de segment touchent Plaque::Bas et Plaque::Haut"
        );
    }
    assert_eq!(c.temps(), 100, "variante {VARIANTE}, graine 150 : le temps n'est pas 100");
    let essai = ecraser(&c, HYPHE, 1, 1.0)
        .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine 150 : ecraser rend une erreur : {erreur:?}"));
    assert!(
        essai.poussee.solution.is_none(),
        "variante {VARIANTE}, graine 150 : ecraser rend une solution au lieu d'aucune"
    );
    assert_eq!(
        essai.poussee.raideur.to_bits(),
        0.0f64.to_bits(),
        "variante {VARIANTE}, graine 150 : la raideur de ecraser n'a pas les bits de 0.0"
    );

    let m150 = mesurer(&v77, 150)
        .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine 150 : mesurer échoue : {erreur:?}"));
    assert_eq!(
        (m150.issue, m150.premier_contact, m150.segments, m150.noeuds),
        (2, None, 441, 216),
        "variante {VARIANTE}, graine 150 : (issue, premier contact, segments, nœuds) diffère de (2, None, 441, 216)"
    );
    assert_eq!(
        m150.raideur.map(f64::to_bits),
        Some(0.0f64.to_bits()),
        "variante {VARIANTE}, graine 150 : la raideur de mesurer n'a pas les bits de 0.0"
    );

    let m173 = mesurer(&v77, 173)
        .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine 173 : mesurer échoue : {erreur:?}"));
    assert_eq!(
        (m173.issue, m173.noeuds),
        (1, 2894),
        "variante {VARIANTE}, graine 173 : (issue, nœuds) diffère de (1, 2894)"
    );
    let raideur_173 =
        m173.raideur.unwrap_or_else(|| panic!("variante {VARIANTE}, graine 173 : la raideur attendue manque"));
    assert_eq!(
        raideur_173.to_bits(),
        9.671605585198805f64.to_bits(),
        "variante {VARIANTE}, graine 173 : la raideur n'a pas les bits de 9.671605585198805"
    );

    let recherche = lire_fichier("references/recherche-piece.txt");
    assert!(
        !recherche.contains("\nmesure 77 150 "),
        "references/recherche-piece.txt contient une ligne « \\nmesure 77 150 »"
    );
    assert!(
        !recherche.contains("\nmesure 77 173 "),
        "references/recherche-piece.txt contient une ligne « \\nmesure 77 173 »"
    );
}
