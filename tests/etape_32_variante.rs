//! Étape 32 (marche 5) : la variante de la pièce écrasée et son texte, contre le contrat de `src/recherche.rs`. La
//! variante 0 et la scène de la pièce, les quatre formes de moule et leur cavité, l'écriture et la relecture au bit près
//! (texte, ligne, fichier de la pièce, refus de `lire`), la vérification et les bornes du tirage, les refus de
//! `scenario`, `colonie` et `mesurer`, et que le noyau de la colonie ne connaît pas la recherche.
//!
//! Ces tests s'écrivent contre le contrat de `src/recherche.rs`.
//! Ils n'emploient, parmi les fonctions de `f64`, que `+`, `/` et `to_bits`.

#[path = "etape_32/donnees.rs"]
mod donnees;

use donnees::{LIGNES_TIREES, REFUS_DE_LIRE, variantes_a_la_main};
use mycelium_lab::alea::Alea;
use mycelium_lab::colonie3d::lire_scenario_colonie3d;
use mycelium_lab::recherche::{
    ErreurVariante, Goutte, LIGNES_FIXES, Moule, Variante, colonie, ligne, lire, mesurer, scenario, texte, tirer,
};
use std::path::Path;

/// Une variante construite champ par champ.
fn avec(moule: Moule, spore: (u32, u32, u32), substrat: f64, gouttes: Vec<Goutte>, chimiotropisme: bool) -> Variante {
    Variante { moule, spore, substrat, gouttes, chimiotropisme }
}

/// Vrai si les deux variantes sont égales par `==` et que `substrat` et chaque `quantite` ont les mêmes bits.
fn egales_au_bit(a: &Variante, b: &Variante) -> bool {
    a == b
        && a.substrat.to_bits() == b.substrat.to_bits()
        && a.gouttes.iter().zip(&b.gouttes).all(|(g, h)| g.quantite.to_bits() == h.quantite.to_bits())
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn la_variante_0_s_ecrit_comme_la_scene_de_la_piece() {
    let ordinaire = Variante::ordinaire();
    let attendue =
        Variante { moule: Moule::Plein, spore: (8, 8, 0), substrat: 1.0, gouttes: Vec::new(), chimiotropisme: false };
    assert!(egales_au_bit(&ordinaire, &attendue), "la variante 0 : {ordinaire:?}");
    assert_eq!(
        texte(&ordinaire),
        "cube 16 16 16\nsubstrat 1 0.15\nspore 8 8 0\ncroissance 0.4 6 35 20\ncouplage 0.1 0.5\n\
         thigmotropisme 35\nanastomose 0.5 10\nduree 100\n",
        "le texte de la variante 0"
    );
    assert_eq!(ligne(&ordinaire), "substrat 1 0.15 ; spore 8 8 0", "la ligne de la variante 0");
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fichier = std::fs::read_to_string(racine.join("scenarios/colonie-piece.txt")).expect("la pièce se lit");
    assert!(fichier.lines().next().is_some(), "le fichier de la pièce n'est pas vide");
    assert!(
        fichier.lines().any(|l| l.starts_with('#') && l.contains(';')),
        "le fichier de la pièce a une ligne de commentaire qui porte un point-virgule"
    );
    let relue = lire(&fichier).unwrap_or_else(|e| panic!("le fichier de la pièce se relit : {e:?}"));
    assert!(egales_au_bit(&relue, &ordinaire), "le fichier de la pièce rend la variante 0 : {relue:?}");
    for fixe in LIGNES_FIXES {
        assert!(
            fichier.lines().any(|l| l == fixe),
            "la ligne fixe {fixe:?} est une ligne entière du fichier de la pièce"
        );
    }
    let de_la_piece = lire_scenario_colonie3d(&fichier).expect("le fichier de la pièce est un scénario");
    let de_la_variante = scenario(&ordinaire).expect("le scénario de la variante 0 se développe");
    assert_eq!(de_la_variante, de_la_piece, "le scénario de la variante 0 est celui de la pièce");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn chaque_forme_s_ecrit_par_les_lignes_existantes() {
    let v = variantes_a_la_main();
    assert_eq!(v.len(), 5, "cinq variantes à la main");
    assert_eq!(ligne(&v[1]), "substrat 0.5 0.15 ; moule pave 6 6 0 8 8 15 ; spore 7 7 0", "la ligne de la colonne");
    assert_eq!(
        ligne(&v[2]),
        "substrat 0.8 0.15 ; moule coquille 4 4 0 11 11 15 2 ; nourriture 4 4 8 300 ; spore 4 5 0 ; chimiotropisme 10",
        "la ligne de la coquille"
    );
    assert_eq!(
        ligne(&v[3]),
        "substrat 0.7 0.15 ; moule pave 3 3 0 12 12 15 ; obstacle 5 5 0 10 10 15 ; nourriture 3 3 15 400 ; spore 12 12 7",
        "la ligne du tube"
    );
    assert_eq!(
        ligne(&v[4]),
        "substrat 0.6 0.15 ; nourriture 2 2 2 200 ; nourriture 2 2 2 0.1 ; spore 8 8 15 ; chimiotropisme 10",
        "la ligne du plein à deux gouttes"
    );
    assert_eq!(
        texte(&v[2]),
        "cube 16 16 16\nsubstrat 0.8 0.15\nmoule coquille 4 4 0 11 11 15 2\nnourriture 4 4 8 300\nspore 4 5 0\n\
         croissance 0.4 6 35 20\ncouplage 0.1 0.5\nchimiotropisme 10\nthigmotropisme 35\nanastomose 0.5 10\n\
         duree 100\n",
        "le texte de la coquille"
    );
    assert_eq!(
        texte(&v[3]),
        "cube 16 16 16\nsubstrat 0.7 0.15\nmoule pave 3 3 0 12 12 15\nobstacle 5 5 0 10 10 15\n\
         nourriture 3 3 15 400\nspore 12 12 7\ncroissance 0.4 6 35 20\ncouplage 0.1 0.5\nthigmotropisme 35\n\
         anastomose 0.5 10\nduree 100\n",
        "le texte du tube"
    );
    let noms: Vec<&str> = v.iter().map(|variante| variante.moule.nom()).collect();
    assert_eq!(noms, ["plein", "colonne", "coquille", "tube", "plein"], "les noms des cinq moules");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn le_moule_donne_sa_cavite() {
    let plein = Moule::Plein;
    let colonne = Moule::Colonne { x0: 6, y0: 6, x1: 8, y1: 8 };
    let coquille = Moule::Coquille { x0: 4, y0: 4, x1: 11, y1: 11, epaisseur: 2 };
    let tube = Moule::Tube { x0: 3, y0: 3, x1: 12, y1: 12, epaisseur: 2 };
    let moules = [(plein, 4096usize), (colonne, 144), (coquille, 832), (tube, 1024)];
    for (moule, attendu) in moules {
        let cases = moule.cases();
        assert_eq!(cases.len(), attendu, "le moule {moule:?} : le nombre de cases");
        let mut libres = 0usize;
        for z in 0..16u32 {
            for y in 0..16u32 {
                for x in 0..16u32 {
                    if moule.libre(x, y, z) {
                        libres += 1;
                    }
                }
            }
        }
        assert_eq!(libres, attendu, "le moule {moule:?} : le nombre de libres sur les 16³ cases");
        for (rang, paire) in cases.windows(2).enumerate() {
            let (a, b) = (paire[0], paire[1]);
            assert!(
                (a.2, a.1, a.0) < (b.2, b.1, b.0),
                "le moule {moule:?} : les cases {a:?} puis {b:?} au rang {rang} ne croissent pas"
            );
        }
    }
    assert_eq!(plein.cases()[..2], [(0, 0, 0), (1, 0, 0)], "les deux premières cases du plein");
    assert_eq!(
        colonne.cases()[..4],
        [(6, 6, 0), (7, 6, 0), (8, 6, 0), (6, 7, 0)],
        "les quatre premières cases de la colonne"
    );
    assert_eq!(colonne.cases()[143], (8, 8, 15), "la dernière case de la colonne");
    for (x, y, z) in [(6, 6, 0), (6, 6, 15), (5, 6, 2), (6, 6, 14)] {
        assert!(coquille.libre(x, y, z), "la coquille est libre en ({x}, {y}, {z})");
    }
    for (x, y, z) in [(6, 6, 2), (6, 6, 13), (3, 6, 0)] {
        assert!(!coquille.libre(x, y, z), "la coquille est pleine en ({x}, {y}, {z})");
    }
    for (x, y, z) in [(5, 5, 0), (10, 10, 15)] {
        assert!(!tube.libre(x, y, z), "le tube est plein en ({x}, {y}, {z})");
    }
    for (x, y, z) in [(4, 5, 7), (11, 10, 0)] {
        assert!(tube.libre(x, y, z), "le tube est libre en ({x}, {y}, {z})");
    }
    for (x, y, z) in [(16, 0, 0), (0, 16, 0), (0, 0, 16), (u32::MAX, u32::MAX, u32::MAX)] {
        assert!(!plein.libre(x, y, z), "le plein est faux hors du cube en ({x}, {y}, {z})");
    }
    let tube_epais = Moule::Tube { x0: 0, y0: 0, x1: 15, y1: 15, epaisseur: u32::MAX };
    assert!(tube_epais.libre(0, 0, 0), "le tube d'épaisseur u32::MAX est libre en (0, 0, 0)");
    assert!(tube_epais.libre(15, 15, 15), "le tube d'épaisseur u32::MAX est libre en (15, 15, 15)");
    let coquille_epaisse = Moule::Coquille { x0: 0, y0: 0, x1: 15, y1: 15, epaisseur: u32::MAX };
    assert!(coquille_epaisse.libre(7, 7, 7), "la coquille d'épaisseur u32::MAX est libre en (7, 7, 7)");
    let colonne_inverse = Moule::Colonne { x0: 5, y0: 5, x1: 2, y1: 2 };
    assert!(!colonne_inverse.libre(3, 3, 0), "la colonne (5, 5, 2, 2) est fausse en (3, 3, 0)");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn texte_et_ligne_se_relisent_au_bit_pres() {
    let mut alea = Alea::new(7);
    let tirees: Vec<Variante> = (0..2000).map(|_| tirer(&mut alea)).collect();
    assert_eq!(tirees.len(), 2000, "deux mille variantes tirées de la graine 7");
    let mut toutes = variantes_a_la_main();
    toutes.extend(tirees);
    let derniere = Variante {
        substrat: 0.1 + 0.2,
        gouttes: vec![Goutte { x: 0, y: 0, z: 0, quantite: 1.0 / 3.0 }, Goutte { x: 15, y: 15, z: 15, quantite: 1e-7 }],
        ..Variante::ordinaire()
    };
    toutes.push(derniere);
    assert!(toutes.len() >= 2006, "les variantes relues comprennent les cinq variantes à la main et les 2000 tirées");
    for v in &toutes {
        let t = texte(v);
        let l = ligne(v);
        let relue_par_texte = lire(&t).unwrap_or_else(|e| panic!("le texte {t:?} se relit : {e:?}"));
        assert!(egales_au_bit(&relue_par_texte, v), "le texte {t:?} redonne la variante {v:?}");
        let relue_par_ligne = lire(&l).unwrap_or_else(|e| panic!("la ligne {l:?} se relit : {e:?}"));
        assert!(egales_au_bit(&relue_par_ligne, v), "la ligne {l:?} redonne la variante {v:?}");
        assert_eq!(texte(&relue_par_texte), t, "le texte {t:?} relu se réécrit identique");
        assert_eq!(ligne(&relue_par_ligne), l, "la ligne {l:?} relue se réécrit identique");
        assert!(!l.contains('\n'), "la ligne {l:?} n'a pas de fin de ligne");
        assert!(t.ends_with('\n'), "le texte {t:?} finit par une fin de ligne");
        assert!(!t.contains("\n\n"), "le texte {t:?} n'a pas de ligne vide");
    }
    let derniere_ligne = ligne(toutes.last().expect("Au moins une variante relue"));
    assert!(
        derniere_ligne.contains("nourriture 15 15 15 0.0000001 ;"),
        "la ligne de la dernière variante porte la goutte de 1e-7 : {derniere_ligne:?}"
    );
    let mut relues = 0usize;
    for (rang, l) in LIGNES_TIREES {
        relues += 1;
        let v = lire(l).unwrap_or_else(|e| panic!("la ligne tirée {rang} se relit : {e:?}"));
        assert_eq!(ligne(&v), l, "la ligne tirée {rang} se réécrit identique");
    }
    assert_eq!(relues, LIGNES_TIREES.len(), "toutes les lignes tirées ont été relues");
    assert!(!LIGNES_TIREES.is_empty(), "il y a au moins une ligne tirée");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn lire_refuse_ce_qui_n_est_pas_une_variante() {
    assert_eq!(REFUS_DE_LIRE.len(), 35, "le cahier donne 35 refus de lire");
    for (source, attendue) in REFUS_DE_LIRE {
        assert_eq!(lire(source), Err(attendue), "source refusée : {source:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn lire_accepte_l_ordre_libre_les_blancs_et_les_lignes_fixes() {
    let ordinaire = Variante::ordinaire();
    let sources = [
        "spore 8 8 0 ; substrat 1 0.15",
        "  substrat   1   0.15  ;  spore 8 8 0  ; duree   100 ; cube 16 16 16 ; duree 100 ;",
        "substrat 1 0.15\r\nspore 8 8 0\r\n",
        "# la pièce\n\nsubstrat 1.0 0.150 ; # un morceau de commentaire\nspore 8 8 0",
        "substrat 1e0 0.15 ; spore 8 8 0",
    ];
    assert_eq!(sources.len(), 5, "cinq textes admis");
    for source in sources {
        let lue = lire(source).unwrap_or_else(|e| panic!("{source:?} se lit : {e:?}"));
        assert!(egales_au_bit(&lue, &ordinaire), "{source:?} rend la variante 0 au bit près : {lue:?}");
    }
    let libre = "spore 10 4 5 ; obstacle 6 6 0 10 12 15 ; nourriture 3 14 1 650 ; moule pave 3 3 0 13 15 15 ; \
                 substrat 1.49 0.15 ; nourriture 5 14 6 650";
    let lue = lire(libre).unwrap_or_else(|e| panic!("{libre:?} se lit : {e:?}"));
    assert_eq!(ligne(&lue), LIGNES_TIREES[0].1, "la ligne de {libre:?} est celle de la première ligne tirée");
    let pave =
        lire("substrat 1 0.15 ; moule pave 0 0 00 3 3 015 ; spore 1 1 0").expect("un pavé aux zéros de tête se lit");
    assert_eq!(
        pave.moule,
        Moule::Colonne { x0: 0, y0: 0, x1: 3, y1: 3 },
        "00 et 015 sont lus comme des nombres dans le pavé"
    );
    let chimio = lire("substrat 1 0.15 ; spore 8 8 0 ; nourriture 1 1 1 0 ; chimiotropisme 10.0")
        .expect("une goutte nulle et le chimiotropisme 10.0 se lisent");
    assert!(chimio.chimiotropisme, "chimiotropisme 10.0 allume le chimiotropisme");
    assert_eq!(chimio.gouttes, [Goutte { x: 1, y: 1, z: 1, quantite: 0.0 }], "la goutte nulle est gardée avec sa case");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn verifier_rend_la_premiere_faute_sans_paniquer() {
    let mut v = avec(
        Moule::Colonne { x0: 5, y0: 5, x1: 2, y1: 2 },
        (16, 0, 0),
        -1.0,
        vec![Goutte { x: 16, y: 0, z: 0, quantite: 1.0 }; 3],
        true,
    );
    assert_eq!(v.verifier(), Err(ErreurVariante::Invalide("moule")), "la colonne (5, 5, 2, 2) : {v:?}");
    v.moule = Moule::Plein;
    assert_eq!(v.verifier(), Err(ErreurVariante::Invalide("spore")), "le moule corrigé, la spore reste : {v:?}");
    v.spore = (15, 15, 15);
    assert_eq!(v.verifier(), Err(ErreurVariante::Invalide("substrat")), "la spore corrigée, le substrat reste : {v:?}");
    let mut nan = v.clone();
    nan.substrat = f64::NAN;
    assert_eq!(nan.verifier(), Err(ErreurVariante::Invalide("substrat")), "un substrat NaN est refusé : {nan:?}");
    v.substrat = 0.0;
    assert_eq!(v.verifier(), Err(ErreurVariante::Invalide("goutte")), "le substrat corrigé, les gouttes : {v:?}");
    v.gouttes.clear();
    assert_eq!(
        v.verifier(),
        Err(ErreurVariante::Invalide("chimiotropisme")),
        "sans goutte, le chimiotropisme allumé : {v:?}"
    );
    v.chimiotropisme = false;
    assert_eq!(v.verifier(), Ok(()), "la variante entièrement corrigée : {v:?}");

    let une = Goutte { x: 1, y: 1, z: 1, quantite: 1.0 };
    for gouttes in [
        vec![une; 3],
        vec![Goutte { quantite: f64::INFINITY, ..une }],
        vec![Goutte { quantite: f64::NAN, ..une }],
        vec![une, Goutte { quantite: -0.5, ..une }],
    ] {
        let cas = avec(Moule::Plein, (0, 0, 0), 1.0, gouttes, false);
        assert_eq!(cas.verifier(), Err(ErreurVariante::Invalide("goutte")), "les gouttes invalides du plein : {cas:?}");
    }

    let colonne = Moule::Colonne { x0: 0, y0: 0, x1: 3, y1: 3 };
    let valide = avec(colonne, (0, 0, 0), 1.0, vec![une], false);
    assert_eq!(valide.verifier(), Ok(()), "la goutte (1, 1, 1) dans la colonne : {valide:?}");
    let hors = avec(colonne, (0, 0, 0), 1.0, vec![Goutte { x: 4, ..une }], false);
    assert_eq!(
        hors.verifier(),
        Err(ErreurVariante::Invalide("goutte")),
        "la goutte à x = 4 dans la colonne : {hors:?}"
    );

    let cas_moules: [(Moule, Result<(), ErreurVariante>); 10] = [
        (Moule::Coquille { x0: 0, y0: 0, x1: 4, y1: 4, epaisseur: 2 }, Ok(())),
        (Moule::Coquille { x0: 0, y0: 0, x1: 3, y1: 4, epaisseur: 2 }, Err(ErreurVariante::Invalide("moule"))),
        (Moule::Tube { x0: 0, y0: 0, x1: 4, y1: 4, epaisseur: 2 }, Ok(())),
        (Moule::Tube { x0: 0, y0: 0, x1: 4, y1: 3, epaisseur: 2 }, Err(ErreurVariante::Invalide("moule"))),
        (Moule::Tube { x0: 0, y0: 0, x1: 4, y1: 4, epaisseur: 0 }, Err(ErreurVariante::Invalide("moule"))),
        (Moule::Coquille { x0: 0, y0: 0, x1: 15, y1: 15, epaisseur: u32::MAX }, Err(ErreurVariante::Invalide("moule"))),
        (Moule::Tube { x0: 0, y0: 0, x1: 15, y1: 15, epaisseur: u32::MAX }, Err(ErreurVariante::Invalide("moule"))),
        (Moule::Tube { x0: 0, y0: 0, x1: 16, y1: 15, epaisseur: 1 }, Err(ErreurVariante::Invalide("moule"))),
        (Moule::Colonne { x0: 0, y0: 0, x1: u32::MAX, y1: 0 }, Err(ErreurVariante::Invalide("moule"))),
        (Moule::Colonne { x0: 15, y0: 15, x1: 15, y1: 15 }, Ok(())),
    ];
    assert_eq!(cas_moules.len(), 10, "dix moules seuls");
    for (moule, attendu) in cas_moules {
        let spore = if attendu.is_ok() { moule.cases()[0] } else { (0, 0, 0) };
        let variante = avec(moule, spore, 1.0, Vec::new(), false);
        assert_eq!(variante.verifier(), attendu, "le moule seul {moule:?} : {variante:?}");
        assert!(!texte(&variante).is_empty(), "le texte du moule {moule:?} ne panique pas");
        assert!(!ligne(&variante).is_empty(), "la ligne du moule {moule:?} ne panique pas");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn dans_les_bornes_est_ce_que_le_tirage_peut_rendre() {
    let goutte = |q: f64| vec![Goutte { x: 1, y: 1, z: 1, quantite: q }];
    let colonne = |w: u32, h: u32| Moule::Colonne { x0: 0, y0: 0, x1: w - 1, y1: h - 1 };
    let coquille = |e: u32| Moule::Coquille { x0: 0, y0: 0, x1: 15, y1: 15, epaisseur: e };
    let tube = |e: u32| Moule::Tube { x0: 0, y0: 0, x1: 15, y1: 15, epaisseur: e };
    let dans = [
        ("la variante 0", Variante::ordinaire()),
        ("un plein de substrat 0.5", avec(Moule::Plein, (0, 0, 0), 0.5, Vec::new(), false)),
        ("un plein de 2.0 avec une goutte de 100", avec(Moule::Plein, (0, 0, 0), 2.0, goutte(100.0), false)),
        (
            "un plein de 0.57 avec deux gouttes de 1000",
            avec(Moule::Plein, (0, 0, 0), 0.57, vec![Goutte { x: 1, y: 1, z: 1, quantite: 1000.0 }; 2], false),
        ),
        ("une colonne 3 × 3", avec(colonne(3, 3), (0, 0, 0), 1.0, Vec::new(), false)),
        ("une colonne 16 × 3", avec(colonne(16, 3), (0, 0, 0), 1.0, Vec::new(), false)),
        ("une coquille d'épaisseur 2", avec(coquille(2), (0, 0, 0), 1.0, Vec::new(), false)),
        ("une coquille d'épaisseur 5", avec(coquille(5), (0, 0, 0), 1.0, Vec::new(), false)),
        ("un tube d'épaisseur 2", avec(tube(2), (0, 0, 0), 1.0, Vec::new(), false)),
        (
            "un tube (3, 3, 13, 13, 5) de spore (3, 3, 0)",
            avec(Moule::Tube { x0: 3, y0: 3, x1: 13, y1: 13, epaisseur: 5 }, (3, 3, 0), 1.0, Vec::new(), false),
        ),
    ];
    assert_eq!(dans.len(), 10, "dix variantes dans les bornes");
    for (cas, v) in &dans {
        assert!(v.dans_les_bornes(), "{cas} est dans les bornes : {v:?}");
    }
    let hors = [
        ("un plein de substrat 0.49", avec(Moule::Plein, (0, 0, 0), 0.49, Vec::new(), false)),
        ("un plein de substrat 2.01", avec(Moule::Plein, (0, 0, 0), 2.01, Vec::new(), false)),
        ("un plein de substrat 0.505", avec(Moule::Plein, (0, 0, 0), 0.505, Vec::new(), false)),
        ("un plein de substrat 0.0", avec(Moule::Plein, (0, 0, 0), 0.0, Vec::new(), false)),
        ("un plein de substrat 1 avec une goutte de 50", avec(Moule::Plein, (0, 0, 0), 1.0, goutte(50.0), false)),
        ("un plein de substrat 1 avec une goutte de 1050", avec(Moule::Plein, (0, 0, 0), 1.0, goutte(1050.0), false)),
        ("un plein de substrat 1 avec une goutte de 125", avec(Moule::Plein, (0, 0, 0), 1.0, goutte(125.0), false)),
        ("un plein de substrat 1 avec une goutte de 0", avec(Moule::Plein, (0, 0, 0), 1.0, goutte(0.0), false)),
        ("une colonne 2 × 5", avec(colonne(2, 5), (0, 0, 0), 1.0, Vec::new(), false)),
        ("une colonne 5 × 2", avec(colonne(5, 2), (0, 0, 0), 1.0, Vec::new(), false)),
        ("une coquille d'épaisseur 1", avec(coquille(1), (0, 0, 0), 1.0, Vec::new(), false)),
        ("une coquille d'épaisseur 6", avec(coquille(6), (0, 0, 0), 1.0, Vec::new(), false)),
        ("un tube d'épaisseur 6", avec(tube(6), (0, 0, 0), 1.0, Vec::new(), false)),
        ("un plein de spore (16, 0, 0)", avec(Moule::Plein, (16, 0, 0), 1.0, Vec::new(), false)),
    ];
    assert_eq!(hors.len(), 14, "quatorze variantes hors des bornes");
    for (cas, v) in &hors {
        assert!(!v.dans_les_bornes(), "{cas} est hors des bornes : {v:?}");
    }
    let allume = avec(Moule::Plein, (0, 0, 0), 1.0, goutte(100.0), true);
    assert_eq!(allume.verifier(), Ok(()), "le chimiotropisme allumé avec une goutte est valide : {allume:?}");
    assert!(!allume.dans_les_bornes(), "le chimiotropisme allumé est hors des bornes : {allume:?}");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn scenario_colonie_et_mesurer_refusent_une_variante_invalide() {
    let invalide = Variante { spore: (16, 0, 0), ..Variante::ordinaire() };
    assert_eq!(
        scenario(&invalide),
        Err(ErreurVariante::Invalide("spore")),
        "le scénario d'une variante à la spore hors du cube"
    );
    assert_eq!(
        colonie(&invalide, 1).err(),
        Some(ErreurVariante::Invalide("spore")),
        "la colonie d'une variante à la spore hors du cube"
    );
    assert_eq!(
        mesurer(&invalide, 1).err(),
        Some(ErreurVariante::Invalide("spore")),
        "la mesure d'une variante à la spore hors du cube"
    );
    let tube_epais =
        avec(Moule::Tube { x0: 0, y0: 0, x1: 15, y1: 15, epaisseur: u32::MAX }, (0, 0, 0), 1.0, Vec::new(), false);
    assert_eq!(
        scenario(&tube_epais),
        Err(ErreurVariante::Invalide("moule")),
        "le scénario d'un tube d'épaisseur u32::MAX"
    );
    let variantes = variantes_a_la_main();
    assert_eq!(variantes.len(), 5, "cinq variantes à la main");
    for (rang, v) in variantes.iter().enumerate() {
        let c = colonie(v, 3).unwrap_or_else(|e| panic!("la variante {rang} se construit : {e:?}"));
        assert_eq!((c.temps(), c.duree()), (0, 100), "la variante {rang} à la graine 3");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn le_noyau_ne_connait_pas_la_recherche() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let noyau = [
        "src/colonie3d.rs",
        "src/anastomose3d.rs",
        "src/contact3d.rs",
        "src/substrat3d.rs",
        "src/creux.rs",
        "src/poutres3d.rs",
        "src/ecrasement.rs",
        "src/nuage3d.rs",
        "src/moule3d.rs",
        "src/vitrine_colonie3d.rs",
    ];
    assert_eq!(noyau.len(), 10, "dix fichiers du noyau");
    let interdits = ["recherche::", "mod recherche", "Variante"];
    for nom in noyau {
        let texte = std::fs::read_to_string(racine.join(nom)).unwrap_or_else(|e| panic!("{nom} : {e}"));
        assert!(texte.lines().next().is_some(), "{nom} est lu et n'est pas vide");
        for interdit in interdits {
            assert!(!texte.contains(interdit), "{nom} ne contient pas {interdit:?}");
        }
    }
    let lib = std::fs::read_to_string(racine.join("src/lib.rs")).expect("src/lib.rs se lit");
    assert!(lib.contains("\npub mod recherche;\n"), "src/lib.rs déclare le module recherche");
    let recherche = std::fs::read_to_string(racine.join("src/recherche.rs")).expect("src/recherche.rs se lit");
    assert!(recherche.lines().next().is_some(), "src/recherche.rs est lu et n'est pas vide");
    for interdit in [
        "unsafe",
        concat!("Hash", "Map"),
        concat!("Hash", "Set"),
        concat!("thr", "ead"),
        "Instant",
        concat!("res", "eau"),
    ] {
        assert!(!recherche.contains(interdit), "src/recherche.rs ne contient pas {interdit:?}");
    }
    let manifeste = std::fs::read_to_string(racine.join("Cargo.toml")).expect("Cargo.toml se lit");
    assert!(manifeste.contains("\netape-31 = []\netape-32 = []\n"), "Cargo.toml déclare etape-31 et etape-32");
}
