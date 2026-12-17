//! Étape 32 (marche 5) : le fichier de référence `references/recherche-piece.txt` de la recherche de la pièce
//! écrasée. Les tests relisent le fichier, en vérifient les cinq parties, la variante 0 et les 240 variantes tirées
//! de la graine 2026, les mesures (leur relecture, leur ordre, leurs invariants et leurs comptes d'issues), les
//! sélections comme les cinq premières du classement de chaque critère, les mesures neuves de la variante 0 et des
//! trois sélections sur les graines 101 à 140, et refont au bit près les lignes de mesure de la variante 0 et de
//! quelques variantes légères.
//!
//! Ces tests s'écrivent contre le contrat de `src/recherche.rs`. Ils n'emploient, parmi les fonctions de `f64`, que
//! `/` et `to_bits` (et les comparaisons).

#[path = "etape_32/donnees.rs"]
mod donnees;

use donnees::EMPREINTE_DU_TIRAGE;
use mycelium_lab::alea::Alea;
use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::recherche::{
    Critere, Mesure, Variante, bilan, classer, ligne, ligne_de_mesure, lire, lire_mesure, mesurer, tirer,
};
use std::path::Path;

/// Les trois lignes de sélection attendues, dans l'ordre de `Critere::TOUS`.
const SELECTIONS: [&str; 3] = [
    "selection raideur 101 48 141 215 77",
    "selection raideur-par-poids 2 123 180 95 3",
    "selection remplissage 180 123 2 237 239",
];

/// Les numéros des variantes mesurées sur les graines neuves 101 à 140 : la 0 et les trois sélections, triés et
/// sans doublon.
const CHOISIES: [usize; 13] = [0, 2, 3, 48, 77, 95, 101, 123, 141, 180, 215, 237, 239];

/// Les lignes du fichier rangées en cinq parties, dans cet ordre et sans retour en arrière : l'en-tête, les variantes,
/// les mesures de la recherche, les sélections, les mesures neuves. Toute ligne hors de sa place fait échouer le test
/// avec la ligne.
fn parties() -> [Vec<String>; 5] {
    let texte = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("references/recherche-piece.txt"))
        .expect("references/recherche-piece.txt se lit");
    let mut rangees: [Vec<String>; 5] = [Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut etape = 0usize;
    for ligne in texte.lines() {
        let mot = ligne.split(' ').next().unwrap_or("");
        let (numero, partie) = match mot {
            "#" => (0usize, 0usize),
            "variante" => (1usize, 1usize),
            "mesure" => {
                if etape >= 3 {
                    (4usize, 4usize)
                } else {
                    (2usize, 2usize)
                }
            }
            "selection" => (3usize, 3usize),
            _ => panic!("ligne hors de sa place : {ligne}"),
        };
        if numero < etape {
            panic!("ligne hors de sa place : {ligne}");
        }
        etape = numero;
        rangees[partie].push(ligne.to_string());
    }
    rangees
}

/// Relit chaque ligne de mesure par `lire_mesure` en `(variante, mesure)`, et vérifie que `ligne_de_mesure` redonne
/// la ligne au caractère près.
fn mesures(lignes: &[String]) -> Vec<(usize, Mesure)> {
    let mut relues = Vec::new();
    for source in lignes {
        let (variante, mesure) =
            lire_mesure(source).unwrap_or_else(|| panic!("la ligne de mesure « {source} » ne se relit pas"));
        let reecrite = ligne_de_mesure(variante, &mesure);
        assert_eq!(&reecrite, source, "la ligne « {source} » relue se réécrit « {reecrite} »");
        relues.push((variante, mesure));
    }
    assert!(!relues.is_empty(), "mesures : aucune ligne relue parmi {} lignes", lignes.len());
    relues
}

/// La ligne des variantes qui commence par `"variante {n} "`, la suite relue par `lire`.
fn variante(parties: &[Vec<String>; 5], n: usize) -> Variante {
    let prefixe = format!("variante {n} ");
    let ligne = parties[1]
        .iter()
        .find(|ligne| ligne.starts_with(&prefixe))
        .unwrap_or_else(|| panic!("variante {n} : aucune ligne « {prefixe}… » dans les variantes"));
    let suite = &ligne[prefixe.len()..];
    lire(suite).unwrap_or_else(|e| panic!("variante {n} : la suite « {suite} » ne se relit pas : {e:?}"))
}

/// Pour chaque graine, la ligne du fichier qui commence par `"mesure {n} {graine} "` (dans les mesures de la
/// recherche si la graine est au plus 6, dans les neuves sinon) est égale, au caractère près, à
/// `ligne_de_mesure(n, &mesurer(&variante(…, n), graine))`.
fn refaire(n: usize, graines: &[u64]) {
    let rangees = parties();
    let v = variante(&rangees, n);
    for &graine in graines {
        let partie = if graine <= 6 { 2 } else { 4 };
        let prefixe = format!("mesure {n} {graine} ");
        let ligne = rangees[partie].iter().find(|ligne| ligne.starts_with(&prefixe)).unwrap_or_else(|| {
            panic!("variante {n}, graine {graine} : aucune ligne « {prefixe}… » dans la partie {partie}")
        });
        let mesure =
            mesurer(&v, graine).unwrap_or_else(|e| panic!("variante {n}, graine {graine} : la mesure échoue : {e:?}"));
        let attendue = ligne_de_mesure(n, &mesure);
        assert_eq!(
            ligne, &attendue,
            "variante {n}, graine {graine} : la ligne du fichier « {ligne} » diffère de « {attendue} »"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn le_fichier_a_ses_cinq_parties() {
    let texte = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("references/recherche-piece.txt"))
        .expect("references/recherche-piece.txt se lit");
    assert!(texte.ends_with('\n'), "le fichier finit par un saut de ligne");
    assert!(!texte.contains('\r'), "le fichier ne contient pas de retour chariot");
    assert!(!texte.contains("\n\n"), "le fichier ne contient pas de ligne vide");
    assert_eq!(texte.lines().count(), 2220, "le fichier a 2220 lignes");

    let rangees = parties();
    let tailles = [rangees[0].len(), rangees[1].len(), rangees[2].len(), rangees[3].len(), rangees[4].len()];
    assert_eq!(tailles, [10, 241, 1446, 3, 520], "les tailles des cinq parties");

    assert!(
        rangees[0][0].starts_with("# La recherche de la pièce écrasée (étape 32, marche 5)"),
        "la première ligne d'en-tête « {} »",
        rangees[0][0]
    );
    for (i, ligne) in rangees[0].iter().enumerate() {
        assert!(ligne.starts_with("# "), "ligne d'en-tête {i} : « {ligne} » ne commence pas par « # »");
    }
    let selections: Vec<&str> = rangees[3].iter().map(String::as_str).collect();
    assert_eq!(selections.as_slice(), &SELECTIONS[..], "les trois lignes de sélection du fichier");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn les_variantes_sont_la_0_puis_le_tirage_de_2026() {
    let rangees = parties();
    assert_eq!(rangees[1].len(), 241, "les lignes de variante");
    let ligne_0 = format!("variante 0 {}", ligne(&Variante::ordinaire()));
    assert_eq!(rangees[1][0], ligne_0, "la ligne 0 des variantes");
    assert_eq!(rangees[1][0], "variante 0 substrat 1 0.15 ; spore 8 8 0", "la ligne 0 des variantes écrite");

    let mut alea = Alea::new(2026);
    let mut tous_les_lignes = String::new();
    for (i, ligne_fichier) in rangees[1].iter().enumerate().skip(1) {
        let ligne_tiree = ligne(&tirer(&mut alea));
        let attendue = format!("variante {i} {ligne_tiree}");
        assert_eq!(ligne_fichier, &attendue, "la variante {i} du tirage de 2026");
        tous_les_lignes.push_str(&ligne_tiree);
        tous_les_lignes.push('\n');
    }
    assert_eq!(
        sha256_hex(tous_les_lignes.as_bytes()),
        EMPREINTE_DU_TIRAGE,
        "l'empreinte des 240 lignes du tirage de 2026"
    );

    for n in 0..=240 {
        let relue = variante(&rangees, n);
        let reecrite = format!("variante {n} {}", ligne(&relue));
        assert_eq!(reecrite, rangees[1][n], "la variante {n} relue se réécrit identique");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn chaque_mesure_se_relit_une_fois_dans_l_ordre() {
    let rangees = parties();
    let recherche = mesures(&rangees[2]);
    let neuves = mesures(&rangees[4]);

    let couples_recherche: Vec<(usize, u64)> = recherche.iter().map(|(v, m)| (*v, m.graine)).collect();
    let couples_attendus: Vec<(usize, u64)> =
        (0..=240).flat_map(|v| (1..=6u64).map(move |graine| (v, graine))).collect();
    assert_eq!(couples_recherche, couples_attendus, "les couples (variante, graine) des mesures de la recherche");

    for (partie, liste) in [("recherche", &recherche), ("neuves", &neuves)] {
        for (variante, m) in liste.iter() {
            let cas = format!("{partie}, variante {variante}, graine {}", m.graine);
            assert!((1..=5).contains(&m.issue), "{cas} : issue {} hors de 1 à 5", m.issue);
            assert_eq!(m.raideur.is_none(), m.issue >= 3, "{cas} : raideur absente et issue {}", m.issue);
            assert_eq!(
                m.raideur_par_longueur.is_none(),
                m.raideur.is_none(),
                "{cas} : raideur par longueur absente et raideur {:?}",
                m.raideur
            );
            match m.issue {
                1 => {
                    let k = m.raideur.unwrap_or_else(|| panic!("{cas} : K manquante à l'issue 1"));
                    assert!(k > 0.0, "{cas} : K = {k} n'est pas strictement positive à l'issue 1");
                    let rapport =
                        m.raideur_par_longueur.unwrap_or_else(|| panic!("{cas} : K / L manquant à l'issue 1"));
                    let attendu = k / m.longueur;
                    assert_eq!(
                        rapport.to_bits(),
                        attendu.to_bits(),
                        "{cas} : les bits de K / L ({rapport}) diffèrent de K / L ({attendu})"
                    );
                }
                2 => {
                    let k = m.raideur.unwrap_or_else(|| panic!("{cas} : K manquante à l'issue 2"));
                    assert_eq!(k.to_bits(), 0, "{cas} : les bits de K à l'issue 2 ne sont pas 0");
                    let rapport =
                        m.raideur_par_longueur.unwrap_or_else(|| panic!("{cas} : K / L manquant à l'issue 2"));
                    assert_eq!(rapport.to_bits(), 0, "{cas} : les bits de K / L à l'issue 2 ne sont pas 0");
                }
                issue if issue >= 3 => {
                    assert_eq!(m.noeuds, 0, "{cas} : nœuds pour un refus (issue {issue})");
                }
                _ => {}
            }
            if let Some(pas) = m.premier_contact {
                assert!(pas <= 100, "{cas} : premier contact {pas} au-delà de 100");
            }
            if let Some(pas) = m.mi_remplissage {
                assert!(pas <= 100, "{cas} : mi-remplissage {pas} au-delà de 100");
            }
            assert!((0.0..=1.0).contains(&m.part_remplie), "{cas} : part remplie {} hors de 0 à 1", m.part_remplie);
        }
    }

    let total = recherche.len() + neuves.len();
    assert_eq!(total, 1966, "les mesures des deux parties : {total}");
    let mut comptes = [0usize; 6];
    for (_, m) in recherche.iter().chain(neuves.iter()) {
        comptes[m.issue as usize] += 1;
    }
    assert_eq!(comptes, [0, 1610, 356, 0, 0, 0], "les comptes des issues 0 à 5 sur les 1966 mesures");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn les_selections_sont_les_cinq_premieres_du_classement() {
    let rangees = parties();
    let mut par_variante: Vec<Vec<Mesure>> = (0..=240).map(|_| Vec::new()).collect();
    for (variante, mesure) in mesures(&rangees[2]) {
        let groupe = par_variante
            .get_mut(variante)
            .unwrap_or_else(|| panic!("variante {variante} : hors de 0 à 240 dans les mesures de la recherche"));
        groupe.push(mesure);
    }

    for (r, critere) in Critere::TOUS.into_iter().enumerate() {
        let mut bilans = Vec::with_capacity(241);
        for (variante, mesures_de_v) in par_variante.iter().enumerate() {
            let b = bilan(variante, mesures_de_v, critere)
                .unwrap_or_else(|| panic!("critère {}, variante {variante} : aucun bilan", critere.nom()));
            bilans.push(b);
        }
        assert_eq!(bilans.len(), 241, "critère {} : les bilans de 0 à 240", critere.nom());
        let rangs = classer(&bilans, critere);
        assert_eq!(rangs.len(), 241, "critère {} : les rangs de 0 à 240", critere.nom());
        let cinq = rangs.get(..5).unwrap_or_else(|| panic!("critère {} : moins de cinq rangs", critere.nom()));
        let mut numeros = Vec::new();
        for &rang in cinq {
            numeros.push(bilans[rang].variante.to_string());
        }
        let attendue = format!("selection {} {}", critere.nom(), numeros.join(" "));
        assert_eq!(attendue, rangees[3][r], "critère {} (rang {r}) : la ligne de sélection du fichier", critere.nom());
        assert_eq!(
            rangees[3][r],
            SELECTIONS[r],
            "critère {} (rang {r}) : la sélection attendue « {} »",
            critere.nom(),
            SELECTIONS[r]
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn les_neuves_sont_la_selection_et_la_0_sur_101_a_140() {
    let rangees = parties();
    let mut choix: Vec<usize> = vec![0];
    for (r, ligne) in rangees[3].iter().enumerate() {
        let mots: Vec<&str> = ligne.split_whitespace().collect();
        assert!(mots.len() > 2, "sélection {r} « {ligne} » : pas de numéros après le critère");
        for &mot in &mots[2..] {
            let numero: usize =
                mot.parse().unwrap_or_else(|e| panic!("sélection {r} « {ligne} » : le numéro « {mot} » : {e}"));
            choix.push(numero);
        }
    }
    choix.sort();
    choix.dedup();
    assert_eq!(choix.as_slice(), &CHOISIES[..], "les variantes choisies : la 0 et les trois sélections");

    let neuves = mesures(&rangees[4]);
    let couples: Vec<(usize, u64)> = neuves.iter().map(|(v, m)| (*v, m.graine)).collect();
    let attendus: Vec<(usize, u64)> =
        CHOISIES.iter().flat_map(|&variante| (101..=140u64).map(move |graine| (variante, graine))).collect();
    assert_eq!(couples, attendus, "les couples (variante, graine) des mesures neuves");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn la_variante_0_se_refait_au_bit_pres() {
    refaire(0, &[1, 2, 3, 4, 5, 6, 117]);
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn des_variantes_legeres_se_refont_au_bit_pres() {
    for n in [8usize, 9, 18, 145] {
        refaire(n, &[1, 2, 3, 4, 5, 6]);
    }
}
