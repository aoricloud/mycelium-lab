//! Les données de l'étape 32, communes aux fichiers `etape_32_variante`, `etape_32_tirage` et `etape_32_mesure` : des
//! variantes faites à la main, des lignes du tirage de la graine 2026, des mesures figées et des refus de `lire`. Recopiées à la lettre du
//! cahier du juge : le tirage a été refait à part (en Python, sans le code Rust) et redonne les mêmes lignes ; les
//! mesures sont celles du prototype, rejouées par le juge au bit près.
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
        "mesure 0 1 1 66 85 0.78857421875 25548 6382.57186321797 1.5582450837934496 8.288874017047489 20805 \
         0.0012986730419465107",
    ),
    (
        "substrat 1 0.15 ; spore 8 8 0",
        0,
        5,
        "mesure 0 5 2 - - 0.00146484375 11 3.984631501318701 0.000972810425126636 0 12 0",
    ),
    (
        "substrat 1 0.15 ; spore 8 8 0",
        0,
        18,
        "mesure 0 18 1 89 - 0.219970703125 4948 1494.3172468766506 0.3648235466007448 0.718310120519746 2651 \
         0.00048069452589209077",
    ),
    (
        "substrat 1 0.15 ; spore 8 8 0",
        0,
        117,
        "mesure 0 117 1 80 100 0.510498046875 11949 3554.1217243724973 0.8677054991143792 1.6862171182019665 7009 \
         0.00047443988950594503",
    ),
    (
        "substrat 0.58 0.15 ; moule pave 1 0 0 10 15 15 ; obstacle 5 4 0 6 11 15 ; spore 10 14 1",
        9,
        1,
        "mesure 9 1 1 100 - 0.17317708333333334 2426 564.7669996220429 0.24512456580817835 0.18231577363762597 1201 \
         0.0003228159112689596",
    ),
    (
        "substrat 0.58 0.15 ; moule pave 1 0 0 10 15 15 ; obstacle 5 4 0 6 11 15 ; spore 10 14 1",
        9,
        3,
        "mesure 9 3 2 - - 0.001736111111111111 7 2.3555568973557013 0.001022377125588412 0 5 0",
    ),
    (
        "substrat 1.59 0.15 ; moule pave 0 7 0 3 9 15 ; nourriture 1 9 1 100 ; nourriture 1 9 8 850 ; spore 1 9 10",
        18,
        1,
        "mesure 18 1 1 38 26 0.921875 3711 1251.2959154922842 6.517166226522313 17.484979540528418 3974 \
         0.013973496855577512",
    ),
    (
        "substrat 1.29 0.15 ; moule coquille 4 4 0 14 11 15 2 ; spore 7 4 1",
        8,
        1,
        "mesure 8 1 1 59 64 0.8731343283582089 12243 2542.4822915264194 2.371718555528376 22.326571288035197 11919 \
         0.008781406801709163",
    ),
    (
        "substrat 1.29 0.15 ; moule coquille 4 4 0 14 11 15 2 ; spore 7 4 1",
        8,
        3,
        "mesure 8 3 2 - - 0.0037313432835820895 8 2.958880571123248 0.002760149786495567 0 8 0",
    ),
    (
        "substrat 1.46 0.15 ; moule pave 5 5 0 7 14 15 ; spore 5 6 10",
        145,
        4,
        "mesure 145 4 1 30 34 0.9291666666666667 6643 1357.8532154897161 2.828860865603575 11.59283852068339 6543 \
         0.008537622762488638",
    ),
    (
        "substrat 1.69 0.15 ; nourriture 0 14 1 650 ; nourriture 6 3 2 350 ; spore 4 0 11 ; chimiotropisme 10",
        900,
        2,
        "mesure 900 2 1 100 - 0.377197265625 9943 3539.6782079057284 0.8641792499769845 0.10735793425907048 5286 \
         0.000030329857109409228",
    ),
    (
        "substrat 0.7 0.15 ; moule pave 1 0 0 12 9 15 ; obstacle 3 2 0 10 7 15 ; nourriture 2 4 9 850 ; spore 12 1 12",
        901,
        2,
        "mesure 901 2 2 - - 0.0026041666666666665 7 2.4430591960261414 0.002120711107661581 0 0 0",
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
