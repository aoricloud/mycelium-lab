//! Étape 36 : le choix de la 9850, dans `references/choix-piece.txt` ; de quoi refaire chaque nombre que la page et
//! `MODELE.md` donnent des trois pièces.
//!
//! 1. `le_fichier_du_choix_est_entier` : ses lignes, leurs comptes, leurs graines, l'empreinte de ses données, et l'ordre des
//!    champs que dit son en-tête ;
//! 2. `les_trois_pieces_sortent_du_tirage_de_2026` : la 77e et la 9 850e variante tirées de la graine 2026, et l'ordinaire ;
//! 3. `la_9850_passe_les_conditions_ecrites_avant_de_mesurer` : les six conditions, refaites depuis le fichier ;
//! 4. `les_nombres_des_trois_pieces_sont_figes` : les raideurs médianes, les échecs, la borne à 99 %, et les rapports à la
//!    longueur du filament ;
//! 5. `les_echecs_du_fichier_se_rejouent` : les 26 graines en échec, poussées jusqu'au pas 100, ne touchent pas leurs deux
//!    plaques ; leurs voisines les touchent, et les quatre de la 9850 les touchent aussi si on les laisse pousser, aux pas
//!    que `MODELE.md` dit ;
//! 6. `une_raideur_de_chaque_piece_se_rejoue`, au bit près.
//!
//! Le fichier est lu sur le disque, par le lecteur de `tests/etape_36/choix.rs`. Aucune fonction de `f64` interdite.

#[path = "etape_36/choix.rs"]
mod choix;

use choix::{GRAINES_DE_LA_RAIDEUR, PIECES, PLAGES, au_plus, lire_fichier, lire_le_choix, sans_blancs};
use mycelium_lab::alea::Alea;
use mycelium_lab::colonie3d::Colonie3d;
use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::recherche::{Variante, colonie, ligne, lire, mesurer, tirer};

/// La graine du tirage de la recherche, celle de `references/recherche-piece.txt`.
const GRAINE_DU_TIRAGE: u64 = 2026;

/// La variante de ce numéro, relue dans le fichier.
fn variante(choix: &choix::Choix, numero: usize) -> Variante {
    let (_, suite) = choix.variantes.iter().find(|(n, _)| *n == numero).expect("la variante est dans le fichier");
    lire(suite).unwrap_or_else(|e| panic!("variante {numero} : {e:?}"))
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn le_fichier_du_choix_est_entier() {
    let choix = lire_le_choix();
    assert!(choix.texte.starts_with("# ") && choix.texte.ends_with('\n') && !choix.texte.contains('\r'));
    let donnees: String =
        choix.texte.lines().filter(|ligne| !ligne.starts_with('#')).map(|ligne| format!("{ligne}\n")).collect();
    assert_eq!(donnees.lines().count(), 3011, "les lignes de données");
    assert_eq!(
        sha256_hex(donnees.as_bytes()),
        "eacc5118b8c4695f6ca93dee91a297cca76cb7e2b78681f539ff3fb077174d26",
        "l'empreinte des données : elles viennent du moteur de l'étape 34 avec sa ligne `bord mur`"
    );

    // L'en-tête dit les champs dans l'ordre où le lecteur de ce test les lit.
    for champs in [
        "# finalistes <les dernières en lice, dans l'ordre du classement : la première qui passe toutes les conditions",
        "# variante <numéro> <lignes qui changent, séparées par « ; »>",
        "# tenue <variante> <première graine> <dernière> <colonies> <échecs> <graines en échec>…",
        "# raideur <variante> <graine> <K, µN par case> <longueur de filament, cases> <nœuds du réseau écrasé>",
    ] {
        let lignes = choix.texte.lines().filter(|ligne| ligne.starts_with(champs)).count();
        assert_eq!(lignes, 1, "l'en-tête ne dit pas une fois « {champs} »");
    }

    assert_eq!(choix.tri, [24_000, 23_999, 19_749, 4_800, 200, 20], "les comptes du tri");
    assert_eq!(choix.finalistes, [9850, 10_443, 19_869, 101], "les dernières en lice, dans l'ordre du classement");
    let numeros: Vec<usize> = choix.variantes.iter().map(|(numero, _)| *numero).collect();
    assert_eq!(numeros, PIECES, "les variantes du fichier");

    assert_eq!(choix.tenues.len(), 6, "une ligne « tenue » par pièce et par plage");
    for numero in PIECES {
        for (rang, (premiere, derniere)) in PLAGES.into_iter().enumerate() {
            let tenue = choix.tenue(numero, rang);
            assert_eq!(tenue.colonies, derniere - premiere + 1, "variante {numero}, à partir de {premiere}");
            assert!(tenue.echecs.is_sorted_by(|a, b| a < b), "variante {numero} : les graines en échec, rangées");
            assert!(
                tenue.echecs.iter().all(|g| (premiere..=derniere).contains(g)),
                "variante {numero} : dans la plage"
            );
        }
    }

    assert_eq!(choix.raideurs.len(), 3000, "mille raideurs par pièce");
    let (premiere, derniere) = GRAINES_DE_LA_RAIDEUR;
    for numero in PIECES {
        let raideurs = choix.raideurs_de(numero);
        assert!(raideurs.iter().map(|r| r.graine).eq(premiere..=derniere), "variante {numero} : les graines");
        for r in raideurs {
            let valide = r.raideur > 0.0 && r.raideur.is_finite() && r.longueur > 0.0 && r.longueur.is_finite();
            assert!(valide && r.noeuds > 0, "variante {numero}, graine {} : une raideur, une longueur", r.graine);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn les_trois_pieces_sortent_du_tirage_de_2026() {
    let choix = lire_le_choix();
    let mut alea = Alea::new(GRAINE_DU_TIRAGE);
    let mut vues = 0;
    for numero in 1..=9850 {
        let tiree = tirer(&mut alea);
        if let Some((_, suite)) = choix.variantes.iter().find(|(n, _)| *n == numero) {
            assert_eq!(&ligne(&tiree), suite, "la {numero}e variante tirée de la graine {GRAINE_DU_TIRAGE}");
            vues += 1;
        }
    }
    assert_eq!(vues, 2, "la 77 et la 9850");
    assert_eq!(variante(&choix, 0), Variante::ordinaire(), "la 0 est l'ordinaire");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_9850_passe_les_conditions_ecrites_avant_de_mesurer() {
    let choix = lire_le_choix();
    assert_eq!(choix.finalistes[0], 9850, "la première du classement est la première jugée");
    assert!(choix.tenue(9850, 0).echecs.is_empty(), "aucun échec de 0 à 9 999");
    let echecs = choix.tenue(9850, 1).echecs.len();
    assert!(echecs <= 37, "37 échecs au plus sur les 300 000 autres graines : {echecs}");
    let (choisie, d_avant) = (choix.raideurs_rangees(9850), choix.raideurs_rangees(77));
    assert!(choisie[450] >= 1.10 * d_avant[549], "au moins 1,10 fois la raideur de la 77, bornes comprises");
    // À graine égale, elle n'est pas battue par l'ordinaire plus souvent que la 77.
    let battue = |numero: usize| {
        let (a, b) = (choix.raideurs_de(numero), choix.raideurs_de(0));
        a.iter().zip(&b).filter(|(x, y)| x.raideur <= y.raideur).count()
    };
    assert_eq!((battue(9850), battue(77)), (0, 40), "battue par l'ordinaire, sur mille graines");
    // 10 graines sur 1 000 au plus au-dessus de 45 000 nœuds, 10 refusées au plus : les mille sont là, et aucune au-dessus.
    let plus_grand = choix.raideurs_de(9850).iter().map(|r| r.noeuds).max();
    assert_eq!(plus_grand, Some(41_561), "le plus gros réseau de la 9850");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn les_nombres_des_trois_pieces_sont_figes() {
    let choix = lire_le_choix();
    // La raideur médiane, puis les échecs de 0 à 9 999 et sur les 300 000 autres graines.
    let attendus = [(9850, 85.57240822401931f64, 0, 4), (77, 44.5091821424756, 1, 8), (0, 27.959837820762033, 0, 13)];
    for (numero, milieu, petits, autres) in attendus {
        let obtenu = choix.mediane(numero, |r| r.raideur);
        assert_eq!(obtenu.to_bits(), milieu.to_bits(), "variante {numero} : la raideur médiane, {obtenu}");
        assert_eq!(choix.tenue(numero, 0).echecs.len(), petits, "variante {numero} : les échecs de 0 à 9 999");
        assert_eq!(choix.tenue(numero, 1).echecs.len(), autres, "variante {numero} : les échecs des 300 000 autres");
    }

    // « Plus raide que la 77 d'au moins 82 %, sûr à 99 % ». La vraie raideur médiane de la 9850 est au-dessus de sa 451e
    // valeur sur 1 000, sauf si 450 tirages au plus tombent sous elle : 450 fois pile au plus en 1 000 lancers. De même pour
    // la 77 et sa 550e. Les deux chances de se tromper s'ajoutent.
    let (choisie, d_avant) = (choix.raideurs_rangees(9850), choix.raideurs_rangees(77));
    let (basse, haute) = (choisie[450], d_avant[549]);
    assert_eq!(basse.to_bits(), 83.27489569583584f64.to_bits(), "la 451e valeur de la 9850");
    assert_eq!(haute.to_bits(), 45.731126437050676f64.to_bits(), "la 550e valeur de la 77");
    let risque = 2.0 * au_plus(450, 1000);
    assert!((risque - 0.0017305360849763).abs() < 1e-12, "le risque des deux bornes : {risque}");
    assert!(risque < 0.01, "sûr à 99 %");
    assert_eq!((100.0 * (basse / haute - 1.0)).floor(), 82.0, "d'au moins 82 % : {}", basse / haute);
    let mesuree = choix.mediane(9850, |r| r.raideur) / choix.mediane(77, |r| r.raideur);
    assert_eq!((100.0 * (mesuree - 1.0)).round(), 92.0, "environ 92 % : {mesuree}");

    // C'est une plus grosse pièce ; rapportée à la longueur de son filament, elle est moins raide.
    let longueurs = choix.mediane(9850, |r| r.longueur) / choix.mediane(77, |r| r.longueur);
    assert!((longueurs - 2.3209350339951427).abs() < 1e-12, "le filament, environ 2,3 fois : {longueurs}");
    let par_longueur = choix.mediane(9850, |r| r.raideur / r.longueur) / choix.mediane(77, |r| r.raideur / r.longueur);
    assert!((par_longueur - 0.8164059880622673).abs() < 1e-12, "environ 18 % de moins : {par_longueur}");

    // La chance d'un écart au moins aussi grand entre deux comptes d'échecs, si les deux pièces échouaient autant.
    for (peu, beaucoup, chance) in [(4, 8, 0.19384765625), (4, 13, 0.0245208740234375), (8, 13, 0.19165515899658203)] {
        let obtenue = au_plus(peu, peu + beaucoup);
        assert!((obtenue - chance).abs() < 1e-15, "{peu} contre {beaucoup} : {obtenue}");
        assert!(obtenue > 0.01, "{peu} contre {beaucoup} échecs : trop peu pour être sûr à 99 %");
    }
}

/// Vrai si des bouts de filament touchent les deux plaques : la première et la dernière couche de cases.
fn touchees(c: &Colonie3d) -> bool {
    let bouts = || c.segments().iter().flat_map(|s| [s.z0, s.z1]);
    bouts().any(|z| z < 1.0) && bouts().any(|z| z >= 15.0)
}

/// Vrai si la colonie de cette variante touche ses deux plaques au pas 100.
fn touche_ses_plaques(v: &Variante, graine: u64) -> bool {
    let mut c = colonie(v, graine).unwrap_or_else(|e| panic!("graine {graine} : {e:?}"));
    c.avancer_n(100);
    assert_eq!((c.temps(), c.duree()), (100, 100), "graine {graine} : la fin de la scène");
    touchees(&c)
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn les_echecs_du_fichier_se_rejouent() {
    let choix = lire_le_choix();
    let mut rejoues = 0;
    for numero in PIECES {
        let v = variante(&choix, numero);
        for rang in 0..PLAGES.len() {
            let tenue = choix.tenue(numero, rang);
            for &graine in &tenue.echecs {
                assert!(!touche_ses_plaques(&v, graine), "variante {numero}, graine {graine} : un échec du fichier");
                assert!(
                    !tenue.echecs.contains(&(graine + 1)),
                    "variante {numero}, graine {} : une réussite",
                    graine + 1
                );
                assert!(touche_ses_plaques(&v, graine + 1), "variante {numero}, graine {} : une réussite", graine + 1);
                rejoues += 1;
            }
        }
    }
    assert_eq!(rejoues, 26, "les échecs du fichier : 4, 9 et 13");

    // La 9850 en échec n'est pas éteinte, elle est en retard : laissée pousser au-delà des 100 pas, elle touche ses plaques.
    let v = variante(&choix, 9850);
    let mut contacts = Vec::new();
    for &graine in &choix.tenue(9850, 1).echecs {
        let mut c = colonie(&v, graine).unwrap_or_else(|e| panic!("graine {graine} : {e:?}"));
        c.avancer_n(100);
        while !touchees(&c) && c.temps() < 120 {
            c.avancer();
        }
        contacts.push(c.temps());
    }
    assert_eq!(contacts, [102, 105, 103, 105], "les quatre échecs de la 9850, laissés pousser");
    let phrase = "laissée pousser, elle les toucherait entre les pas 102 et 105";
    assert!(sans_blancs(&lire_fichier("MODELE.md")).contains(phrase), "MODELE.md ne dit pas « {phrase} »");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn une_raideur_de_chaque_piece_se_rejoue() {
    let choix = lire_le_choix();
    // La première graine de la preuve pour la 77 et l'ordinaire ; pour la 9850, la plus petite de ses mille raideurs.
    for (numero, graine) in [(77, 5_000_001), (0, 5_000_001), (9850, 0)] {
        let raideurs = choix.raideurs_de(numero);
        let ligne = match graine {
            0 => raideurs.iter().min_by(|a, b| a.raideur.total_cmp(&b.raideur)).expect("mille raideurs"),
            _ => raideurs.iter().find(|r| r.graine == graine).expect("la graine est dans le fichier"),
        };
        let m = mesurer(&variante(&choix, numero), ligne.graine).expect("la variante se mesure");
        let nom = format!("variante {numero}, graine {}", ligne.graine);
        assert_eq!(m.issue, 1, "{nom} : elle relie ses plaques");
        assert_eq!(m.raideur.map(f64::to_bits), Some(ligne.raideur.to_bits()), "{nom} : la raideur");
        assert_eq!(m.longueur.to_bits(), ligne.longueur.to_bits(), "{nom} : la longueur du filament");
        assert_eq!(m.noeuds, ligne.noeuds, "{nom} : les nœuds");
    }
}
