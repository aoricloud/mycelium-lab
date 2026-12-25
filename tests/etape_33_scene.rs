//! Étape 33 : la scène 10 de la page, la pièce choisie dans la recherche de la pièce, sa colonie de référence, le pont
//! qui la pousse et l'écrase, et une graine avec laquelle elle ne relie pas ses plaques. Depuis l'étape 36, c'est la
//! variante 9850 ; avant, c'était la 77.
//!
//! Le fichier tient en quatre tests :
//!
//! 1. `la_scene_10_est_la_variante_9850_de_la_recherche` : la ligne `finalistes` de `references/choix-piece.txt` commence
//!    par `9850` ; `scenarios/colonie-piece-9850.txt` n'a que ses commentaires en plus du `texte` de la variante 9850 et
//!    se relit en elle ; `texte_de_la_scene` donne la scène 10, la scène 9 (qui se relit en `Variante::ordinaire()`) et
//!    rien pour la 11 ; les scènes 0 à 8 ne se relisent pas comme une variante ; le moule, le substrat, les gouttes, le
//!    chimiotropisme et les cases de la variante 9850 et de l'ordinaire sont figés.
//! 2. `la_reference_de_la_scene_10_est_sa_colonie_de_la_graine_1` : la colonie de la scène 10, lue sur le disque,
//!    développée, lue et construite à la graine 1, dure 100 pas et a, après `avancer_n(100)`, l'empreinte de
//!    `references/colonie-piece-9850.empreinte` ; la colonie de la variante 9850 à la graine 1 a la même.
//! 3. `la_scene_10_du_pont_pousse_et_ecrase_la_colonie_de_la_recherche` : sous le verrou, le seul test qui touche le
//!    pont ; `choisir` accepte 10 et refuse 11 et `u32::MAX` ; pour les graines 1 et 244 de la variante 9850, le pont
//!    et le code natif partent du même état, ont la même empreinte aux pas multiples de 25 et au premier contact des
//!    plaques, et le pont rend, à la fin, le temps, les segments, la densité, l'issue, la raideur et les nœuds de la
//!    mesure figée ; la graine 5 032 440 ne touche les deux plaques à aucun des 100 pas, et a une raideur nulle ;
//!    la scène 9, graine 1, a l'empreinte de `references/colonie-piece.empreinte` et l'issue et la raideur de la
//!    variante 0, graine 1.
//! 4. `la_piece_choisie_ne_tient_pas_avec_toute_graine` : sans le pont, la colonie de la variante 9850 à la graine
//!    5 032 440, avancée pas à pas, ne touche les deux plaques à aucun de ses 100 pas, et `ecraser` rend `Ok` sans
//!    solution avec une raideur nulle ; `mesurer` de cette graine donne `(2, None, 8261, 5601)` et une raideur
//!    `Some(0.0)`, `mesurer` de la graine 244 donne `(1, Some(98), 12466)` et la raideur `3.108037989029853` ;
//!    `references/choix-piece.txt` compte la première dans les échecs, la seconde non.
//!
//! Les mesures figées de la 9850 viennent du moteur de l'étape 34 avec sa ligne `bord mur`, pas du code qu'elles jugent.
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
const VARIANTE: usize = 9850;

/// La graine avec laquelle la pièce choisie ne touche pas ses deux plaques, et celle où elle les touche de justesse.
const EN_ECHEC: u64 = 5_032_440;
const DE_JUSTESSE: u64 = 244;

/// Les mesures de la 9850 que ces tests emploient, telles que le moteur de l'étape 34 les donne avec la ligne `bord mur`.
const MESURES: [&str; 3] = [
    "mesure 9850 1 1 59 60 0.9813432835820896 40193 10138.32476882723 4.728696254117178 88.68455255478762 38902 \
     0.008747456268857165",
    "mesure 9850 244 1 98 94 0.65625 18739 5677.45660383577 2.6480674458189224 3.108037989029853 12466 \
     0.0005474349177640598",
    "mesure 9850 5032440 2 - - 0.37453358208955223 8261 2692.5120322853754 1.2558358359539998 0 5601 0",
];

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

/// La variante `n` d'un fichier de `references/` : la suite de sa ligne `variante <n> `, relue par `lire`.
fn variante_de(chemin: &str, n: usize) -> Variante {
    let recherche = lire_fichier(chemin);
    let prefixe = format!("variante {n} ");
    let ligne = recherche
        .lines()
        .find(|ligne| ligne.starts_with(&prefixe))
        .unwrap_or_else(|| panic!("{chemin} : variante {n}, aucune ligne « {prefixe}… »"));
    let suite = &ligne[prefixe.len()..];
    lire(suite).unwrap_or_else(|erreur| panic!("variante {n} : la suite « {suite} » ne se relit pas : {erreur:?}"))
}

/// La pièce choisie : la variante 9850 de `references/choix-piece.txt`.
fn la_choisie() -> Variante {
    variante_de("references/choix-piece.txt", VARIANTE)
}

/// La mesure figée de la pièce choisie pour la graine `graine`, relue par `lire_mesure`.
fn mesure_de_la_choisie(graine: u64) -> Mesure {
    let prefixe = format!("mesure {VARIANTE} {graine} ");
    let ligne = MESURES
        .iter()
        .find(|ligne| ligne.starts_with(&prefixe))
        .unwrap_or_else(|| panic!("variante {VARIANTE}, graine {graine} : aucune mesure figée"));
    let (numero, mesure) = lire_mesure(ligne).unwrap_or_else(|| panic!("la ligne « {ligne} » ne se relit pas"));
    assert_eq!((numero, mesure.graine), (VARIANTE, graine), "la ligne « {ligne} » se relit");
    mesure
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
fn la_scene_10_est_la_variante_9850_de_la_recherche() {
    let choix = lire_fichier("references/choix-piece.txt");
    let finalistes = choix
        .lines()
        .find(|ligne| ligne.starts_with("finalistes "))
        .unwrap_or_else(|| panic!("references/choix-piece.txt : aucune ligne « finalistes »"));
    assert_eq!(
        finalistes.split_whitespace().nth(1),
        Some("9850"),
        "references/choix-piece.txt : la ligne « {finalistes} » ne commence pas par la 9850"
    );

    let choisie = la_choisie();
    let fichier = lire_fichier("scenarios/colonie-piece-9850.txt");
    assert!(
        fichier.lines().next().is_some_and(|ligne| ligne.starts_with('#')),
        "scenarios/colonie-piece-9850.txt : le fichier ne commence pas par une ligne #"
    );
    let sans_commentaires: String =
        fichier.lines().filter(|ligne| !ligne.starts_with('#')).map(|ligne| format!("{ligne}\n")).collect();
    assert_eq!(
        sans_commentaires,
        texte(&choisie),
        "scenarios/colonie-piece-9850.txt : les lignes hors commentaires ne valent pas le texte de la variante 9850"
    );
    assert_eq!(
        lire(&fichier),
        Ok(choisie.clone()),
        "scenarios/colonie-piece-9850.txt : le fichier ne se relit pas en variante 9850"
    );

    assert_eq!(
        texte_de_la_scene(10),
        Some(fichier.as_str()),
        "la scène 10 n'est pas le fichier scenarios/colonie-piece-9850.txt"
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
    for chemin in ["references/recherche-piece.txt", "references/choix-piece.txt"] {
        assert_eq!(
            variante_de(chemin, 0),
            Variante::ordinaire(),
            "la variante 0 de {chemin} n'est pas Variante::ordinaire()"
        );
    }
    assert_eq!(texte_de_la_scene(11), None, "la scène 11 existe alors qu'elle ne devrait pas");
    for numero in 0..=8u32 {
        let scene = texte_de_la_scene(numero).unwrap_or_else(|| panic!("la scène {numero} n'est pas embarquée"));
        assert!(lire(scene).is_err(), "la scène {numero} se relit comme une variante, ce qui ne devrait pas");
    }

    assert_eq!(
        choisie.moule,
        Moule::Coquille { x0: 0, y0: 0, x1: 13, y1: 15, epaisseur: 2 },
        "variante {VARIANTE} : le moule n'est pas la coquille attendue"
    );
    assert_eq!(
        choisie.substrat.to_bits(),
        1.94f64.to_bits(),
        "variante {VARIANTE} : le substrat n'a pas les bits de 1.94"
    );
    assert_eq!(
        Variante::ordinaire().substrat.to_bits(),
        1.0f64.to_bits(),
        "variante 0 : le substrat n'a pas les bits de 1.0"
    );
    assert_eq!(choisie.gouttes.len(), 2, "variante {VARIANTE} : le nombre de gouttes n'est pas 2");
    assert!(!choisie.chimiotropisme, "variante {VARIANTE} : le chimiotropisme est allumé");
    assert_eq!(choisie.moule.cases().len(), 2144, "variante {VARIANTE} : le moule ne donne pas 2144 cases");
    assert_eq!(Variante::ordinaire().moule.cases().len(), 4096, "variante 0 : le moule ne donne pas 4096 cases");
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_reference_de_la_scene_10_est_sa_colonie_de_la_graine_1() {
    let fichier = lire_fichier("scenarios/colonie-piece-9850.txt");
    let developpe = developper_3d(&fichier)
        .unwrap_or_else(|erreur| panic!("scenarios/colonie-piece-9850.txt : developper_3d échoue : {erreur:?}"));
    let scenario = lire_scenario_colonie3d(&developpe).unwrap_or_else(|erreur| {
        panic!("scenarios/colonie-piece-9850.txt : lire_scenario_colonie3d échoue : {erreur:?}")
    });
    let mut native = Colonie3d::nouvelle(&scenario, 1)
        .unwrap_or_else(|erreur| panic!("scènes 10, graine 1 : Colonie3d::nouvelle échoue : {erreur:?}"));
    assert_eq!(native.duree(), 100, "scène 10, graine 1 : la durée n'est pas 100");
    native.avancer_n(100);
    let reference = empreinte_de_reference("colonie-piece-9850.empreinte");
    assert_eq!(
        reference, "e0188507d135bd37146f8a2e2921b828f3d42befeea24855d06bb24d8b0e2d8e",
        "references/colonie-piece-9850.empreinte n'est pas l'empreinte attendue"
    );
    assert_eq!(
        native.empreinte(),
        reference,
        "scène 10, graine 1 : l'empreinte après 100 pas n'est pas celle de references/colonie-piece-9850.empreinte"
    );
    let mut de_la_recherche = colonie(&la_choisie(), 1)
        .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine 1 : colonie échoue : {erreur:?}"));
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

    let choisie = la_choisie();
    for graine in [1u64, DE_JUSTESSE] {
        let attendue = mesure_de_la_choisie(graine);
        let mut native = colonie(&choisie, graine)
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
        mesure_de_la_choisie(1).premier_contact,
        Some(59),
        "variante {VARIANTE}, graine 1 : le premier contact de la mesure n'est pas le pas 59"
    );

    mycelium_colonie_demarrer(EN_ECHEC as u32);
    for pas in 1..=100u32 {
        mycelium_colonie_avancer(1);
        assert_ne!(
            mycelium_colonie_plaques_touchees(),
            3,
            "variante {VARIANTE}, graine {EN_ECHEC}, pas {pas} : le pont touche les deux plaques"
        );
    }
    assert_eq!(
        mycelium_colonie_ecraser(),
        2,
        "variante {VARIANTE}, graine {EN_ECHEC} : l'issue de l'essai du pont n'est pas 2"
    );
    assert_eq!(
        mycelium_colonie_raideur().to_bits(),
        0.0f64.to_bits(),
        "variante {VARIANTE}, graine {EN_ECHEC} : la raideur du pont n'a pas les bits de 0.0"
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
    let choisie = la_choisie();
    let mut c = colonie(&choisie, EN_ECHEC)
        .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine {EN_ECHEC} : colonie échoue : {erreur:?}"));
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
            "variante {VARIANTE}, graine {EN_ECHEC}, pas {pas} : des bouts touchent Plaque::Bas et Plaque::Haut"
        );
    }
    assert_eq!(c.temps(), 100, "variante {VARIANTE}, graine {EN_ECHEC} : le temps n'est pas 100");
    let essai = ecraser(&c, HYPHE, 1, 1.0).unwrap_or_else(|erreur| {
        panic!("variante {VARIANTE}, graine {EN_ECHEC} : ecraser rend une erreur : {erreur:?}")
    });
    assert!(
        essai.poussee.solution.is_none(),
        "variante {VARIANTE}, graine {EN_ECHEC} : ecraser rend une solution au lieu d'aucune"
    );
    assert_eq!(
        essai.poussee.raideur.to_bits(),
        0.0f64.to_bits(),
        "variante {VARIANTE}, graine {EN_ECHEC} : la raideur de ecraser n'a pas les bits de 0.0"
    );

    let echec = mesurer(&choisie, EN_ECHEC)
        .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine {EN_ECHEC} : mesurer échoue : {erreur:?}"));
    assert_eq!(
        (echec.issue, echec.premier_contact, echec.segments, echec.noeuds),
        (2, None, 8261, 5601),
        "variante {VARIANTE}, graine {EN_ECHEC} : (issue, premier contact, segments, nœuds)"
    );
    assert_eq!(
        echec.raideur.map(f64::to_bits),
        Some(0.0f64.to_bits()),
        "variante {VARIANTE}, graine {EN_ECHEC} : la raideur de mesurer n'a pas les bits de 0.0"
    );

    let justesse = mesurer(&choisie, DE_JUSTESSE)
        .unwrap_or_else(|erreur| panic!("variante {VARIANTE}, graine {DE_JUSTESSE} : mesurer échoue : {erreur:?}"));
    assert_eq!(
        (justesse.issue, justesse.premier_contact, justesse.noeuds),
        (1, Some(98), 12466),
        "variante {VARIANTE}, graine {DE_JUSTESSE} : (issue, premier contact, nœuds)"
    );
    let raideur = justesse
        .raideur
        .unwrap_or_else(|| panic!("variante {VARIANTE}, graine {DE_JUSTESSE} : la raideur attendue manque"));
    assert_eq!(
        raideur.to_bits(),
        3.108037989029853f64.to_bits(),
        "variante {VARIANTE}, graine {DE_JUSTESSE} : la raideur n'a pas les bits de 3.108037989029853"
    );

    let choix = lire_fichier("references/choix-piece.txt");
    let echecs = |debut: &str| -> Vec<u64> {
        let ligne =
            choix.lines().find(|ligne| ligne.starts_with(debut)).unwrap_or_else(|| panic!("« {debut}… » manque"));
        ligne.split_whitespace().skip(6).map(|mot| mot.parse().expect("une graine")).collect()
    };
    assert!(
        echecs("tenue 9850 5000001 5300000 300000 4 ").contains(&EN_ECHEC),
        "references/choix-piece.txt ne compte pas la graine {EN_ECHEC} dans les échecs de la 9850"
    );
    assert!(
        echecs("tenue 9850 0 9999 10000 0").is_empty(),
        "references/choix-piece.txt compte un échec de la 9850 entre 0 et 9 999, où est la graine {DE_JUSTESSE}"
    );
}
