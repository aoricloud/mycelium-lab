//! Étape 33 (marche 5) : le classement de la recherche de la pièce pour la raideur, lu par le pont
//! (`src/vitrine_recherche.rs`), et ses nombres figés.
//!
//! Le fichier tient en six tests :
//!
//! 1. `l_extrait_est_tire_du_fichier_de_la_recherche_au_caractere_pres` : `references/recherche-raideur.txt` est un
//!    extrait de `references/recherche-piece.txt` pour la raideur (en-tête, 283 lignes de la variante 0, des cinq
//!    variantes de la sélection et de leur ligne `selection raideur`), au caractère près et dans l'ordre.
//! 2. `le_pont_lit_le_classement_comme_la_recherche_le_calcule` : les bilans de la recherche classent les six lignes
//!    dans l'ordre de la sélection puis 0 ; chaque lecture du pont (`mycelium_recherche_*`) rend, au bit près, ce que
//!    la recherche calcule depuis le fichier entier, et `NaN` ou `u32::MAX` hors de portée ; la scène 9 est la ligne
//!    5 (variante 0), la scène 10 la ligne 4 (variante 77).
//! 3. `les_nombres_du_classement_sont_figes` : les six variantes, leurs médianes de la recherche et neuves, leurs
//!    comptes de graines qui relient, leurs supériorités, les extrêmes de la variante 77 et ce que la page arrondit
//!    sont figés au bit.
//! 4. `les_nombres_du_classement_se_refont_sans_le_code_de_la_recherche` : l'extrait (34613 octets, son SHA-256) et
//!    les nombres du pont (médianes, comptes d'issues, minimum, paires gagnées et égales contre la variante 0,
//!    supériorité) se refont depuis les lignes `mesure` du fichier entier, sans `bilan`, `classer`, `superiorite` ni
//!    `lire_mesure`.
//! 5. `ce_que_la_page_dit_du_classement_est_dans_les_fichiers` : le fichier entier a 241 lignes `variante ` ; les six
//!    variantes classées ont leurs graines (1 à 6, puis 101 à 140), sont sans chimiotropisme, les cinq premières
//!    sont des tubes de substrat > 1 avec deux gouttes, la sixième est `Variante::ordinaire()`, seule la 77 a toutes
//!    ses mesures neuves à l'issue 1, et la première est la 101 (8 mesures neuves sans l'issue 1).
//! 6. `un_extrait_mal_ecrit_est_refuse` : un extrait bien écrit se lit (une ligne, la sélection, une mesure par
//!    partie, un `relient`), et onze textes mal écrits rendent `Ligne(n)` ou `Incomplet` comme le contrat le dit.
//!
//! Ce fichier lit les fichiers du dépôt sur le disque, jamais par `include_str!`. Il n'emploie, parmi les fonctions
//! de `f64`, que `+`, `*`, `/`, `min`, `round`, `to_bits` et `total_cmp` (et les comparaisons).

use std::path::Path;

use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::recherche::{
    Bilan, Critere, Mesure, Moule, Variante, bilan, classer, lire, lire_mesure, superiorite,
};
use mycelium_lab::vitrine_recherche::{
    ErreurExtrait, classement, lire_extrait, mycelium_recherche_bilan, mycelium_recherche_ligne_de_la_scene,
    mycelium_recherche_lignes, mycelium_recherche_piece, mycelium_recherche_superiorite, mycelium_recherche_variante,
};

/// Le texte d'un fichier du dépôt, lu sur le disque ; panique avec son chemin s'il ne se lit pas.
fn lire_fichier(chemin: &str) -> String {
    let chemin_complet = Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin);
    std::fs::read_to_string(&chemin_complet).unwrap_or_else(|erreur| panic!("{} : {erreur}", chemin_complet.display()))
}

/// Un `usize` en `u32`, ramené à `u32::MAX` s'il le dépasse (la règle du pont).
fn en_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Les numéros de la ligne `selection raideur ` de `references/recherche-piece.txt`, dans son ordre.
fn selection() -> Vec<usize> {
    let texte = lire_fichier("references/recherche-piece.txt");
    let ligne = texte
        .lines()
        .find(|ligne| ligne.starts_with("selection raideur "))
        .unwrap_or_else(|| panic!("references/recherche-piece.txt : aucune ligne « selection raideur »"));
    let numeros: Vec<usize> = ligne
        .split_whitespace()
        .skip(2)
        .map(|mot| mot.parse().unwrap_or_else(|erreur| panic!("{ligne} : le numéro « {mot} » : {erreur}")))
        .collect();
    assert!(!numeros.is_empty(), "la ligne « {ligne} » n'a aucun numéro");
    numeros
}

/// Une ligne du classement attendue, relue depuis `references/recherche-piece.txt`.
struct Attendue {
    numero: usize,
    variante: Variante,
    recherche: Vec<Mesure>,
    neuves: Vec<Mesure>,
}

/// Les six lignes attendues, dans l'ordre de la sélection puis 0, avec leurs mesures de la recherche et neuves,
/// relues par `lire` et `lire_mesure` du fichier entier.
fn attendues() -> Vec<Attendue> {
    let texte = lire_fichier("references/recherche-piece.txt");
    let lignes: Vec<&str> = texte.lines().collect();
    let premiere_selection = lignes
        .iter()
        .position(|ligne| ligne.starts_with("selection "))
        .unwrap_or_else(|| panic!("references/recherche-piece.txt : aucune ligne « selection »"));
    let numeros: Vec<usize> = selection().into_iter().chain(std::iter::once(0)).collect();
    let mut lignes_attendues: Vec<Attendue> = Vec::with_capacity(numeros.len());
    for &numero in &numeros {
        let prefixe = format!("variante {numero} ");
        let ligne = lignes
            .iter()
            .copied()
            .find(|ligne| ligne.starts_with(&prefixe))
            .unwrap_or_else(|| panic!("variante {numero} : aucune ligne « {prefixe}… »"));
        let suite = &ligne[prefixe.len()..];
        let variante = lire(suite).unwrap_or_else(|erreur| panic!("variante {numero} : « {suite} » : {erreur:?}"));
        lignes_attendues.push(Attendue { numero, variante, recherche: Vec::new(), neuves: Vec::new() });
    }
    for (indice, &ligne) in lignes.iter().enumerate() {
        if !ligne.starts_with("mesure ") {
            continue;
        }
        let (numero, mesure) = lire_mesure(ligne).unwrap_or_else(|| {
            panic!("references/recherche-piece.txt, ligne {} : « {ligne} » ne se relit pas", indice + 1)
        });
        let Some(rang) = numeros.iter().position(|&n| n == numero) else {
            continue;
        };
        if indice < premiere_selection {
            lignes_attendues[rang].recherche.push(mesure);
        } else {
            lignes_attendues[rang].neuves.push(mesure);
        }
    }
    lignes_attendues
}

/// Les raideurs d'une liste de mesures, dans son ordre : [`Critere::Raideur`] par [`Critere::valeur`].
fn raideurs(mesures: &[Mesure]) -> Vec<f64> {
    mesures.iter().map(|mesure| Critere::Raideur.valeur(mesure)).collect()
}

/// Les dix champs d'un bilan et de ses mesures, comme `mycelium_recherche_bilan` les rend : les huit champs du
/// bilan, la graine de la première mesure et celle de la dernière.
fn champs(bilan: &Bilan, mesures: &[Mesure]) -> [f64; 10] {
    [
        bilan.graines as f64,
        bilan.mediane,
        bilan.q1,
        bilan.q3,
        bilan.min,
        bilan.max,
        bilan.relient as f64,
        bilan.refus as f64,
        mesures.first().map_or(f64::NAN, |mesure| mesure.graine as f64),
        mesures.last().map_or(f64::NAN, |mesure| mesure.graine as f64),
    ]
}

/// Ce que la variante change de la pièce, comme `mycelium_recherche_piece` le rend : 0 plein, 1 colonne,
/// 2 coquille, 3 tube ; `x0`, `y0`, `x1`, `y1` ; l'épaisseur ; `substrat` ; le nombre de gouttes ; `NaN` pour un champ
/// que le moule n'a pas.
fn piece(variante: &Variante) -> [f64; 8] {
    let (forme, pave, epaisseur) = match variante.moule {
        Moule::Plein => (0, None, None),
        Moule::Colonne { x0, y0, x1, y1 } => (1, Some([x0, y0, x1, y1]), None),
        Moule::Coquille { x0, y0, x1, y1, epaisseur } => (2, Some([x0, y0, x1, y1]), Some(epaisseur)),
        Moule::Tube { x0, y0, x1, y1, epaisseur } => (3, Some([x0, y0, x1, y1]), Some(epaisseur)),
    };
    [
        f64::from(forme),
        pave.map_or(f64::NAN, |pave| f64::from(pave[0])),
        pave.map_or(f64::NAN, |pave| f64::from(pave[1])),
        pave.map_or(f64::NAN, |pave| f64::from(pave[2])),
        pave.map_or(f64::NAN, |pave| f64::from(pave[3])),
        epaisseur.map_or(f64::NAN, f64::from),
        variante.substrat,
        variante.gouttes.len() as f64,
    ]
}

/// La médiane des valeurs triées par `f64::total_cmp` : celle du milieu, ou `(a + b) / 2.0` des deux du milieu.
fn mediane_a_part(valeurs: &[f64]) -> f64 {
    assert!(!valeurs.is_empty(), "mediane_a_part d'une liste vide");
    let mut triees = valeurs.to_vec();
    triees.sort_by(f64::total_cmp);
    let n = triees.len();
    if n % 2 == 1 { triees[n / 2] } else { (triees[n / 2 - 1] + triees[n / 2]) / 2.0 }
}

/// Les mesures d'une ligne du classement relues directement dans `references/recherche-piece.txt` : la variante, ses
/// raideurs de la recherche et ses mesures neuves `(graine, issue, raideur)`.
struct MesuresBrutes {
    variante: usize,
    recherche: Vec<f64>,
    neuves: Vec<(u64, u32, f64)>,
}

/// Les raideurs de la recherche et les mesures neuves `(graine, issue, raideur)` de la variante, lues ligne à ligne
/// dans `references/recherche-piece.txt` sans `lire_mesure`.
fn raideurs_et_issues(lignes: &[&str], position_selection: usize, variante: usize) -> (Vec<f64>, Vec<(u64, u32, f64)>) {
    let prefixe = format!("mesure {variante} ");
    let mut recherche = Vec::new();
    let mut neuves = Vec::new();
    for (indice, &ligne) in lignes.iter().enumerate() {
        if !ligne.starts_with(&prefixe) {
            continue;
        }
        let mots: Vec<&str> = ligne.split(' ').collect();
        assert_eq!(mots.len(), 13, "variante {variante}, ligne {} : 13 mots attendus, {}", indice + 1, mots.len());
        let graine: u64 = mots[2].parse().unwrap_or_else(|erreur| {
            panic!("variante {variante}, ligne {} : graine « {} » : {erreur}", indice + 1, mots[2])
        });
        let issue: u32 = mots[3].parse().unwrap_or_else(|erreur| {
            panic!("variante {variante}, ligne {} : issue « {} » : {erreur}", indice + 1, mots[3])
        });
        let raideur: f64 = if mots[10] == "-" {
            0.0
        } else {
            mots[10].parse().unwrap_or_else(|erreur| {
                panic!("variante {variante}, ligne {} : raideur « {} » : {erreur}", indice + 1, mots[10])
            })
        };
        if indice < position_selection {
            recherche.push(raideur);
        } else {
            neuves.push((graine, issue, raideur));
        }
    }
    assert_eq!(recherche.len(), 6, "variante {variante} : {} mesures de la recherche", recherche.len());
    assert_eq!(neuves.len(), 40, "variante {variante} : {} mesures neuves", neuves.len());
    (recherche, neuves)
}

/// Les nombres que la page arrondit pour la supériorité sur la ligne 5 : `(superiorite(i, 5) * 100.0).round()`.
fn arrondis_de_la_page() -> Vec<f64> {
    vec![82.0, 82.0, 89.0, 88.0, 100.0]
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn l_extrait_est_tire_du_fichier_de_la_recherche_au_caractere_pres() {
    let extrait = lire_fichier("references/recherche-raideur.txt");
    let entier = lire_fichier("references/recherche-piece.txt");
    assert!(extrait.ends_with('\n'), "references/recherche-raideur.txt finit par un saut de ligne");
    assert!(!extrait.contains('\r'), "references/recherche-raideur.txt ne contient pas de retour chariot");
    assert!(!extrait.contains("\n\n"), "references/recherche-raideur.txt ne contient pas de ligne vide");

    let lignes_extrait: Vec<&str> = extrait.lines().collect();
    let entete = lignes_extrait.iter().take_while(|ligne| ligne.starts_with("# ")).count();
    assert!(entete >= 1, "references/recherche-raideur.txt : aucune ligne d'en-tête « # »");
    assert!(
        lignes_extrait[0].contains("references/recherche-piece.txt"),
        "la première ligne d'en-tête « {} » ne nomme pas references/recherche-piece.txt",
        lignes_extrait[0]
    );
    for (indice, ligne) in lignes_extrait.iter().enumerate().skip(entete) {
        assert!(
            !ligne.starts_with('#'),
            "references/recherche-raideur.txt, ligne {} : commentaire après l'en-tête « {ligne} »",
            indice + 1
        );
    }

    let numeros = selection();
    let mut lignes_du_fichier: Vec<&str> = Vec::new();
    for ligne in entier.lines() {
        let mots: Vec<&str> = ligne.split(' ').collect();
        let retenue = match mots.as_slice() {
            ["variante" | "mesure", numero, ..] => {
                numero.parse::<usize>().is_ok_and(|numero| numero == 0 || numeros.contains(&numero))
            }
            ["selection", "raideur", ..] => true,
            _ => false,
        };
        if retenue {
            lignes_du_fichier.push(ligne);
        }
    }
    assert_eq!(lignes_du_fichier.len(), 283, "les lignes du fichier entier qui appartiennent à l'extrait");
    let lignes_attendues = &lignes_extrait[entete..];
    assert_eq!(
        lignes_du_fichier.len(),
        lignes_attendues.len(),
        "283 lignes attendues dans l'extrait après son en-tête"
    );
    for (indice, (du_fichier, de_l_extrait)) in lignes_du_fichier.iter().zip(lignes_attendues).enumerate() {
        assert_eq!(
            du_fichier,
            de_l_extrait,
            "ligne {} après l'en-tête : le fichier entier et l'extrait diffèrent",
            indice + 1
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn le_pont_lit_le_classement_comme_la_recherche_le_calcule() {
    let a = attendues();
    assert_eq!(a.len(), 6, "les lignes attendues du classement");
    let bilans: Vec<Bilan> = a
        .iter()
        .map(|ligne| {
            bilan(ligne.numero, &ligne.recherche, Critere::Raideur)
                .unwrap_or_else(|| panic!("variante {} : bilan de la recherche absent", ligne.numero))
        })
        .collect();
    assert_eq!(classer(&bilans, Critere::Raideur), vec![0, 1, 2, 3, 4, 5], "les six bilans de la recherche classés");
    assert_eq!(classement().selection, selection(), "la sélection du classement embarqué");
    assert_eq!(mycelium_recherche_lignes(), 6, "le nombre de lignes du pont");

    let raideurs_des_lignes: Vec<Vec<f64>> = a.iter().map(|ligne| raideurs(&ligne.neuves)).collect();
    for (i, ligne) in a.iter().enumerate() {
        let i_u32 = en_u32(i);
        assert_eq!(
            mycelium_recherche_variante(i_u32),
            en_u32(ligne.numero),
            "ligne {i} : le numéro de la variante {}",
            ligne.numero
        );
        let piece_attendue = piece(&ligne.variante);
        for (k, &attendue) in piece_attendue.iter().enumerate() {
            let obtenue = mycelium_recherche_piece(i_u32, en_u32(k));
            assert_eq!(
                obtenue.to_bits(),
                attendue.to_bits(),
                "ligne {i}, variante {}, pièce, champ {k} : {obtenue} contre {attendue}",
                ligne.numero
            );
        }
        let obtenue_hors_portee = mycelium_recherche_piece(i_u32, 8);
        assert_eq!(
            obtenue_hors_portee.to_bits(),
            f64::NAN.to_bits(),
            "ligne {i}, variante {}, pièce, champ 8 : {obtenue_hors_portee}",
            ligne.numero
        );
        for (partie, mesures) in [(0u32, &ligne.recherche), (1u32, &ligne.neuves)] {
            let b = bilan(ligne.numero, mesures, Critere::Raideur)
                .unwrap_or_else(|| panic!("ligne {i}, variante {}, partie {partie} : bilan absent", ligne.numero));
            let attendus = champs(&b, mesures);
            for (k, &attendue) in attendus.iter().enumerate() {
                let obtenue = mycelium_recherche_bilan(i_u32, partie, en_u32(k));
                assert_eq!(
                    obtenue.to_bits(),
                    attendue.to_bits(),
                    "ligne {i}, variante {}, partie {partie}, bilan, champ {k} : {obtenue} contre {attendue}",
                    ligne.numero
                );
            }
            for k in [10u32, u32::MAX] {
                let obtenue = mycelium_recherche_bilan(i_u32, partie, k);
                assert_eq!(
                    obtenue.to_bits(),
                    f64::NAN.to_bits(),
                    "ligne {i}, variante {}, partie {partie}, champ {k} hors de portée : {obtenue}",
                    ligne.numero
                );
            }
        }
        let obtenue_partie = mycelium_recherche_bilan(i_u32, 2, 0);
        assert_eq!(
            obtenue_partie.to_bits(),
            f64::NAN.to_bits(),
            "ligne {i}, variante {}, partie 2 : {obtenue_partie}",
            ligne.numero
        );
        for (j, (autre, raideurs_j)) in a.iter().zip(&raideurs_des_lignes).enumerate() {
            let attendue = superiorite(&raideurs_des_lignes[i], raideurs_j, Critere::Raideur.sens());
            let obtenue = mycelium_recherche_superiorite(i_u32, en_u32(j));
            assert_eq!(
                obtenue.to_bits(),
                attendue.to_bits(),
                "ligne {i}, variante {}, supériorité sur la ligne {j}, variante {} : {obtenue} contre {attendue}",
                ligne.numero,
                autre.numero
            );
        }
    }

    for i in [6u32, u32::MAX] {
        assert_eq!(mycelium_recherche_variante(i), u32::MAX, "ligne {i} hors de portée : numéro");
        let piece_hors_portee = mycelium_recherche_piece(i, 0);
        assert_eq!(
            piece_hors_portee.to_bits(),
            f64::NAN.to_bits(),
            "ligne {i} hors de portée, pièce : {piece_hors_portee}"
        );
        let bilan_hors_portee = mycelium_recherche_bilan(i, 0, 1);
        assert_eq!(
            bilan_hors_portee.to_bits(),
            f64::NAN.to_bits(),
            "ligne {i} hors de portée, bilan : {bilan_hors_portee}"
        );
        let sup_gauche = mycelium_recherche_superiorite(i, 0);
        assert_eq!(
            sup_gauche.to_bits(),
            f64::NAN.to_bits(),
            "ligne {i} hors de portée, supériorité sur 0 : {sup_gauche}"
        );
        let sup_droite = mycelium_recherche_superiorite(0, i);
        assert_eq!(
            sup_droite.to_bits(),
            f64::NAN.to_bits(),
            "ligne 0, supériorité sur {i} hors de portée : {sup_droite}"
        );
    }

    for scene in 0u32..=12 {
        let attendue = match scene {
            9 => 5,
            10 => 4,
            _ => u32::MAX,
        };
        assert_eq!(mycelium_recherche_ligne_de_la_scene(scene), attendue, "scène {scene} : la ligne du classement");
    }
    assert_eq!(mycelium_recherche_ligne_de_la_scene(u32::MAX), u32::MAX, "scène u32::MAX : la ligne du classement");
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn les_nombres_du_classement_sont_figes() {
    let attendus: [(u32, f64, f64, f64, f64); 6] = [
        (101, 49.55567419305751, 47.15815362765231, 32.0, 0.815625),
        (48, 45.311152793004155, 34.9493576615029, 32.0, 0.819375),
        (141, 43.81467984920617, 43.77334434552002, 35.0, 0.8875),
        (215, 43.57147799159861, 41.88132147596486, 36.0, 0.8775),
        (77, 41.61488154571917, 41.71653695724786, 40.0, 1.0),
        (0, 10.649635873354873, 10.536862873316077, 32.0, 0.5),
    ];
    assert_eq!(attendus.len(), 6, "six lignes figées");
    for (i, &(variante, mediane_recherche, mediane_neuve, relient, superiorite_sur_5)) in attendus.iter().enumerate() {
        let i_u32 = en_u32(i);
        assert_eq!(mycelium_recherche_variante(i_u32), variante, "ligne {i} : variante {variante}");
        let obtenue = mycelium_recherche_bilan(i_u32, 0, 1);
        assert_eq!(
            obtenue.to_bits(),
            mediane_recherche.to_bits(),
            "ligne {i}, variante {variante} : médiane de la recherche {obtenue} contre {mediane_recherche}"
        );
        let obtenue = mycelium_recherche_bilan(i_u32, 1, 1);
        assert_eq!(
            obtenue.to_bits(),
            mediane_neuve.to_bits(),
            "ligne {i}, variante {variante} : médiane neuve {obtenue} contre {mediane_neuve}"
        );
        let obtenue = mycelium_recherche_bilan(i_u32, 1, 6);
        assert_eq!(
            obtenue.to_bits(),
            relient.to_bits(),
            "ligne {i}, variante {variante} : graines neuves qui relient {obtenue} contre {relient}"
        );
        let obtenue = mycelium_recherche_superiorite(i_u32, 5);
        assert_eq!(
            obtenue.to_bits(),
            superiorite_sur_5.to_bits(),
            "ligne {i}, variante {variante} : supériorité sur la ligne 5 {obtenue} contre {superiorite_sur_5}"
        );
        for (partie, champ, attendue) in [(0u32, 0u32, 6.0f64), (1, 0, 40.0), (1, 7, 0.0)] {
            let obtenue = mycelium_recherche_bilan(i_u32, partie, champ);
            assert_eq!(
                obtenue.to_bits(),
                attendue.to_bits(),
                "ligne {i}, variante {variante}, partie {partie}, champ {champ} : {obtenue} contre {attendue}"
            );
        }
    }

    let minimum = mycelium_recherche_bilan(4, 1, 4);
    assert_eq!(minimum.to_bits(), 27.717767599101897f64.to_bits(), "ligne 4 (variante 77), minimum neuve : {minimum}");
    let sup_0_4 = mycelium_recherche_superiorite(0, 4);
    assert_eq!(sup_0_4.to_bits(), 0.5825f64.to_bits(), "ligne 0 sur ligne 4 : supériorité {sup_0_4}");
    for (partie, champ, attendue) in [(0u32, 8u32, 1.0f64), (0, 9, 6.0), (1, 8, 101.0), (1, 9, 140.0)] {
        let obtenue = mycelium_recherche_bilan(4, partie, champ);
        assert_eq!(
            obtenue.to_bits(),
            attendue.to_bits(),
            "ligne 4 (variante 77), partie {partie}, champ {champ} : {obtenue} contre {attendue}"
        );
    }

    let x = mycelium_recherche_bilan(0, 1, 1);
    let arrondi = (x * 10.0).round();
    assert_eq!(
        arrondi.to_bits(),
        472.0f64.to_bits(),
        "page, ligne 0, médiane neuve × 10 arrondie : {x} donne {arrondi}"
    );
    let x = mycelium_recherche_bilan(4, 1, 1);
    let arrondi = (x * 10.0).round();
    assert_eq!(
        arrondi.to_bits(),
        417.0f64.to_bits(),
        "page, ligne 4, médiane neuve × 10 arrondie : {x} donne {arrondi}"
    );
    let x = mycelium_recherche_bilan(4, 1, 4);
    let arrondi = (x * 10.0).round();
    assert_eq!(
        arrondi.to_bits(),
        277.0f64.to_bits(),
        "page, ligne 4, minimum neuve × 10 arrondie : {x} donne {arrondi}"
    );
    assert!(x >= 27.7, "page, ligne 4, minimum neuve {x} doit être au moins 27.7");

    let attendus_page = arrondis_de_la_page();
    assert_eq!(attendus_page.len(), 5, "cinq arrondis de la page");
    for (i, &attendu) in attendus_page.iter().enumerate() {
        let obtenu = (mycelium_recherche_superiorite(en_u32(i), 5) * 100.0).round();
        assert_eq!(
            obtenu.to_bits(),
            attendu.to_bits(),
            "page, supériorité de la ligne {i} sur la ligne 5 × 100 arrondie : {obtenu} contre {attendu}"
        );
    }
    let arrondi = (mycelium_recherche_superiorite(0, 4) * 100.0).round();
    assert_eq!(
        arrondi.to_bits(),
        58.0f64.to_bits(),
        "page, supériorité de la ligne 0 sur la ligne 4 × 100 arrondie : {arrondi}"
    );

    let attendues_superiorites = [0.725f64, 0.58625, 0.585625, 0.5825];
    assert_eq!(attendues_superiorites.len(), 4, "quatre supériorités de la ligne 0");
    for (j, attendue) in (1u32..=4).zip(attendues_superiorites) {
        let obtenue = mycelium_recherche_superiorite(0, j);
        assert_eq!(
            obtenue.to_bits(),
            attendue.to_bits(),
            "supériorité de la ligne 0 sur la ligne {j} : {obtenue} contre {attendue}"
        );
        assert!(obtenue > 0.5, "supériorité de la ligne 0 sur la ligne {j} : {obtenue} doit être > 0.5");
        assert!(obtenue < 0.75, "supériorité de la ligne 0 sur la ligne {j} : {obtenue} doit être < 0.75");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn les_nombres_du_classement_se_refont_sans_le_code_de_la_recherche() {
    let extrait = lire_fichier("references/recherche-raideur.txt");
    assert_eq!(extrait.len(), 34613, "octets de references/recherche-raideur.txt");
    assert_eq!(
        sha256_hex(extrait.as_bytes()),
        "b200f2035621c5a759cc34f6d1523505a2469afe3600051a2da3aaf59508689d",
        "SHA-256 de references/recherche-raideur.txt"
    );

    let texte = lire_fichier("references/recherche-piece.txt");
    let lignes: Vec<&str> = texte.lines().collect();
    let position_selection = lignes
        .iter()
        .position(|ligne| ligne.starts_with("selection "))
        .unwrap_or_else(|| panic!("references/recherche-piece.txt : aucune ligne « selection »"));
    let paires_attendues: [(usize, usize, usize); 6] =
        [(101, 1273, 64), (48, 1279, 64), (141, 1400, 40), (215, 1388, 32), (77, 1600, 0), (0, 752, 96)];
    assert_eq!(paires_attendues.len(), 6, "six lignes à refaire");
    let donnees: Vec<MesuresBrutes> = paires_attendues
        .iter()
        .map(|&(variante, _, _)| {
            let (recherche, neuves) = raideurs_et_issues(&lignes, position_selection, variante);
            MesuresBrutes { variante, recherche, neuves }
        })
        .collect();
    let raideurs_de_0: Vec<f64> = donnees
        .iter()
        .find(|ligne| ligne.variante == 0)
        .map(|ligne| ligne.neuves.iter().map(|&(_, _, raideur)| raideur).collect())
        .unwrap_or_else(|| panic!("variante 0 : aucune mesure neuve"));
    assert_eq!(raideurs_de_0.len(), 40, "variante 0 : les mesures neuves");

    let mut medianes_recherche = Vec::new();
    for (i, ligne) in donnees.iter().enumerate() {
        let variante = ligne.variante;
        let recherche = &ligne.recherche;
        let neuves = &ligne.neuves;
        let i_u32 = en_u32(i);
        let mediane_recherche = mediane_a_part(recherche);
        let obtenue = mycelium_recherche_bilan(i_u32, 0, 1);
        assert_eq!(
            obtenue.to_bits(),
            mediane_recherche.to_bits(),
            "ligne {i}, variante {variante} : médiane de la recherche {obtenue} contre {mediane_recherche}"
        );
        medianes_recherche.push(mediane_recherche);

        let raideurs_neuves: Vec<f64> = neuves.iter().map(|&(_, _, raideur)| raideur).collect();
        let mediane_neuve = mediane_a_part(&raideurs_neuves);
        let obtenue = mycelium_recherche_bilan(i_u32, 1, 1);
        assert_eq!(
            obtenue.to_bits(),
            mediane_neuve.to_bits(),
            "ligne {i}, variante {variante} : médiane neuve {obtenue} contre {mediane_neuve}"
        );
        let relient = neuves.iter().filter(|&&(_, issue, _)| issue == 1).count();
        let obtenue = mycelium_recherche_bilan(i_u32, 1, 6);
        assert_eq!(
            obtenue.to_bits(),
            (relient as f64).to_bits(),
            "ligne {i}, variante {variante} : {obtenue} graines neuves qui relient contre {relient}"
        );
        let plus_petite = raideurs_neuves.iter().copied().fold(f64::INFINITY, f64::min);
        let obtenue = mycelium_recherche_bilan(i_u32, 1, 4);
        assert_eq!(
            obtenue.to_bits(),
            plus_petite.to_bits(),
            "ligne {i}, variante {variante} : minimum neuve {obtenue} contre {plus_petite}"
        );
        for (indice, &(graine, issue, raideur)) in neuves.iter().enumerate() {
            assert_eq!(
                issue == 1,
                raideur > 0.0,
                "ligne {i}, variante {variante}, mesure neuve {indice}, graine {graine} : issue {issue}, raideur {raideur}"
            );
        }

        let (_, gagnees_attendues, egales_attendues) = paires_attendues[i];
        let mut gagnees = 0usize;
        let mut egales = 0usize;
        for &x in &raideurs_neuves {
            for &y in &raideurs_de_0 {
                if x > y {
                    gagnees += 1;
                } else if x == y {
                    egales += 1;
                }
            }
        }
        assert_eq!(
            raideurs_neuves.len() * raideurs_de_0.len(),
            1600,
            "ligne {i}, variante {variante} : nombre de paires avec la variante 0"
        );
        assert_eq!(gagnees, gagnees_attendues, "ligne {i}, variante {variante} : paires gagnées sur la variante 0");
        assert_eq!(egales, egales_attendues, "ligne {i}, variante {variante} : paires égales à la variante 0");
        let demis = u32::try_from(2 * gagnees + egales)
            .unwrap_or_else(|erreur| panic!("ligne {i}, variante {variante} : nombre de demis : {erreur}"));
        let attendue = f64::from(demis) / 3200.0;
        let obtenue = mycelium_recherche_superiorite(i_u32, 5);
        assert_eq!(
            obtenue.to_bits(),
            attendue.to_bits(),
            "ligne {i}, variante {variante} : supériorité sur la ligne 5 {obtenue} contre {attendue}"
        );
    }
    assert_eq!(medianes_recherche.len(), 6, "les six médianes de la recherche");
    for (i, paire) in medianes_recherche.windows(2).enumerate() {
        assert!(
            paire[0] > paire[1],
            "médianes de la recherche non strictement décroissantes aux lignes {} (variante {}) et {} (variante {}) : {} puis {}",
            i,
            paires_attendues[i].0,
            i + 1,
            paires_attendues[i + 1].0,
            paire[0],
            paire[1]
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn ce_que_la_page_dit_du_classement_est_dans_les_fichiers() {
    let texte = lire_fichier("references/recherche-piece.txt");
    let lignes_variante = texte.lines().filter(|ligne| ligne.starts_with("variante ")).count();
    assert_eq!(lignes_variante, 241, "lignes « variante » de references/recherche-piece.txt");

    let a = attendues();
    assert_eq!(a.len(), 6, "les six lignes attendues du classement");
    for (i, ligne) in a.iter().enumerate() {
        let graines_recherche: Vec<u64> = ligne.recherche.iter().map(|mesure| mesure.graine).collect();
        let attendues_recherche: Vec<u64> = (1..=6u64).collect();
        assert_eq!(
            graines_recherche, attendues_recherche,
            "ligne {i}, variante {} : graines de la recherche",
            ligne.numero
        );
        let graines_neuves: Vec<u64> = ligne.neuves.iter().map(|mesure| mesure.graine).collect();
        let attendues_neuves: Vec<u64> = (101..=140u64).collect();
        assert_eq!(graines_neuves, attendues_neuves, "ligne {i}, variante {} : graines neuves", ligne.numero);
        assert!(!ligne.variante.chimiotropisme, "ligne {i}, variante {} : le chimiotropisme est allumé", ligne.numero);
    }
    for (i, ligne) in a.iter().enumerate().take(5) {
        assert!(
            matches!(ligne.variante.moule, Moule::Tube { .. }),
            "ligne {i}, variante {} : le moule {:?} n'est pas un tube",
            ligne.numero,
            ligne.variante.moule
        );
        assert!(
            ligne.variante.substrat > 1.0,
            "ligne {i}, variante {} : le substrat {} n'est pas > 1.0",
            ligne.numero,
            ligne.variante.substrat
        );
        assert_eq!(ligne.variante.gouttes.len(), 2, "ligne {i}, variante {} : le nombre de gouttes", ligne.numero);
    }
    assert_eq!(a[5].variante, Variante::ordinaire(), "ligne 5, variante {} : la variante ordinaire", a[5].numero);
    let toutes_relient: Vec<usize> = a
        .iter()
        .take(5)
        .filter(|ligne| ligne.neuves.iter().all(|mesure| mesure.issue == 1))
        .map(|ligne| ligne.numero)
        .collect();
    assert_eq!(toutes_relient, vec![77], "les variantes des cinq dont toutes les mesures neuves ont l'issue 1");
    assert_eq!(a[0].numero, 101, "la première variante du classement est la 101");
    let sans_issue_1 = a[0].neuves.iter().filter(|mesure| mesure.issue != 1).count();
    assert_eq!(sans_issue_1, 8, "variante 101 : les mesures neuves sans l'issue 1");
}

#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn un_extrait_mal_ecrit_est_refuse() {
    let variante = "variante 0 substrat 1 0.15 ; spore 8 8 0";
    let mesure = "mesure 0 1 2 - - 0.5 10 12.5 1 0 3 0";
    let neuve = "mesure 0 101 1 50 60 0.75 10 12.5 1 2.5 3 0.2";

    let bon = format!("# en-tête\n{variante}\n{mesure}\nselection raideur 0\n{neuve}\n");
    let classement = match lire_extrait(&bon) {
        Ok(classement) => classement,
        Err(erreur) => panic!("l'extrait bien écrit est refusé : {erreur:?}"),
    };
    assert_eq!(classement.lignes.len(), 1, "l'extrait bien écrit : nombre de lignes");
    assert_eq!(classement.selection, vec![0], "l'extrait bien écrit : la sélection");
    let ligne = classement.lignes.first().unwrap_or_else(|| panic!("l'extrait bien écrit : aucune ligne"));
    assert_eq!(ligne.recherche.len(), 1, "l'extrait bien écrit : mesures de la recherche");
    assert_eq!(ligne.neuves.len(), 1, "l'extrait bien écrit : mesures neuves");
    assert_eq!(ligne.bilan_neuves.relient, 1, "l'extrait bien écrit : graines neuves qui relient");

    let refuses: Vec<(String, ErreurExtrait)> = vec![
        (format!("{variante}\nmesure 0 1\n"), ErreurExtrait::Ligne(2)),
        (format!("{variante}\n{variante}\n"), ErreurExtrait::Ligne(2)),
        ("variante 0 substrat 1 0.15\n".to_string(), ErreurExtrait::Ligne(1)),
        ("variante zero substrat 1 0.15 ; spore 8 8 0\n".to_string(), ErreurExtrait::Ligne(1)),
        (format!("{mesure}\n"), ErreurExtrait::Ligne(1)),
        (format!("{variante}\nselection remplissage 0\n"), ErreurExtrait::Ligne(2)),
        (format!("{variante}\nselection raideur 0\nselection raideur 0\n"), ErreurExtrait::Ligne(3)),
        (format!("{variante}\nselection raideur zero\n"), ErreurExtrait::Ligne(2)),
        (format!("{variante}\nautre chose\n"), ErreurExtrait::Ligne(2)),
        (format!("{variante}\n{mesure}\n{neuve}\n"), ErreurExtrait::Incomplet),
        (format!("{variante}\n{mesure}\nselection raideur 0\n"), ErreurExtrait::Incomplet),
    ];
    assert_eq!(refuses.len(), 11, "onze textes mal écrits");
    for (texte, attendue) in &refuses {
        match lire_extrait(texte) {
            Ok(classement) => {
                panic!("l'extrait {texte:?} aurait dû être refusé ({attendue:?}), rendu {classement:?}")
            }
            Err(erreur) => assert_eq!(erreur, *attendue, "l'extrait {texte:?}"),
        }
    }
}
