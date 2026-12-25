//! Les données de l'étape 32, communes aux fichiers `etape_32_variante`, `etape_32_tirage` et `etape_32_mesure` : des
//! variantes faites à la main, des lignes du tirage de la graine 2026, des mesures figées et des refus de `lire`. Recopiées à la lettre du
//! cahier du juge : le tirage a été refait à part (en Python, sans le code Rust) et redonne les mêmes lignes ; les
//! mesures sont celles du moteur de l'étape 34 avec sa ligne `bord mur`, que l'étape 36 a remplacée par la règle pour
//! toutes les colonies. Les graines de quatre d'entre elles ont changé, pour jouer encore les cas qu'elles jouaient : une
//! colonie qui ne touche pas ses deux plaques, un premier contact ou une moitié atteints au dernier pas, une moitié exacte.
//!
//! Chaque fichier de tests l'inclut par `#[path = "etape_32/donnees.rs"] mod donnees;`.

#![allow(dead_code)]

use mycelium_lab::recherche::{ErreurVariante, Goutte, Moule, Variante};

/// Des variantes faites à la main, une par forme et par sorte de nourriture : la 0, une colonne, une coquille avec une
/// goutte et le chimiotropisme, un tube avec une goutte, un plein à deux gouttes dans la même case et le
/// chimiotropisme.
pub fn variantes_a_la_main() -> Vec<Variante> {
    vec![
        Variante::ordinaire(),
        Variante {
            moule: Moule::Colonne { x0: 6, y0: 6, x1: 8, y1: 8 },
            spore: (7, 7, 0),
            substrat: 0.5,
            gouttes: Vec::new(),
            chimiotropisme: false,
        },
        Variante {
            moule: Moule::Coquille { x0: 4, y0: 4, x1: 11, y1: 11, epaisseur: 2 },
            spore: (4, 5, 0),
            substrat: 0.8,
            gouttes: vec![Goutte { x: 4, y: 4, z: 8, quantite: 300.0 }],
            chimiotropisme: true,
        },
        Variante {
            moule: Moule::Tube { x0: 3, y0: 3, x1: 12, y1: 12, epaisseur: 2 },
            spore: (12, 12, 7),
            substrat: 0.7,
            gouttes: vec![Goutte { x: 3, y: 3, z: 15, quantite: 400.0 }],
            chimiotropisme: false,
        },
        Variante {
            moule: Moule::Plein,
            spore: (8, 8, 15),
            substrat: 0.6,
            gouttes: vec![Goutte { x: 2, y: 2, z: 2, quantite: 200.0 }, Goutte { x: 2, y: 2, z: 2, quantite: 0.1 }],
            chimiotropisme: true,
        },
    ]
}

/// L'empreinte SHA-256 (`empreinte::sha256_hex`) des `ligne` des 240 premières variantes tirées d'un seul
/// `Alea::new(2026)`, chacune suivie de `\n`, mises bout à bout.
pub const EMPREINTE_DU_TIRAGE: &str = "bb38f3a2f068cf74020d01a43b691f61b363e64634c08f56f51c9d039fd36032";

/// Des variantes du tirage de la graine 2026 : `(rang, ligne)`, le rang compté à partir de 1 (la 1re variante tirée
/// est la variante 1 du protocole).
pub const LIGNES_TIREES: [(usize, &str); 9] = [
    (
        1,
        "substrat 1.49 0.15 ; moule pave 3 3 0 13 15 15 ; obstacle 6 6 0 10 12 15 ; nourriture 3 14 1 650 ; \
         nourriture 5 14 6 650 ; spore 10 4 5",
    ),
    (
        2,
        "substrat 0.78 0.15 ; moule pave 10 11 0 13 14 15 ; nourriture 10 13 7 850 ; nourriture 12 11 15 450 ; \
         spore 13 11 12",
    ),
    (7, "substrat 0.62 0.15 ; spore 1 10 9"),
    (8, "substrat 1.29 0.15 ; moule coquille 4 4 0 14 11 15 2 ; spore 7 4 1"),
    (9, "substrat 0.58 0.15 ; moule pave 1 0 0 10 15 15 ; obstacle 5 4 0 6 11 15 ; spore 10 14 1"),
    (18, "substrat 1.59 0.15 ; moule pave 0 7 0 3 9 15 ; nourriture 1 9 1 100 ; nourriture 1 9 8 850 ; spore 1 9 10"),
    (24, "substrat 0.7 0.15 ; moule coquille 1 0 0 9 14 15 4 ; nourriture 1 6 12 200 ; spore 4 1 12"),
    (145, "substrat 1.46 0.15 ; moule pave 5 5 0 7 14 15 ; spore 5 6 10"),
    (240, "substrat 1.47 0.15 ; nourriture 5 12 13 900 ; nourriture 0 2 2 600 ; spore 1 5 3"),
];

/// Des mesures figées : `(ligne de la variante, numéro, graine, ligne de mesure attendue)`. La ligne attendue est
/// `ligne_de_mesure(numéro, &mesurer(&lire(ligne)?, graine)?)`, au caractère près. Les numéros 0 à 240 sont ceux du
/// protocole ; 900 à 902 sont des variantes écrites à la main (la 900 porte le chimiotropisme, la 902 n'a
/// pas de substrat).
pub const MESURES_FIGEES: [(&str, usize, u64, &str); 13] = [
    (
        "substrat 1 0.15 ; spore 8 8 0",
        0,
        1,
        "mesure 0 1 1 65 71 0.88818359375 41656 7817.347370079532 1.9085320727733233 28.25272448279334 37799 \
         0.0036141063132142616",
    ),
    (
        "substrat 1 0.15 ; spore 8 8 0",
        0,
        5_014_372,
        "mesure 0 5014372 2 - - 0.33544921875 8144 2325.0908857515087 0.5676491420291769 0 3782 0",
    ),
    (
        "substrat 1 0.15 ; spore 8 8 0",
        0,
        18,
        "mesure 0 18 1 55 54 0.8779296875 42849 7753.338528160638 1.8929049141017182 33.60592185508321 40368 \
         0.004334380826146606",
    ),
    (
        "substrat 0.58 0.15 ; moule pave 1 0 0 10 15 15 ; obstacle 5 4 0 6 11 15 ; spore 10 14 1",
        9,
        49,
        "mesure 9 49 1 67 100 0.5073784722222222 10231 1846.2403026033721 0.8013195757827136 4.467895945157506 7777 \
         0.0024199969737727822",
    ),
    (
        "substrat 0.58 0.15 ; moule pave 1 0 0 10 15 15 ; obstacle 5 4 0 6 11 15 ; spore 10 14 1",
        9,
        970,
        "mesure 9 970 1 100 - 0.22265625 3913 770.9877929840204 0.33463011848264773 1.8321739158085961 2322 \
         0.00237639808630092",
    ),
    (
        "substrat 0.58 0.15 ; moule pave 1 0 0 10 15 15 ; obstacle 5 4 0 6 11 15 ; spore 10 14 1",
        9,
        125,
        "mesure 9 125 2 - - 0.2530381944444444 4437 904.337394324499 0.3925075496200082 0 2801 0",
    ),
    (
        "substrat 1.59 0.15 ; moule pave 0 7 0 3 9 15 ; nourriture 1 9 1 100 ; nourriture 1 9 8 850 ; spore 1 9 10",
        18,
        7,
        "mesure 18 7 1 31 27 0.9739583333333334 5815 1862.6719458090595 9.701416384422185 42.43154541298541 6124 \
         0.022779934764387662",
    ),
    (
        "substrat 1.29 0.15 ; moule coquille 4 4 0 14 11 15 2 ; spore 7 4 1",
        8,
        1,
        "mesure 8 1 1 55 56 0.9253731343283582 14759 2713.1730027331096 2.5309449652361096 17.78494923485378 13630 \
         0.006555036931643558",
    ),
    (
        "substrat 1.29 0.15 ; moule coquille 4 4 0 14 11 15 2 ; spore 7 4 1",
        8,
        3,
        "mesure 8 3 1 70 77 0.9113805970149254 13389 2702.8180819404847 2.5212855241982135 21.979839613442614 11931 \
         0.008132193491047764",
    ),
    (
        "substrat 1.46 0.15 ; moule pave 5 5 0 7 14 15 ; spore 5 6 10",
        145,
        4,
        "mesure 145 4 1 31 34 0.9479166666666666 6899 1364.3945434624454 2.842488632213428 11.070713338516613 6838 \
         0.008114011736240377",
    ),
    (
        "substrat 1.69 0.15 ; nourriture 0 14 1 650 ; nourriture 6 3 2 350 ; spore 4 0 11 ; chimiotropisme 10",
        900,
        2,
        "mesure 900 2 1 32 60 0.962646484375 51940 13856.289108625007 3.382883083160402 41.09944253346838 52796 \
         0.0029661218967988734",
    ),
    (
        "substrat 0.7 0.15 ; moule pave 1 0 0 12 9 15 ; obstacle 3 2 0 10 7 15 ; nourriture 2 4 9 850 ; spore 12 1 12",
        901,
        2,
        "mesure 901 2 1 46 64 0.8689236111111112 15516 3195.510624325748 2.773880750282767 13.587318421758358 14872 \
         0.004252002267908366",
    ),
    // Sans substrat, rien ne pousse : `L` = 0 et `K` = 0, donc `K / L` = 0 (et non `0 / 0`).
    ("substrat 0 0.15 ; spore 8 8 0", 902, 1, "mesure 902 1 2 - - 0 0 0 0 0 0 0"),
];

/// Des textes que `lire` refuse, et l'erreur attendue : la première faute, dans l'ordre du contrat (un morceau
/// illisible à son numéro, puis en double, dans l'ordre des morceaux ; puis les manquantes, le trou d'un tube et les
/// fautes de `verifier`).
pub const REFUS_DE_LIRE: [(&str, ErreurVariante); 35] = [
    // Un morceau illisible ou étranger, à son numéro.
    ("substrat 1 0.15 ; spore 8 8 0 ; duree 50", ErreurVariante::Morceau(3)),
    ("substrat 1 0.15 ; spore 8 8 0 ; bonjour", ErreurVariante::Morceau(3)),
    ("substrat 1 0.2 ; spore 8 8 0", ErreurVariante::Morceau(1)),
    ("substrat -1 0.15 ; spore 8 8 0", ErreurVariante::Morceau(1)),
    ("substrat inf 0.15 ; spore 8 8 0", ErreurVariante::Morceau(1)),
    ("substrat 1 0.15 ; spore 8 8 -1", ErreurVariante::Morceau(2)),
    ("substrat 1 0.15 ; spore +8 8 0", ErreurVariante::Morceau(2)),
    ("substrat 1 0.15 ; spore 8.0 8 0", ErreurVariante::Morceau(2)),
    ("substrat 1 0.15 ; spore 8 8", ErreurVariante::Morceau(2)),
    ("substrat 1 0.15 ; spore 8 8 0 ; chimiotropisme 12", ErreurVariante::Morceau(3)),
    ("substrat 1 0.15 ; spore 8 8 0 ; nourriture 1 1 1 -5", ErreurVariante::Morceau(3)),
    ("substrat 1 0.15 ; moule pave 0 0 1 3 3 15 ; spore 1 1 1", ErreurVariante::Morceau(2)),
    ("substrat 1 0.15 ; moule pave 0 0 0 3 3 14 ; spore 1 1 1", ErreurVariante::Morceau(2)),
    ("substrat 1 0.15 ; moule pave 0 0 0 4294967296 3 15 ; spore 1 1 1", ErreurVariante::Morceau(2)),
    ("substrat 1 0.15 ; moule boule 8 8 8 4 ; spore 8 8 8", ErreurVariante::Morceau(2)),
    // Les morceaux vides et les lignes de commentaire comptent dans le numéro.
    ("substrat 1 0.15 ;; spore 8 8 0 ; bonjour", ErreurVariante::Morceau(4)),
    ("# un commentaire ; avec un point-virgule\nsubstrat 1 0.15 ; spore 8 8 0\n\nbonjour", ErreurVariante::Morceau(5)),
    // La première faute, dans l'ordre des morceaux : illisible avant en double, et l'inverse.
    ("substrat 1 0.15 ; substrat x 0.15 ; spore 8 8 0", ErreurVariante::Morceau(2)),
    ("substrat 1 0.15 ; substrat 2 0.15 ; bonjour", ErreurVariante::EnDouble("substrat")),
    ("substrat 1 0.15 ; spore 8 8 0 ; spore 8 8 0", ErreurVariante::EnDouble("spore")),
    (
        "substrat 1 0.15 ; moule pave 0 0 0 3 3 15 ; moule coquille 0 0 0 9 9 15 2 ; spore 1 1 1",
        ErreurVariante::EnDouble("moule"),
    ),
    (
        "substrat 1 0.15 ; moule pave 0 0 0 9 9 15 ; obstacle 2 2 0 7 7 15 ; obstacle 2 2 0 7 7 15 ; spore 0 0 0",
        ErreurVariante::EnDouble("obstacle"),
    ),
    (
        "substrat 1 0.15 ; nourriture 1 1 1 1 ; chimiotropisme 10 ; chimiotropisme 10 ; spore 8 8 0",
        ErreurVariante::EnDouble("chimiotropisme"),
    ),
    // Les manquantes, `substrat` d'abord, avant toute variante invalide.
    ("spore 8 8 0", ErreurVariante::Manquante("substrat")),
    ("substrat 1 0.15", ErreurVariante::Manquante("spore")),
    ("", ErreurVariante::Manquante("substrat")),
    ("moule pave 0 0 0 16 3 15 ; chimiotropisme 10", ErreurVariante::Manquante("substrat")),
    // Le trou d'un tube, puis les fautes de `verifier`.
    (
        "substrat 1 0.15 ; moule pave 0 0 0 9 9 15 ; obstacle 2 3 0 7 7 15 ; spore 0 0 0",
        ErreurVariante::Invalide("moule"),
    ),
    ("substrat 1 0.15 ; obstacle 2 2 0 7 7 15 ; spore 0 0 0", ErreurVariante::Invalide("moule")),
    (
        "substrat 1 0.15 ; moule coquille 0 0 0 9 9 15 2 ; obstacle 2 2 0 7 7 15 ; spore 0 0 0",
        ErreurVariante::Invalide("moule"),
    ),
    ("substrat 1 0.15 ; spore 8 8 0 ; chimiotropisme 10", ErreurVariante::Invalide("chimiotropisme")),
    ("substrat 1 0.15 ; moule pave 0 0 0 3 3 15 ; spore 8 8 0", ErreurVariante::Invalide("spore")),
    ("substrat 1 0.15 ; moule pave 0 0 0 16 3 15 ; spore 1 1 0", ErreurVariante::Invalide("moule")),
    // Trois gouttes, une goutte hors de la cavité.
    (
        "substrat 1 0.15 ; nourriture 1 1 1 1 ; nourriture 1 1 1 1 ; nourriture 1 1 1 1 ; spore 8 8 0",
        ErreurVariante::Invalide("goutte"),
    ),
    (
        "substrat 1 0.15 ; moule pave 0 0 0 3 3 15 ; nourriture 9 9 9 10 ; spore 1 1 0",
        ErreurVariante::Invalide("goutte"),
    ),
];
