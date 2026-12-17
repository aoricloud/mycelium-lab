//! Étape 32 : les critères, la médiane, les quartiles de Tukey, l'écart interquartile, le bilan d'une variante sur ses
//! graines, le classement des bilans et la supériorité de Mann-Whitney. Les valeurs attendues sont celles du cahier du
//! juge, sans aucune tolérance : les bits des flottants sont comparés là où un zéro signé ou l'infini compte.
//!
//! Ces tests s'écrivent contre le contrat de `src/recherche.rs`. Ils n'emploient, parmi les fonctions de `f64`, que `+`, `/`, `to_bits` et `is_nan`.

use mycelium_lab::recherche::{
    Bilan, Critere, Mesure, Sens, bilan, classer, ecart_interquartile, mediane, quartiles, superiorite,
};

const INF: f64 = f64::INFINITY;

/// Une mesure réduite à ses champs utiles : un premier contact absent, la part remplie à 0,5, 10 segments, une longueur
/// de 4,0, une densité de 1,0, 5 nœuds, `k` pour la raideur et `k / 4.0` pour la raideur par son poids.
fn mesure(graine: u64, issue: u32, k: Option<f64>, mi: Option<u32>) -> Mesure {
    Mesure {
        graine,
        premier_contact: None,
        mi_remplissage: mi,
        part_remplie: 0.5,
        segments: 10,
        longueur: 4.0,
        densite: Some(1.0),
        issue,
        raideur: k,
        noeuds: 5,
        raideur_par_longueur: k.map(|k| k / 4.0),
    }
}

/// Un bilan de six graines qui relient toutes les plaques, sans refus, dont la médiane, les quartiles, le minimum et le
/// maximum valent `m`.
fn de_mediane(variante: usize, m: f64) -> Bilan {
    Bilan { variante, graines: 6, mediane: m, q1: m, q3: m, min: m, max: m, relient: 6, refus: 0 }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn les_criteres_ont_leur_valeur_et_leur_sens() {
    assert_eq!(Critere::TOUS, [Critere::Raideur, Critere::RaideurParPoids, Critere::Remplissage], "Critere::TOUS");
    let noms: Vec<&str> = Critere::TOUS.iter().map(|c| c.nom()).collect();
    assert_eq!(noms, ["raideur", "raideur-par-poids", "remplissage"], "les noms des critères");
    let sens: Vec<Sens> = Critere::TOUS.iter().map(|c| c.sens()).collect();
    assert_eq!(sens, [Sens::PlusGrand, Sens::PlusGrand, Sens::PlusPetit], "les sens des critères {:?}", Critere::TOUS);

    let m = mesure(1, 1, Some(6.0), Some(40));
    assert_eq!(Critere::TOUS.map(|c| c.valeur(&m)), [6.0, 1.5, 40.0], "graine 1 : {:?}", m);
    let m = mesure(2, 2, Some(0.0), None);
    assert_eq!(Critere::TOUS.map(|c| c.valeur(&m)), [0.0, 0.0, INF], "graine 2 : {:?}", m);
    for issue in [3, 4, 5] {
        let m = mesure(3, issue, None, Some(12));
        assert_eq!(Critere::TOUS.map(|c| c.valeur(&m)), [0.0, 0.0, 12.0], "graine 3, issue {issue} : {:?}", m);
    }
    let m = mesure(4, 4, Some(8.0), Some(7));
    assert_eq!(Critere::TOUS.map(|c| c.valeur(&m)), [8.0, 2.0, 7.0], "graine 4 : {:?}", m);
    let m = mesure(5, 1, None, None);
    assert_eq!(Critere::TOUS.map(|c| c.valeur(&m)), [0.0, 0.0, INF], "graine 5 : {:?}", m);

    assert!(Sens::PlusGrand.bat(2.0, 1.0), "PlusGrand : 2 bat 1");
    assert!(!Sens::PlusGrand.bat(1.0, 1.0), "PlusGrand : 1 ne bat pas 1");
    assert!(!Sens::PlusGrand.bat(1.0, 2.0), "PlusGrand : 1 ne bat pas 2");
    assert!(Sens::PlusPetit.bat(1.0, 2.0), "PlusPetit : 1 bat 2");
    assert!(!Sens::PlusPetit.bat(1.0, 1.0), "PlusPetit : 1 ne bat pas 1");
    assert!(!Sens::PlusPetit.bat(2.0, 1.0), "PlusPetit : 2 ne bat pas 1");
    assert!(!Sens::PlusPetit.bat(INF, INF), "PlusPetit : INF ne bat pas INF");
    assert!(!Sens::PlusGrand.bat(INF, INF), "PlusGrand : INF ne bat pas INF");
    assert!(Sens::PlusPetit.bat(99.0, INF), "PlusPetit : 99 bat INF");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn la_mediane_suit_l_ordre_total_et_la_moyenne_ecrite() {
    assert_eq!(mediane(&[]), None, "aucune valeur");
    assert_eq!(mediane(&[5.0]), Some(5.0), "[5.0]");
    assert_eq!(mediane(&[3.0, 1.0, 2.0]), Some(2.0), "[3.0, 1.0, 2.0]");
    assert_eq!(mediane(&[4.0, 1.0, 3.0, 2.0]), Some(2.5), "[4.0, 1.0, 3.0, 2.0]");
    let m = mediane(&[INF, 1.0]).expect("deux valeurs");
    assert_eq!(m.to_bits(), INF.to_bits(), "[INF, 1.0]");
    let m = mediane(&[INF, 1.0, INF]).expect("trois valeurs");
    assert_eq!(m.to_bits(), INF.to_bits(), "[INF, 1.0, INF]");
    let m = mediane(&[0.5, 0.1]).expect("deux valeurs");
    assert_eq!(m.to_bits(), 0x3fd3_3333_3333_3333, "[0.5, 0.1]");
    let attendue = (0.1 + 0.2) / 2.0f64;
    let m = mediane(&[0.1, 0.2]).expect("deux valeurs");
    assert_eq!(m.to_bits(), attendue.to_bits(), "[0.1, 0.2]");
    let m = mediane(&[f64::MAX, f64::MAX]).expect("deux valeurs");
    assert_eq!(m.to_bits(), INF.to_bits(), "[f64::MAX, f64::MAX]");
    let m = mediane(&[0.0, -0.0, -1.0]).expect("trois valeurs");
    assert_eq!(m.to_bits(), 0x8000_0000_0000_0000, "[0.0, -0.0, -1.0]");
    let m = mediane(&[-0.0, 0.0, 1.0]).expect("trois valeurs");
    assert_eq!(m.to_bits(), 0, "[-0.0, 0.0, 1.0]");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn les_quartiles_sont_les_charnieres_de_tukey() {
    assert_eq!(quartiles(&[]), None, "aucune valeur");
    let base = [10.0, 0.0, 50.0, 20.0, 40.0, 30.0, 70.0, 60.0, 90.0, 80.0];
    let attendus = [
        [10.0, 10.0, 10.0],
        [0.0, 5.0, 10.0],
        [5.0, 10.0, 30.0],
        [5.0, 15.0, 35.0],
        [10.0, 20.0, 40.0],
        [10.0, 25.0, 40.0],
        [15.0, 30.0, 45.0],
        [15.0, 35.0, 55.0],
        [20.0, 40.0, 60.0],
        [20.0, 45.0, 70.0],
    ];
    assert_eq!(attendus.len(), 10, "dix préfixes");
    for (i, attendu) in attendus.iter().enumerate() {
        let n = i + 1;
        assert_eq!(quartiles(&base[..n]), Some(*attendu), "base, n = {n}");
    }
    let decroissants: Vec<f64> = (0..40).rev().map(|i| i as f64).collect();
    assert_eq!(quartiles(&decroissants), Some([9.5, 19.5, 29.5]), "les entiers de 39 à 0");
    let a: Vec<f64> = (0..40).map(|i| ((i * 37) % 23) as f64).collect();
    let b: Vec<f64> = (0..40).map(|j| ((j * 53 + 5) % 29) as f64).collect();
    assert_eq!(quartiles(&a), Some([5.0, 11.0, 16.5]), "a");
    assert_eq!(quartiles(&b), Some([6.5, 14.0, 21.5]), "b");
    assert_eq!(quartiles(&[INF, 30.0, INF, 10.0, INF, 20.0]), Some([20.0, INF, INF]), "infinis");
    let q = quartiles(&[0.0, -0.0, -0.0]).expect("trois valeurs");
    assert_eq!(
        [q[0].to_bits(), q[1].to_bits(), q[2].to_bits()],
        [0x8000_0000_0000_0000, 0x8000_0000_0000_0000, 0],
        "[0.0, -0.0, -0.0]"
    );
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn l_ecart_interquartile_et_les_infinis() {
    assert_eq!(ecart_interquartile(&[]), None, "aucune valeur");
    let base = [10.0, 0.0, 50.0, 20.0, 40.0, 30.0, 70.0, 60.0, 90.0, 80.0];
    let attendus = [0.0, 10.0, 25.0, 30.0, 30.0, 30.0, 30.0, 40.0, 40.0, 50.0];
    assert_eq!(attendus.len(), 10, "dix préfixes");
    for (i, attendu) in attendus.iter().enumerate() {
        let n = i + 1;
        assert_eq!(ecart_interquartile(&base[..n]), Some(*attendu), "base, n = {n}");
    }
    assert_eq!(ecart_interquartile(&[INF, INF, INF, 1.0]), Some(0.0), "[INF, INF, INF, 1.0]");
    assert_eq!(ecart_interquartile(&[INF]), Some(0.0), "[INF]");
    let e = ecart_interquartile(&[INF, INF, 2.0, 1.0]).expect("quatre valeurs");
    assert_eq!(e.to_bits(), INF.to_bits(), "[INF, INF, 2.0, 1.0]");
    assert_eq!(
        ecart_interquartile(&[10.0, 0.0, 50.0, 20.0, 40.0, 30.0]),
        Some(30.0),
        "[10.0, 0.0, 50.0, 20.0, 40.0, 30.0]"
    );
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn le_bilan_compte_les_graines_qui_relient_et_les_refus() {
    let mesures = [
        mesure(1, 1, Some(8.0), Some(50)),
        mesure(2, 2, Some(0.0), None),
        mesure(3, 1, Some(4.0), Some(70)),
        mesure(4, 3, None, Some(60)),
        mesure(5, 1, Some(2.0), Some(90)),
        mesure(6, 1, Some(6.0), Some(80)),
    ];
    assert_eq!(
        bilan(7, &mesures, Critere::Raideur),
        Some(Bilan {
            variante: 7,
            graines: 6,
            mediane: 3.0,
            q1: 0.0,
            q3: 6.0,
            min: 0.0,
            max: 8.0,
            relient: 4,
            refus: 1,
        }),
        "variante 7, Raideur, graines 1 à 6"
    );
    let b = bilan(7, &mesures, Critere::Remplissage).expect("variante 7, Remplissage");
    assert_eq!(
        (b.mediane, b.q1, b.q3, b.min, b.max),
        (75.0, 60.0, 90.0, 50.0, INF),
        "variante 7, Remplissage, graines 1 à 6"
    );
    let b = bilan(7, &mesures, Critere::RaideurParPoids).expect("variante 7, RaideurParPoids");
    assert_eq!(
        (b.mediane, b.q1, b.q3, b.min, b.max),
        (0.75, 0.0, 1.5, 0.0, 2.0),
        "variante 7, RaideurParPoids, graines 1 à 6"
    );
    assert_eq!(bilan(7, &[], Critere::Raideur), None, "variante 7, aucune mesure");

    let graines_9 = [
        mesure(9, 1, Some(1.0), Some(5)),
        mesure(9, 2, Some(0.0), None),
        mesure(9, 3, None, None),
        mesure(9, 4, None, Some(9)),
        mesure(9, 5, None, None),
    ];
    let b = bilan(2, &graines_9, Critere::Raideur).expect("variante 2, Raideur, graine 9");
    assert_eq!((b.graines, b.relient, b.refus), (5, 1, 3), "variante 2, Raideur, comptes, graine 9");
    assert_eq!((b.mediane, b.q1, b.q3, b.min, b.max), (0.0, 0.0, 0.0, 0.0, 1.0), "variante 2, Raideur, graine 9");
    let b = bilan(2, &graines_9, Critere::Remplissage).expect("variante 2, Remplissage, graine 9");
    assert_eq!((b.mediane, b.q1, b.q3, b.min, b.max), (INF, 9.0, INF, 5.0, INF), "variante 2, Remplissage, graine 9");

    let zeros = [mesure(1, 2, Some(0.0), None), mesure(2, 2, Some(-0.0), None)];
    let b = bilan(3, &zeros, Critere::Raideur).expect("variante 3, Raideur, zéros signés");
    assert_eq!(b.min.to_bits(), 0x8000_0000_0000_0000, "variante 3, min, graines 1 et 2");
    assert_eq!(b.max.to_bits(), 0, "variante 3, max, graines 1 et 2");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn classer_range_par_mediane_puis_par_numero_puis_par_rang() {
    let bilans = [de_mediane(4, 2.0), de_mediane(1, 5.0), de_mediane(9, 2.0), de_mediane(0, INF), de_mediane(3, INF)];
    assert_eq!(classer(&bilans, Critere::Raideur), vec![3, 4, 1, 0, 2], "Raideur, variantes 4, 1, 9, 0, 3");
    assert_eq!(
        classer(&bilans, Critere::RaideurParPoids),
        vec![3, 4, 1, 0, 2],
        "RaideurParPoids, variantes 4, 1, 9, 0, 3"
    );
    assert_eq!(classer(&bilans, Critere::Remplissage), vec![0, 2, 1, 3, 4], "Remplissage, variantes 4, 1, 9, 0, 3");
    assert!(classer(&[], Critere::Raideur).is_empty(), "Raideur, aucun bilan");

    let egaux = [de_mediane(2, 1.0), de_mediane(2, 1.0), de_mediane(1, 1.0)];
    assert_eq!(classer(&egaux, Critere::Raideur), vec![2, 0, 1], "Raideur, variantes 2, 2, 1");
    assert_eq!(classer(&egaux, Critere::Remplissage), vec![2, 0, 1], "Remplissage, variantes 2, 2, 1");

    let signes = [de_mediane(1, -0.0), de_mediane(2, 0.0)];
    assert_eq!(classer(&signes, Critere::Raideur), vec![1, 0], "Raideur, variantes 1 (-0.0), 2 (0.0)");
    assert_eq!(classer(&signes, Critere::Remplissage), vec![0, 1], "Remplissage, variantes 1 (-0.0), 2 (0.0)");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn la_superiorite_est_le_u_de_mann_whitney_divise() {
    let cas = [
        (&[2.0][..], &[1.0][..], Sens::PlusGrand, 1.0),
        (&[1.0][..], &[2.0][..], Sens::PlusGrand, 0.0),
        (&[1.0][..], &[1.0][..], Sens::PlusGrand, 0.5),
        (&[1.0][..], &[2.0][..], Sens::PlusPetit, 1.0),
        (&[1.0, 5.0, 9.0][..], &[4.0][..], Sens::PlusGrand, 2.0 / 3.0),
        (&[1.0, 2.0, 3.0][..], &[2.0, 2.0][..], Sens::PlusGrand, 0.5),
        (&[1.0, 2.0, 2.0, 5.0][..], &[2.0, 3.0, 4.0][..], Sens::PlusGrand, 4.0 / 12.0),
        (&[INF, 3.0][..], &[INF][..], Sens::PlusPetit, 0.75),
    ];
    assert_eq!(cas.len(), 8, "huit cas de supériorité");
    for (a, b, sens, attendu) in cas {
        assert_eq!(superiorite(a, b, sens), attendu, "a = {a:?}, b = {b:?}, sens = {sens:?}");
    }
    let a = [1.0, 4.0, 4.0, 7.0];
    let b = [2.0, 4.0, 9.0];
    assert_eq!(superiorite(&a, &b, Sens::PlusGrand), 10.0 / 24.0, "a = {a:?}, b = {b:?}");
    assert_eq!(superiorite(&b, &a, Sens::PlusGrand), 14.0 / 24.0, "b = {b:?}, a = {a:?}");

    let quarante_a: Vec<f64> = (0..40).map(|i| ((i * 37) % 23) as f64).collect();
    let quarante_b: Vec<f64> = (0..40).map(|j| ((j * 53 + 5) % 29) as f64).collect();
    assert_eq!(
        superiorite(&quarante_a, &quarante_b, Sens::PlusGrand),
        1242.0 / 3200.0,
        "a et b de 40 valeurs, PlusGrand"
    );
    assert_eq!(
        superiorite(&quarante_a, &quarante_b, Sens::PlusPetit),
        1958.0 / 3200.0,
        "a et b de 40 valeurs, PlusPetit"
    );
    assert_eq!(
        superiorite(&quarante_b, &quarante_a, Sens::PlusGrand),
        1958.0 / 3200.0,
        "b et a de 40 valeurs, PlusGrand"
    );
    assert!(superiorite(&[], &[1.0], Sens::PlusGrand).is_nan(), "a vide, b = [1.0]");
    assert!(superiorite(&[1.0], &[], Sens::PlusGrand).is_nan(), "a = [1.0], b vide");
}
