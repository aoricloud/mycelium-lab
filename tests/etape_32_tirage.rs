//! Étape 32 (marche 5) : le tirage des variantes. Les constantes et les bornes de la pièce, la reproductibilité et
//! l'empreinte du tirage de la graine 2026, le nombre fixe d'appels à l'aléa par tirage, et trois mille tirages dans
//! les bornes, lisibles et constructibles dans leur cavité.
//!
//! Ces tests s'écrivent contre le contrat de `src/recherche.rs`. Ils n'emploient, parmi les fonctions de `f64`, que
//! `min`, `max` et `to_bits`.

#[path = "etape_32/donnees.rs"]
mod donnees;

use donnees::{EMPREINTE_DU_TIRAGE, LIGNES_TIREES};
use mycelium_lab::alea::Alea;
use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::nuage3d::Cavite3d;
use mycelium_lab::recherche::{
    BORNES, Bornes, COTE, DIFFUSION, FORCE_DE_LA_MAISON, GOUTTES_MAX, LIGNES_FIXES, Moule, Variante, colonie, ligne,
    lire, tirer,
};

/// Vrai si les deux variantes sont égales au bit près : elles sont égales par `==`, et `to_bits` est le même pour le
/// substrat et pour la quantité de chaque goutte.
fn egales_au_bit(a: &Variante, b: &Variante) -> bool {
    a == b
        && a.substrat.to_bits() == b.substrat.to_bits()
        && a.gouttes.iter().zip(&b.gouttes).all(|(x, y)| x.quantite.to_bits() == y.quantite.to_bits())
}

/// Les `ligne` des `n` premières variantes tirées d'un seul `Alea::new(graine)`.
fn suite(graine: u64, n: usize) -> Vec<String> {
    let mut alea = Alea::new(graine);
    (0..n).map(|_| ligne(&tirer(&mut alea))).collect()
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn les_constantes_et_les_bornes_sont_celles_de_la_piece() {
    assert_eq!(COTE, 16);
    assert_eq!(DIFFUSION.to_bits(), 0.15f64.to_bits());
    assert_eq!(FORCE_DE_LA_MAISON.to_bits(), 10.0f64.to_bits());
    assert_eq!(GOUTTES_MAX, 2);
    assert_eq!(
        LIGNES_FIXES,
        [
            "cube 16 16 16",
            "croissance 0.4 6 35 20",
            "couplage 0.1 0.5",
            "thigmotropisme 35",
            "anastomose 0.5 10",
            "duree 100",
        ]
    );
    let attendues = Bornes {
        substrat_centiemes: (50, 200),
        goutte_pas: (2, 20),
        pas_de_goutte: 50.0,
        cote_colonne: (3, 16),
        epaisseur: (2, 5),
    };
    assert_eq!(BORNES, attendues);
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn le_tirage_est_reproductible_et_fige() {
    let lignes = suite(2026, 240);
    assert_eq!(lignes.len(), 240, "suite(2026, 240) a 240 lignes");
    assert_eq!(lignes, suite(2026, 240), "suite(2026, 240) est égale à elle-même");
    assert_ne!(lignes, suite(2027, 240), "suite(2026, 240) diffère de suite(2027, 240)");
    let mut tout = String::new();
    for l in &lignes {
        tout.push_str(l);
        tout.push('\n');
    }
    assert_eq!(sha256_hex(tout.as_bytes()), EMPREINTE_DU_TIRAGE, "l'empreinte du tirage de la graine 2026");
    for (rang, attendue) in LIGNES_TIREES {
        assert_eq!(lignes[rang - 1], attendue, "la ligne du rang {rang}");
    }
    let mut alea = Alea::new(2026);
    for (i, l) in lignes.iter().enumerate() {
        let v = tirer(&mut alea);
        let rang = i + 1;
        assert_eq!(&ligne(&v), l, "la variante {rang} se réécrit identique");
        let relue = lire(l).unwrap_or_else(|e| panic!("la variante {rang} ({l}) ne se relit pas : {e:?}"));
        assert!(egales_au_bit(&v, &relue), "la variante {rang} ({l}) se relit au bit près");
        assert_eq!(&ligne(&relue), l, "la variante {rang} ({l}) relue se réécrit identique");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn chaque_tirage_appelle_l_alea_un_nombre_fixe_de_fois() {
    let mut tireur = Alea::new(2026);
    let mut temoin = Alea::new(2026);
    let mut trois_premiers = Vec::new();
    let mut somme = 0usize;
    for rang in 1..=240 {
        let v = tirer(&mut tireur);
        let f = match v.moule {
            Moule::Plein => 0usize,
            Moule::Colonne { .. } => 4,
            Moule::Coquille { .. } | Moule::Tube { .. } => 5,
        };
        let n = 1 + f + 3 + 2 * v.gouttes.len();
        if rang <= 3 {
            trois_premiers.push(n);
        }
        somme += n;
        for _ in 0..n {
            temoin.suivant();
        }
        let apres_tirage = tireur.clone().suivant();
        let apres_temoin = temoin.clone().suivant();
        assert_eq!(apres_tirage, apres_temoin, "variante {rang} : {n} appels à l'aléa laissent le même état au témoin");
    }
    assert_eq!(trois_premiers, [13, 12, 12], "les trois premiers nombres d'appels");
    assert_eq!(somme, 2261, "la somme des nombres d'appels sur les 240 tirages");
}

#[test]
#[cfg_attr(not(feature = "etape-32"), ignore)]
fn des_milliers_de_tirages_sont_dans_la_cavite_lisibles_et_constructibles() {
    let mut alea = Alea::new(2026);
    let mut par_forme = [0usize; 4];
    let mut par_gouttes = [0usize; 3];
    let mut spores_en_z0 = 0usize;
    let mut substrat_min: Option<f64> = None;
    let mut substrat_max: Option<f64> = None;
    let cote = COTE as usize;
    for rang in 1..=3000 {
        let v = tirer(&mut alea);
        assert!(v.dans_les_bornes(), "tirage {rang} : {v:?} hors des bornes");
        assert_eq!(v.verifier(), Ok(()), "tirage {rang} : {v:?} refusé par verifier");
        assert!(!v.chimiotropisme, "tirage {rang} : {v:?} a le chimiotropisme allumé");
        assert!(
            v.moule.libre(v.spore.0, v.spore.1, v.spore.2),
            "tirage {rang} : spore {:?} hors de la cavité",
            v.spore
        );
        for (i, g) in v.gouttes.iter().enumerate() {
            assert!(
                v.moule.libre(g.x, g.y, g.z),
                "tirage {rang} : la goutte {i} ({}, {}, {}) hors de la cavité",
                g.x,
                g.y,
                g.z
            );
        }
        let c = colonie(&v, 1).unwrap_or_else(|e| panic!("tirage {rang} : {v:?} ne se construit pas : {e:?}"));
        let cavite = Cavite3d::de(&c);
        assert_eq!(cavite.libres.len(), cote * cote * cote, "tirage {rang} : la cavité du cube");
        for z in 0..cote {
            for y in 0..cote {
                for x in 0..cote {
                    let attendu = v.moule.libre(x as u32, y as u32, z as u32);
                    assert_eq!(
                        cavite.libres[(z * 16 + y) * 16 + x],
                        attendu,
                        "tirage {rang} : la case ({x}, {y}, {z}) de la cavité"
                    );
                }
            }
        }
        let cases = v.moule.cases();
        assert_eq!(cavite.cases_libres(), cases.len(), "tirage {rang} : le nombre de cases libres");
        assert!(cases.iter().any(|&(_, _, z)| z == 0), "tirage {rang} : aucune case libre en z = 0");
        assert!(cases.iter().any(|&(_, _, z)| z == 15), "tirage {rang} : aucune case libre en z = 15");
        match v.moule {
            Moule::Plein => par_forme[0] += 1,
            Moule::Colonne { .. } => par_forme[1] += 1,
            Moule::Coquille { .. } => par_forme[2] += 1,
            Moule::Tube { .. } => par_forme[3] += 1,
        }
        par_gouttes[v.gouttes.len()] += 1;
        if v.spore.2 == 0 {
            spores_en_z0 += 1;
        }
        substrat_min = Some(match substrat_min {
            None => v.substrat,
            Some(m) => m.min(v.substrat),
        });
        substrat_max = Some(match substrat_max {
            None => v.substrat,
            Some(m) => m.max(v.substrat),
        });
    }
    assert_eq!(par_forme, [731, 717, 783, 769], "les formes des 3000 tirages");
    assert_eq!(par_gouttes, [977, 1015, 1008], "les gouttes des 3000 tirages");
    assert!(spores_en_z0 >= 1, "au moins une spore en z = 0");
    assert_eq!(substrat_min.map(f64::to_bits), Some(0.5f64.to_bits()), "le plus petit substrat");
    assert_eq!(substrat_max.map(f64::to_bits), Some(2.0f64.to_bits()), "le plus grand substrat");
}
