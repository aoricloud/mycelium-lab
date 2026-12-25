//! Étape 32 (M4) : la mesure d'une variante de la pièce, `mesurer`. La variante 0 redonne la pièce au bit près,
//! `mesurer` est la chaîne faite à la main (`a_la_main`, sans employer `mesurer`), les mesures figées se refont au bit
//! près, le dernier pas et la moitié exacte comptent, et une ligne de mesure se relit au bit près.
//!
//! Ces tests s'écrivent contre le contrat de `src/recherche.rs`. Ils n'emploient, parmi les fonctions de `f64`, que `to_bits`.

#[path = "etape_32/donnees.rs"]
mod donnees;

use donnees::{MESURES_FIGEES, variantes_a_la_main};
use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{ErreurReseau3d, HYPHE, Plaque, Plaques, ecraser};
use mycelium_lab::moule3d::{developper_3d, part_remplie};
use mycelium_lab::nuage3d::Cavite3d;
use mycelium_lab::recherche::{Mesure, Variante, ligne_de_mesure, lire, lire_mesure, mesurer, texte};
use std::path::Path;

/// La colonie de `v` à cette graine, au temps 0, par le chemin de la main : `texte`, `developper_3d`,
/// `lire_scenario_colonie3d`, `Colonie3d::nouvelle`.
fn colonie_a_la_main(v: &Variante, graine: u64) -> Colonie3d {
    let developpe =
        developper_3d(&texte(v)).unwrap_or_else(|e| panic!("graine {graine} : le texte se développe : {e:?}"));
    let scenario =
        lire_scenario_colonie3d(&developpe).unwrap_or_else(|e| panic!("graine {graine} : le scénario se lit : {e:?}"));
    Colonie3d::nouvelle(&scenario, graine)
        .unwrap_or_else(|e| panic!("graine {graine} : la colonie se construit : {e:?}"))
}

/// Vrai si un bout `z0` ou `z1` d'un segment touche la plaque du bas et un autre la plaque du haut, avec une plaque
/// d'une couche sur une boîte de profondeur 16, relu sur tous les segments.
fn deux_plaques(c: &Colonie3d) -> bool {
    let plaques = Plaques { profondeur: 16, epaisseur: 1 };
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
    bas && haut
}

/// La mesure de `v` à cette graine, faite à la main sans employer `mesurer` : la colonie avancée d'un pas à la fois
/// de `t = 0` à `duree()` compris, puis la longueur, la densité et l'essai.
fn a_la_main(v: &Variante, graine: u64) -> Mesure {
    let mut c = colonie_a_la_main(v, graine);
    let duree = c.duree();
    let mut premier_contact = None;
    let mut mi_remplissage = None;
    for t in 0..=duree {
        assert_eq!(c.temps(), t, "graine {graine}, pas {t} : le temps de la colonie");
        if premier_contact.is_none() && deux_plaques(&c) {
            premier_contact = Some(t);
        }
        if mi_remplissage.is_none() && part_remplie(&c) >= 0.5 {
            mi_remplissage = Some(t);
        }
        if t < duree {
            c.avancer();
        }
    }
    let part = part_remplie(&c);
    let segments = c.segments().len();
    let mut longueur = 0.0;
    for s in c.segments() {
        longueur += s.longueur();
    }
    let densite = Cavite3d::de(&c).densite(c.segments());
    let (issue, raideur, noeuds, raideur_par_longueur) = match ecraser(&c, HYPHE, 1, 1.0) {
        Ok(essai) => {
            let k = essai.poussee.raideur;
            let issue = if essai.poussee.solution.is_some() { 1 } else { 2 };
            let rapport = if k == 0.0 { 0.0 } else { k / longueur };
            (issue, Some(k), essai.graphe.noeuds.len(), Some(rapport))
        }
        Err(ErreurReseau3d::Mecanisme) => (3, None, 0, None),
        Err(ErreurReseau3d::TropGrand { .. }) => (4, None, 0, None),
        Err(ErreurReseau3d::DonneeInvalide(_)) => (5, None, 0, None),
    };
    Mesure {
        graine,
        premier_contact,
        mi_remplissage,
        part_remplie: part,
        segments,
        longueur,
        densite,
        issue,
        raideur,
        noeuds,
        raideur_par_longueur,
    }
}

/// Les bits d'un `f64` éventuel : `None` reste `None`, un nombre donne ses bits.
fn bits(x: Option<f64>) -> Option<u64> {
    x.map(|v| v.to_bits())
}

/// Deux mesures égales au bit : les champs entiers et les `Option<u32>` par `==`, chaque `f64` et `Option<f64>` par
/// `to_bits`.
fn mesures_egales_au_bit(a: &Mesure, b: &Mesure) -> bool {
    a.graine == b.graine
        && a.premier_contact == b.premier_contact
        && a.mi_remplissage == b.mi_remplissage
        && a.part_remplie.to_bits() == b.part_remplie.to_bits()
        && a.segments == b.segments
        && a.longueur.to_bits() == b.longueur.to_bits()
        && bits(a.densite) == bits(b.densite)
        && a.issue == b.issue
        && bits(a.raideur) == bits(b.raideur)
        && a.noeuds == b.noeuds
        && bits(a.raideur_par_longueur) == bits(b.raideur_par_longueur)
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn la_variante_0_redonne_la_piece_au_bit_pres() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let v0 = Variante::ordinaire();
    let mut colonie = colonie_a_la_main(&v0, 1);
    let duree = colonie.duree();
    colonie.avancer_n(duree);
    let texte_empreinte = std::fs::read_to_string(racine.join("references/colonie-piece.empreinte"))
        .expect("l'empreinte de la pièce se lit");
    let attendue: String = texte_empreinte.split_whitespace().collect();
    assert_eq!(colonie.empreinte(), attendue, "variante 0, graine 1 : l'empreinte de la pièce");

    let nuage =
        std::fs::read_to_string(racine.join("references/nuage-piece.txt")).expect("le nuage de la pièce se lit");
    let cas = [(1u64, 65u32), (18, 55)];
    assert_eq!(cas.len(), 2, "deux graines du nuage sont relues");
    for (graine, contact) in cas {
        let prefixe = format!("point {graine} 100 ");
        let ligne = nuage
            .lines()
            .find(|l| l.starts_with(&prefixe))
            .unwrap_or_else(|| panic!("graine {graine} : la ligne « {prefixe}… » manque au nuage"));
        let mots: Vec<&str> = ligne.split_whitespace().collect();
        assert_eq!(mots.len(), 7, "graine {graine} : la ligne « {ligne} » du nuage a sept mots");
        let densite: f64 =
            mots[3].parse().unwrap_or_else(|e| panic!("graine {graine} : densité « {} » : {e}", mots[3]));
        let k: f64 = mots[4].parse().unwrap_or_else(|e| panic!("graine {graine} : K « {} » : {e}", mots[4]));
        let noeuds: usize = mots[5].parse().unwrap_or_else(|e| panic!("graine {graine} : nœuds « {} » : {e}", mots[5]));
        let m =
            mesurer(&v0, graine).unwrap_or_else(|e| panic!("variante 0, graine {graine} : la mesure échoue : {e:?}"));
        assert_eq!(
            (m.graine, m.issue, m.noeuds, m.premier_contact),
            (graine, 1, noeuds, Some(contact)),
            "variante 0, graine {graine} : graine, issue, nœuds et premier contact"
        );
        assert_eq!(bits(m.densite), bits(Some(densite)), "variante 0, graine {graine} : la densité {ligne}");
        assert_eq!(bits(m.raideur), bits(Some(k)), "variante 0, graine {graine} : K {ligne}");
        assert_eq!(
            bits(m.raideur_par_longueur),
            bits(Some(k / m.longueur)),
            "variante 0, graine {graine} : K / L {ligne}"
        );
    }

    // Depuis l'étape 36, le nuage n'a plus de colonie écartée ; une graine où la pièce ne touche pas ses deux plaques.
    assert!(!nuage.lines().any(|l| l.starts_with("ecartee ")), "le nuage n'a aucune ligne « ecartee »");
    const EN_ECHEC: u64 = 5_014_372;
    let m = mesurer(&v0, EN_ECHEC).unwrap_or_else(|e| panic!("variante 0, graine {EN_ECHEC} : {e:?}"));
    assert_eq!((m.graine, m.issue), (EN_ECHEC, 2), "variante 0, graine {EN_ECHEC} : la graine et l'issue");
    assert_eq!(bits(m.raideur), Some(0), "variante 0, graine {EN_ECHEC} : K nulle");
    assert_eq!(bits(m.raideur_par_longueur), Some(0), "variante 0, graine {EN_ECHEC} : K / L nulle");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn mesurer_est_la_chaine_faite_a_la_main() {
    let variantes = variantes_a_la_main();
    assert_eq!(variantes.len(), 5, "cinq variantes faites à la main");
    let mut cas: Vec<(usize, u64)> = vec![(0, 18), (0, 5_014_372)];
    for i in 1..5 {
        for graine in [1, 2, 3] {
            cas.push((i, graine));
        }
    }
    assert_eq!(cas.len(), 14, "quatorze mesures comparées");
    let mut mesures = Vec::new();
    for (i, graine) in cas {
        let v = &variantes[i];
        let m =
            mesurer(v, graine).unwrap_or_else(|e| panic!("variante {i}, graine {graine} : la mesure échoue : {e:?}"));
        let attendue = a_la_main(v, graine);
        assert!(
            mesures_egales_au_bit(&m, &attendue),
            "variante {i}, graine {graine} : mesurer {m:?} diffère de la main {attendue:?}"
        );
        mesures.push(m);
    }
    assert!(
        mesures.iter().any(|m| m.issue == 1),
        "parmi les 14 mesures, au moins une d'issue 1 : {:?}",
        mesures.iter().map(|m| (m.graine, m.issue)).collect::<Vec<_>>()
    );
    assert!(
        mesures.iter().any(|m| m.issue == 2),
        "parmi les 14 mesures, au moins une d'issue 2 : {:?}",
        mesures.iter().map(|m| (m.graine, m.issue)).collect::<Vec<_>>()
    );
    assert!(
        mesures.iter().any(|m| m.premier_contact.is_some()),
        "parmi les 14 mesures, au moins une avec premier contact"
    );
    assert!(
        mesures.iter().any(|m| m.premier_contact.is_none()),
        "parmi les 14 mesures, au moins une sans premier contact"
    );
    assert!(
        mesures.iter().any(|m| m.mi_remplissage.is_some()),
        "parmi les 14 mesures, au moins une avec mi-remplissage"
    );
    assert!(
        mesures.iter().any(|m| m.mi_remplissage.is_none()),
        "parmi les 14 mesures, au moins une sans mi-remplissage"
    );
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn les_mesures_figees_se_refont_au_bit_pres() {
    assert_eq!(MESURES_FIGEES.len(), 13, "treize mesures figées");
    for &(source, numero, graine, attendue) in &MESURES_FIGEES {
        let v = lire(source).unwrap_or_else(|e| panic!("variante {numero} ({source}) : la lecture échoue : {e:?}"));
        let m = mesurer(&v, graine)
            .unwrap_or_else(|e| panic!("variante {numero} ({source}), graine {graine} : la mesure échoue : {e:?}"));
        let ligne = ligne_de_mesure(numero, &m);
        assert_eq!(ligne, attendue, "variante {numero}, graine {graine} : la ligne de mesure de « {source} »");
        let (numero_relu, mesure_relue) = lire_mesure(attendue)
            .unwrap_or_else(|| panic!("variante {numero}, graine {graine} : la ligne « {attendue} » se relit"));
        assert_eq!(numero_relu, numero, "variante {numero}, graine {graine} : le numéro relu de « {attendue} »");
        assert!(
            mesures_egales_au_bit(&mesure_relue, &m),
            "variante {numero}, graine {graine} : la mesure relue {mesure_relue:?} diffère de {m:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn le_dernier_pas_et_la_moitie_exacte_comptent() {
    let source18 = MESURES_FIGEES[6].0;
    let v18 = lire(source18).unwrap_or_else(|e| panic!("la variante 18 ({source18}) se lit : {e:?}"));
    let mut c18 = colonie_a_la_main(&v18, 7);
    assert!(
        c18.segments().is_empty(),
        "variante 18, graine 7, temps 0 : aucun segment, il y en a {}",
        c18.segments().len()
    );
    c18.avancer_n(26);
    let part26 = part_remplie(&c18);
    assert!(part26 < 0.5, "variante 18, graine 7, pas 26 : part remplie {part26} est sous 0.5");
    c18.avancer();
    let part27 = part_remplie(&c18);
    assert_eq!(
        part27.to_bits(),
        0.5f64.to_bits(),
        "variante 18, graine 7, pas 27 : part remplie {part27} n'a pas les bits de 0.5"
    );
    let m18 = mesurer(&v18, 7).unwrap_or_else(|e| panic!("variante 18, graine 7 : la mesure échoue : {e:?}"));
    assert_eq!(m18.mi_remplissage, Some(27), "variante 18, graine 7 : le mi-remplissage de « {source18} »");

    let source9 = MESURES_FIGEES[4].0;
    let v9 = lire(source9).unwrap_or_else(|e| panic!("la variante 9 ({source9}) se lit : {e:?}"));
    let mut c9 = colonie_a_la_main(&v9, 49);
    c9.avancer_n(99);
    let part99 = part_remplie(&c9);
    assert!(part99 < 0.5, "variante 9, graine 49, pas 99 : part remplie {part99} est sous 0.5");
    c9.avancer();
    let part100 = part_remplie(&c9);
    assert!(part100 >= 0.5, "variante 9, graine 49, pas 100 : part remplie {part100} n'atteint pas 0.5");
    assert_eq!(
        c9.temps(),
        c9.duree(),
        "variante 9, graine 49, pas 100 : le temps {} n'est pas la durée {}",
        c9.temps(),
        c9.duree()
    );
    let m9 = mesurer(&v9, 49).unwrap_or_else(|e| panic!("variante 9, graine 49 : la mesure échoue : {e:?}"));
    assert_eq!(m9.mi_remplissage, Some(100), "variante 9, graine 49 : le mi-remplissage");

    let mut c9 = colonie_a_la_main(&v9, 970);
    c9.avancer_n(99);
    assert!(!deux_plaques(&c9), "variante 9, graine 970, pas 99 : les deux plaques ne sont pas encore touchées");
    c9.avancer();
    assert!(deux_plaques(&c9), "variante 9, graine 970, pas 100 : les deux plaques sont touchées");
    let m9 = mesurer(&v9, 970).unwrap_or_else(|e| panic!("variante 9, graine 970 : la mesure échoue : {e:?}"));
    assert_eq!(m9.premier_contact, Some(100), "variante 9, graine 970 : le premier contact de « {source9} »");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn une_ligne_de_mesure_se_relit_au_bit_pres() {
    let ordinaire = Variante::ordinaire();
    let mut m = mesurer(&ordinaire, 18).unwrap_or_else(|e| panic!("variante 0, graine 18 : la mesure échoue : {e:?}"));
    let ligne = ligne_de_mesure(3, &m);
    assert_eq!(lire_mesure(&ligne), Some((3, m.clone())), "variante 0, graine 18 : la ligne « {ligne} » se relit");
    assert!(
        ligne.starts_with("mesure 3 18 1 55 54 "),
        "variante 0, graine 18 : la ligne « {ligne} » commence par « mesure 3 18 1 55 54 »"
    );

    m.mi_remplissage = None;
    m.issue = 4;
    m.raideur = None;
    m.raideur_par_longueur = None;
    m.densite = None;
    m.noeuds = 0;
    m.part_remplie = 1.0 / 3.0;
    let ligne = ligne_de_mesure(12, &m);
    assert_eq!(
        ligne, "mesure 12 18 4 55 - 0.3333333333333333 42849 7753.338528160638 - - 0 -",
        "variante 12, graine 18 : la ligne de mesure refusée"
    );
    let (numero, relue) = lire_mesure(&ligne).unwrap_or_else(|| panic!("la ligne « {ligne} » se relit"));
    assert_eq!(numero, 12, "la ligne « {ligne} » : le numéro relu");
    assert!(mesures_egales_au_bit(&relue, &m), "la ligne « {ligne} » : la mesure relue {relue:?} diffère de {m:?}");

    let espaciee = format!("  {}  ", ligne.replace(' ', "   "));
    let (numero, relue) = lire_mesure(&espaciee).unwrap_or_else(|| panic!("la ligne « {espaciee} » se relit"));
    assert_eq!(numero, 12, "la ligne espacée « {espaciee} » : le numéro relu");
    assert!(
        mesures_egales_au_bit(&relue, &m),
        "la ligne espacée « {espaciee} » : la mesure relue {relue:?} diffère de {m:?}"
    );

    let refusees = [
        "",
        "mesure 1 2",
        "mesure x 1 1 - - 0 0 0 - - 0 -",
        "point 1 1 1 - - 0 0 0 - - 0 -",
        "mesure 1 1 1 - - 0 0 0 - - 0 - 7",
        "mesure 1 1 1 - - - 0 0 - - 0 -",
        "mesure 1 1 1 - - 0 0 0 - - - -",
        "mesure 1 1 1.0 - - 0 0 0 - - 0 -",
        "mesure 1 1 1 -1 - 0 0 0 - - 0 -",
    ];
    assert_eq!(refusees.len(), 9, "neuf lignes refusées");
    for source in refusees {
        assert_eq!(lire_mesure(source), None, "la ligne « {source} » est refusée");
    }
}
