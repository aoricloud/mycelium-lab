//! Étape 29 (M4) : le solveur creux seul (`creux`), sans les poutres en volume.
//!
//! Ce que le contrat de `src/creux.rs` fixe, et que ces tests mesurent :
//!
//! - sans renumérotation, les **nombres de `systeme`**, au bit près (la `Resolution`, le plus petit mode, le compte des
//!   termes) ;
//! - le degré minimal est celui de **sa définition** (un modèle en clair, `ordre_de_reference`), et ses opérations sont
//!   celles de l'ordre naturel sur la matrice rangée dans cet ordre ;
//! - les bits d'un petit système, écrits ici : le déterminisme entre machines ;
//! - le refus d'un mécanisme (jamais un nombre), le compte de `L` avant le calcul et le plafond, dans l'ordre des
//!   refus ;
//! - l'assemblage (`depuis_termes`, `depuis_pleine`), et les paniques.
//!
//! Chaque test porte `#[cfg_attr(not(feature = "etape-29"), ignore)]` : sans la feature il est ignoré.

#[path = "etape_13/outils.rs"]
mod outils;

#[path = "etape_29/donnees.rs"]
mod donnees;

use donnees::{creuse, imposes_au_hasard, matrice, noeuds_au_hasard, ordre_de_reference, petit_systeme};
use mycelium_lab::creux::{
    self, ErreurCreuse, MatriceCreuse, Renumerotation, Statistiques, TERMES_MAX, resoudre_avec_imposes,
};
use mycelium_lab::poutres::{Poutre, matrice_de_raideur};
use mycelium_lab::systeme::{self, Mecanisme, Resolution};
use outils::{Hasard, ecart, grille, partie_libre};

const ORDRES: [Renumerotation; 2] = [Renumerotation::Aucune, Renumerotation::DegreMinimal];

// ---------------------------------------------------------------------------------------------------------------------
// Les outils : le modèle en clair du compte de `L`, la matrice pleine des mêmes termes
// ---------------------------------------------------------------------------------------------------------------------

/// Vrai pour chaque degré de liberté qui n'est pas imposé.
fn est_libre(n: usize, imposes: &[(usize, f64)]) -> Vec<bool> {
    let mut libre = vec![true; n];
    for &(ddl, _) in imposes {
        libre[ddl] = false;
    }
    libre
}

/// Les degrés de liberté imposés, sans leurs valeurs.
fn bloques(imposes: &[(usize, f64)]) -> Vec<usize> {
    imposes.iter().map(|&(ddl, _)| ddl).collect()
}

/// Les inconnues libres dans l'ordre de leurs numéros.
fn ordre_naturel(libre: &[bool]) -> Vec<usize> {
    (0..libre.len()).filter(|&i| libre[i]).collect()
}

/// La matrice pleine des triplets, remplie comme `k[i][j] += v` à partir de zéro, dans l'ordre de la liste.
fn plein_des_termes(n: usize, termes: &[(usize, usize, f64)]) -> Vec<f64> {
    let mut a = vec![0.0; n * n];
    for &(i, j, v) in termes {
        a[i * n + j] += v;
    }
    a
}

/// `(inconnues, termes_de_a, termes_de_l)` **à la main** : le motif des termes rangés de la matrice libre, les inconnues
/// prises dans l'ordre `ordre`, puis l'élimination symbolique (le jeu d'élimination : les lignes d'une colonne
/// deviennent voisines deux à deux). Sans lire une seule valeur.
fn compte_a_la_main(k: &MatriceCreuse, libre: &[bool], ordre: &[usize]) -> (usize, usize, usize) {
    let m = ordre.len();
    let mut rang = vec![usize::MAX; k.n()];
    for (r, &ddl) in ordre.iter().enumerate() {
        rang[ddl] = r;
    }
    let mut motif = vec![vec![false; m]; m];
    for &i in ordre {
        for &j in k.ligne(i).0 {
            if libre[j] && j != i {
                motif[rang[i]][rang[j]] = true;
                motif[rang[j]][rang[i]] = true;
            }
        }
    }
    let sous_la_diagonale: usize = (0..m).map(|r| (0..r).filter(|&c| motif[r][c]).count()).sum();
    let mut termes_de_l = 0;
    for c in 0..m {
        let lignes: Vec<usize> = (c + 1..m).filter(|&r| motif[r][c]).collect();
        termes_de_l += 1 + lignes.len();
        for (a, &r) in lignes.iter().enumerate() {
            for &s in &lignes[a + 1..] {
                motif[r][s] = true;
                motif[s][r] = true;
            }
        }
    }
    (m, m + sous_la_diagonale, termes_de_l)
}

/// Le compte à la main de `k` dans l'ordre `ordre`, pour des nœuds donnés.
fn compte_dans_l_ordre(
    k: &MatriceCreuse,
    noeud_de: &[usize],
    imposes: &[(usize, f64)],
    ordre: Renumerotation,
) -> (usize, usize, usize) {
    let libre = est_libre(k.n(), imposes);
    let rangs = match ordre {
        Renumerotation::Aucune => ordre_naturel(&libre),
        Renumerotation::DegreMinimal => ordre_de_reference(k, noeud_de, &libre),
    };
    compte_a_la_main(k, &libre, &rangs)
}

fn des_uns(n: usize) -> Vec<f64> {
    vec![1.0; n]
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Vrai si `a` et `b` ont, une à une, les mêmes bits.
fn memes_bits(a: &[f64], b: &[f64]) -> bool {
    bits(a) == bits(b)
}

/// Le plafond décide, dans les deux sens : sous `termes − 1` et sous 0, `termes_de_l` est refusé (par la résolution et
/// par le plus petit mode) ; au plafond `termes`, le système est accepté et ses statistiques disent `termes`.
fn le_plafond_decide(k: &MatriceCreuse, f: &[f64], imposes: &[(usize, f64)], ordre: Renumerotation, termes: usize) {
    assert!(termes >= 1, "un système avec des inconnues a au moins un terme de L");
    for plafond in [termes - 1, 0] {
        assert_eq!(
            resoudre_avec_imposes(k, f, imposes, ordre, plafond),
            Err(ErreurCreuse::TropGrand { termes_de_l: termes }),
            "{ordre:?}, plafond {plafond}"
        );
        assert_eq!(
            creux::plus_petit_mode(k, imposes, ordre, plafond),
            Err(ErreurCreuse::TropGrand { termes_de_l: termes }),
            "{ordre:?}, plus petit mode, plafond {plafond}"
        );
    }
    let (_, stats) = resoudre_avec_imposes(k, f, imposes, ordre, termes).expect("le plafond égal à `termes` accepte");
    assert_eq!(stats.termes_de_l, termes, "{ordre:?}");
    assert!(creux::plus_petit_mode(k, imposes, ordre, termes).is_ok(), "{ordre:?} : le mode au plafond `termes`");
}

/// L'ordre naturel de `creux` contre `systeme`, nombre pour nombre : la `Resolution` entière, le plus petit mode (des
/// statistiques et de `plus_petit_mode`), et le nombre d'inconnues. Rend les statistiques.
fn naturel_contre_le_plein(
    k: &MatriceCreuse,
    plein: &[f64],
    f: &[f64],
    imposes: &[(usize, f64)],
    contexte: &str,
) -> Statistiques {
    let n = f.len();
    let oracle = systeme::resoudre_avec_imposes(plein, f, imposes).expect("la matrice libre est définie positive");
    let (resolution, stats) = resoudre_avec_imposes(k, f, imposes, Renumerotation::Aucune, TERMES_MAX)
        .unwrap_or_else(|e| panic!("{contexte} : {e:?}"));
    assert_eq!(resolution, oracle, "{contexte} : la Resolution");
    let m = n - imposes.len();
    let mode = systeme::plus_petit_mode(&partie_libre(plein, n, &bloques(imposes)), m);
    assert_eq!(stats.inconnues, m, "{contexte}");
    assert_eq!(stats.plus_petit_mode, mode, "{contexte} : le mode des statistiques");
    assert_eq!(
        creux::plus_petit_mode(k, imposes, Renumerotation::Aucune, TERMES_MAX),
        Ok(mode),
        "{contexte} : plus_petit_mode"
    );
    stats
}

// ---------------------------------------------------------------------------------------------------------------------
// S1 : l'ordre naturel est celui de `systeme`
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn l_ordre_naturel_rend_les_nombres_de_systeme_au_bit_pres() {
    // (a) des matrices pleines : toute la matrice est rangée, L est pleine.
    let mut h = Hasard(2901);
    let (mut vus, mut avec_imposes) = (0, 0);
    for essai in 0..200 {
        let n = 1 + essai % 30;
        let a = matrice(&mut h, n, n + 2, 0.1);
        let imposes = imposes_au_hasard(&mut h, n, n / 3);
        let f: Vec<f64> = (0..n).map(|_| h.pm()).collect();
        let k = MatriceCreuse::depuis_pleine(&a, n);
        let stats = naturel_contre_le_plein(&k, &a, &f, &imposes, &format!("pleine, essai {essai}"));
        let m = n - imposes.len();
        assert_eq!(stats.termes_de_a, m * (m + 1) / 2, "pleine, essai {essai} : termes de A");
        assert_eq!(stats.termes_de_l, m * (m + 1) / 2, "pleine, essai {essai} : termes de L");
        vus += 1;
        avec_imposes += usize::from(!imposes.is_empty());
    }
    assert_eq!(vus, 200, "les 200 matrices pleines sont vues");
    assert!(
        avec_imposes >= 100,
        "seulement {avec_imposes} matrices pleines avec des imposés : le test ne les mesure pas"
    );

    // (b) des matrices creuses : le compte de L est celui de l'élimination à la main.
    let mut h = Hasard(2916);
    let (mut vus, mut avec_imposes, mut remplies) = (0, 0, 0);
    for essai in 0..200 {
        let n = 2 + essai % 40;
        let termes = creuse(&mut h, n, 2 + essai % 5);
        let imposes = imposes_au_hasard(&mut h, n, n / 3);
        let f: Vec<f64> = (0..n).map(|_| h.pm()).collect();
        let k = MatriceCreuse::depuis_termes(n, &termes);
        let plein = plein_des_termes(n, &termes);
        let stats = naturel_contre_le_plein(&k, &plein, &f, &imposes, &format!("creuse, essai {essai}"));
        let noeuds: Vec<usize> = (0..n).collect();
        let (m, termes_de_a, termes_de_l) = compte_dans_l_ordre(&k, &noeuds, &imposes, Renumerotation::Aucune);
        assert_eq!(stats.inconnues, m, "creuse, essai {essai}");
        assert_eq!(stats.termes_de_a, termes_de_a, "creuse, essai {essai} : termes de A");
        assert_eq!(stats.termes_de_l, termes_de_l, "creuse, essai {essai} : termes de L à la main");
        vus += 1;
        avec_imposes += usize::from(!imposes.is_empty());
        remplies += usize::from(termes_de_l > termes_de_a);
    }
    assert_eq!(vus, 200, "les 200 matrices creuses sont vues");
    assert!(avec_imposes >= 100, "seulement {avec_imposes} matrices creuses avec des imposés");
    assert!(
        remplies >= 100,
        "seulement {remplies} matrices creuses où L a du remplissage : le compte n'est pas mesuré"
    );

    // (c) des réseaux de poutres 2D.
    let mut h = Hasard(2902);
    let mut vus = 0;
    for essai in 0..100 {
        let (largeur, hauteur) = (2 + h.jusqu_a(3), 2 + h.jusqu_a(3));
        let (noeuds, segments) = grille(&mut h, largeur, hauteur);
        let poutres: Vec<Poutre> =
            segments.iter().map(|&(a, b)| Poutre { a, b, ea: h.raideur(3), ei: h.raideur(3) }).collect();
        let n = 3 * noeuds.len();
        let a = matrice_de_raideur(&noeuds, &poutres).expect("un réseau de la grille se range");
        let imposes = vec![(0, 0.0), (1, 0.0), (4, h.pm())];
        let f: Vec<f64> = (0..n).map(|_| h.pm()).collect();
        let k = MatriceCreuse::depuis_pleine(&a, n);
        let stats = naturel_contre_le_plein(&k, &a, &f, &imposes, &format!("poutres, essai {essai}"));
        let ids: Vec<usize> = (0..n).collect();
        let (m, termes_de_a, termes_de_l) = compte_dans_l_ordre(&k, &ids, &imposes, Renumerotation::Aucune);
        assert_eq!(
            (stats.inconnues, stats.termes_de_a, stats.termes_de_l),
            (m, termes_de_a, termes_de_l),
            "essai {essai}"
        );
        vus += 1;
    }
    assert_eq!(vus, 100, "les 100 réseaux sont vus");
}

// ---------------------------------------------------------------------------------------------------------------------
// S2 : le degré minimal est celui de la définition, et les opérations sont celles de l'ordre naturel
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn le_degre_minimal_est_l_ordre_naturel_de_la_matrice_rangee_dans_l_ordre_de_reference() {
    let mut h = Hasard(2950);
    let (mut vus, mut differents) = (0, 0);
    for essai in 0..300 {
        let n = 2 + essai % 40;
        let termes = creuse(&mut h, n, 2 + essai % 5);
        let noeuds = noeuds_au_hasard(&mut h, n);
        let imposes = imposes_au_hasard(&mut h, n, n / 3);
        let f: Vec<f64> = (0..n).map(|_| h.pm()).collect();
        let k = MatriceCreuse::depuis_termes(n, &termes).avec_noeuds(noeuds.clone());

        // L'ordre de la définition, puis la matrice rangée : les libres dans cet ordre, les imposés à la suite, dans
        // l'ordre de leur liste.
        let libre = est_libre(n, &imposes);
        let ordre = ordre_de_reference(&k, &noeuds, &libre);
        let m = ordre.len();
        assert_eq!(m, n - imposes.len(), "essai {essai} : l'ordre de référence a toutes les inconnues libres");
        let mut place = vec![usize::MAX; n];
        for (r, &ddl) in ordre.iter().enumerate() {
            place[ddl] = r;
        }
        for (p, &(ddl, _)) in imposes.iter().enumerate() {
            place[ddl] = m + p;
        }
        let mut termes_ranges = Vec::new();
        for i in 0..n {
            let (colonnes, valeurs) = k.ligne(i);
            for (&j, &v) in colonnes.iter().zip(valeurs) {
                termes_ranges.push((place[i], place[j], v));
            }
        }
        let (mut noeuds_ranges, mut f_rangee) = (vec![0; n], vec![0.0; n]);
        for i in 0..n {
            noeuds_ranges[place[i]] = noeuds[i];
            f_rangee[place[i]] = f[i];
        }
        let imposes_ranges: Vec<(usize, f64)> = imposes.iter().map(|&(ddl, v)| (place[ddl], v)).collect();
        let rangee = MatriceCreuse::depuis_termes(n, &termes_ranges).avec_noeuds(noeuds_ranges);

        let (res, stats) = resoudre_avec_imposes(&k, &f, &imposes, Renumerotation::DegreMinimal, TERMES_MAX)
            .unwrap_or_else(|e| panic!("essai {essai} : {e:?}"));
        let (res_rangee, stats_rangee) =
            resoudre_avec_imposes(&rangee, &f_rangee, &imposes_ranges, Renumerotation::Aucune, TERMES_MAX)
                .unwrap_or_else(|e| panic!("essai {essai} (rangée) : {e:?}"));

        for (i, deplacement) in res.deplacements.iter().enumerate() {
            assert_eq!(
                deplacement.to_bits(),
                res_rangee.deplacements[place[i]].to_bits(),
                "essai {essai} : le déplacement {i}"
            );
        }
        assert_eq!(
            stats.plus_petit_mode.to_bits(),
            stats_rangee.plus_petit_mode.to_bits(),
            "essai {essai} : le plus petit mode"
        );
        assert_eq!(stats.inconnues, stats_rangee.inconnues, "essai {essai}");
        assert_eq!(stats.termes_de_a, stats_rangee.termes_de_a, "essai {essai} : termes de A");
        assert_eq!(stats.termes_de_l, stats_rangee.termes_de_l, "essai {essai} : termes de L");
        // Les réactions et l'énergie se somment dans l'ordre des degrés de liberté : l'arrondi seulement.
        let reactions_rangees: Vec<f64> = (0..n).map(|i| res_rangee.reactions[place[i]]).collect();
        assert!(ecart(&res.reactions, &reactions_rangees) < 1e-12, "essai {essai} : les réactions");
        assert!(ecart(&[res.energie], &[res_rangee.energie]) < 1e-12, "essai {essai} : l'énergie");

        // Le test n'est pas vide : l'ordre naturel de la matrice telle quelle rend d'autres bits.
        let (res_naturel, _) = resoudre_avec_imposes(&k, &f, &imposes, Renumerotation::Aucune, TERMES_MAX)
            .unwrap_or_else(|e| panic!("essai {essai} (naturel) : {e:?}"));
        vus += 1;
        differents += usize::from(!memes_bits(&res.deplacements, &res_naturel.deplacements));
    }
    assert_eq!(vus, 300, "les 300 matrices sont vues");
    assert!(differents >= 200, "seulement {differents} essais sur 300 où le degré minimal change les bits");
}

// ---------------------------------------------------------------------------------------------------------------------
// S3 : le degré minimal rend les mêmes nombres que le plein, à l'arrondi près
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn le_degre_minimal_rend_les_memes_nombres_a_l_arrondi_pres() {
    let mut h = Hasard(2904);
    let (mut vus, mut avec_imposes, mut avec_reactions_nulles) = (0, 0, 0);
    for essai in 0..200 {
        let n = 1 + essai % 30;
        let a = matrice(&mut h, n, n + 2, 0.1);
        let imposes = imposes_au_hasard(&mut h, n, n / 3);
        let noeuds = noeuds_au_hasard(&mut h, n);
        let f: Vec<f64> = (0..n).map(|_| h.pm()).collect();
        let k = MatriceCreuse::depuis_pleine(&a, n).avec_noeuds(noeuds);
        let oracle = systeme::resoudre_avec_imposes(&a, &f, &imposes).expect("la matrice libre est définie positive");
        let (res, stats) = resoudre_avec_imposes(&k, &f, &imposes, Renumerotation::DegreMinimal, TERMES_MAX)
            .unwrap_or_else(|e| panic!("essai {essai} : {e:?}"));
        assert!(ecart(&res.deplacements, &oracle.deplacements) < 1e-11, "essai {essai} : les déplacements");
        assert!(ecart(&res.reactions, &oracle.reactions) < 1e-11, "essai {essai} : les réactions");
        assert!(
            (res.energie - oracle.energie).abs() <= 1e-12 * oracle.energie.abs(),
            "essai {essai} : l'énergie {} contre {}",
            res.energie,
            oracle.energie
        );
        assert_eq!(stats.inconnues, n - imposes.len(), "essai {essai}");
        for &(ddl, valeur) in &imposes {
            assert_eq!(
                res.deplacements[ddl].to_bits(),
                valeur.to_bits(),
                "essai {essai} : l'imposé {ddl} garde sa valeur"
            );
        }
        let imposes_ddl = bloques(&imposes);
        for (i, reaction) in res.reactions.iter().enumerate() {
            if !imposes_ddl.contains(&i) {
                assert_eq!(reaction.to_bits(), 0.0_f64.to_bits(), "essai {essai} : la réaction {i}, hors des imposés");
                avec_reactions_nulles += 1;
            }
        }
        vus += 1;
        avec_imposes += usize::from(!imposes.is_empty());
    }
    assert_eq!(vus, 200, "les 200 matrices sont vues");
    assert!(avec_imposes >= 100, "seulement {avec_imposes} matrices avec des imposés");
    assert!(avec_reactions_nulles >= 1000, "seulement {avec_reactions_nulles} réactions hors des imposés vues");
}

// ---------------------------------------------------------------------------------------------------------------------
// S4 : les bits d'un petit système
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn les_bits_d_un_petit_systeme_sont_ceux_ecrits_ici() {
    // Recalculés à part du dépôt (`juge/bits_creux.py` : le degré minimal par sa définition, puis le Cholesky plein de
    // `systeme.rs` réécrit en Python).
    const DEPLACEMENTS: [u64; 10] = [
        0xbfe0000000000000,
        0xbfd9c6cdba0488ad,
        0x3fc03a3aa1ae4477,
        0x3fe3581d8cc0c659,
        0xbfdfaad0161c967f,
        0x3fd0000000000000,
        0x3fe2f65c70acc52b,
        0xbfbd4769b3fb32f6,
        0x3fe14fa9940cbbf5,
        0xbff10ff428730872,
    ];
    let (k, f, imposes) = petit_systeme();
    assert_eq!(imposes, vec![(5, 0.25), (0, -0.5)]);
    // L'ordre des inconnues : les nœuds 0, 1, 2, 3, 4, et dans chacun les inconnues libres par numéros croissants.
    let libre = est_libre(10, &imposes);
    assert_eq!(ordre_de_reference(&k, &[4, 4, 1, 1, 3, 3, 0, 0, 2, 2], &libre), vec![6, 7, 2, 3, 8, 9, 4, 1]);

    let (res, stats) = resoudre_avec_imposes(&k, &f, &imposes, Renumerotation::DegreMinimal, TERMES_MAX)
        .expect("le petit système se résout");
    assert_eq!(bits(&res.deplacements), DEPLACEMENTS.to_vec(), "les déplacements");
    let mut reactions = [0_u64; 10];
    reactions[0] = 0xc005e40c04cfa83e;
    reactions[5] = 0xbfc8d78196d6ef64;
    assert_eq!(bits(&res.reactions), reactions.to_vec(), "les réactions");
    assert_eq!(res.energie.to_bits(), 0x4013a26990855dae, "l'énergie");
    assert_eq!(stats.plus_petit_mode.to_bits(), 0x3ff00957be3135b1, "le plus petit mode");
    assert_eq!((stats.inconnues, stats.termes_de_a, stats.termes_de_l), (8, 24, 26));

    // Une seconde exécution : les mêmes bits.
    let (res_bis, stats_bis) = resoudre_avec_imposes(&k, &f, &imposes, Renumerotation::DegreMinimal, TERMES_MAX)
        .expect("le petit système se résout encore");
    assert_eq!(bits(&res_bis.deplacements), bits(&res.deplacements));
    assert_eq!(bits(&res_bis.reactions), bits(&res.reactions));
    assert_eq!(res_bis.energie.to_bits(), res.energie.to_bits());
    assert_eq!(stats_bis.plus_petit_mode.to_bits(), stats.plus_petit_mode.to_bits());
    assert_eq!(
        (stats_bis.inconnues, stats_bis.termes_de_a, stats_bis.termes_de_l),
        (stats.inconnues, stats.termes_de_a, stats.termes_de_l)
    );

    // L'ordre naturel : les mêmes nombres à 1e-14, d'autres bits, plus de remplissage.
    let (res_naturel, stats_naturel) = resoudre_avec_imposes(&k, &f, &imposes, Renumerotation::Aucune, TERMES_MAX)
        .expect("le petit système se résout dans l'ordre naturel");
    assert!(ecart(&res_naturel.deplacements, &res.deplacements) < 1e-14, "l'ordre naturel, à l'arrondi près");
    assert!(
        !memes_bits(&res_naturel.deplacements, &res.deplacements),
        "l'ordre naturel doit rendre d'autres bits que le degré minimal"
    );
    assert_eq!((stats_naturel.termes_de_a, stats_naturel.termes_de_l), (24, 30));
}

// ---------------------------------------------------------------------------------------------------------------------
// S5 : un système singulier ne rend jamais un nombre
// ---------------------------------------------------------------------------------------------------------------------

/// Le système est refusé comme mécanisme dans l'ordre `ordre`, pour les seconds membres `f`, et son plus petit mode
/// est `Ok(m)` avec `m` pris par `convient`.
fn est_un_mecanisme(
    k: &MatriceCreuse,
    f: &[f64],
    ordre: Renumerotation,
    convient: impl Fn(f64) -> bool,
    contexte: &str,
) {
    assert_eq!(
        resoudre_avec_imposes(k, f, &[], ordre, TERMES_MAX),
        Err(ErreurCreuse::Mecanisme),
        "{contexte}, {ordre:?} : un mécanisme ne rend jamais un nombre"
    );
    match creux::plus_petit_mode(k, &[], ordre, TERMES_MAX) {
        Ok(mode) => assert!(convient(mode), "{contexte}, {ordre:?} : le mode {mode:e}"),
        Err(e) => panic!("{contexte}, {ordre:?} : le mode rend {e:?}, jamais un refus"),
    }
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn un_systeme_singulier_ne_rend_jamais_un_nombre() {
    // Les matrices écrites : une raideur nulle ou négative ou qui n'est pas un nombre, des rangs perdus, une chaîne
    // libre, un triangle libre, une matrice de uns.
    let ecrites: [(usize, &[f64]); 10] = [
        (1, &[0.0]),
        (1, &[-1.0]),
        (1, &[f64::NAN]),
        (2, &[1.0, 1.0, 1.0, 1.0]),
        (2, &[1.0, -1.0, -1.0, 1.0]),
        (2, &[1.0, 2.0, 2.0, 1.0]),
        (2, &[0.0, 0.0, 0.0, 1.0]),
        (3, &[1.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 1.0]),
        (3, &[2.0, -1.0, -1.0, -1.0, 2.0, -1.0, -1.0, -1.0, 2.0]),
        (3, &[1.0; 9]),
    ];
    let mut vus = 0;
    for (n, a) in ecrites {
        let k = MatriceCreuse::depuis_pleine(a, n);
        for ordre in ORDRES {
            for f in [des_uns(n), vec![0.0; n]] {
                est_un_mecanisme(&k, &f, ordre, |mode| mode.is_nan() || mode <= 1e-15, &format!("écrite {a:?}"));
                vus += 1;
            }
        }
    }
    assert_eq!(vus, 40, "dix matrices, deux ordres, deux seconds membres");

    // Des matrices pleines de rang `n − 1` ou moins, des nœuds au hasard.
    let mut h = Hasard(2906);
    let mut vus = 0;
    for essai in 0..100 {
        let n = 4 + essai % 20;
        let a = matrice(&mut h, n, n - 1 - essai % 3, 0.0);
        let noeuds = noeuds_au_hasard(&mut h, n);
        let k = MatriceCreuse::depuis_pleine(&a, n).avec_noeuds(noeuds);
        for ordre in ORDRES {
            est_un_mecanisme(&k, &des_uns(n), ordre, |mode| (0.0..=1e-14).contains(&mode), &format!("essai {essai}"));
            vus += 1;
        }
    }
    assert_eq!(vus, 200, "cent matrices, deux ordres");

    for ordre in ORDRES {
        // Une inconnue sans diagonale rangée : un mécanisme, avant tout compte.
        let sans_diagonale = MatriceCreuse::depuis_termes(2, &[(0, 0, 4.0)]);
        assert_eq!(
            resoudre_avec_imposes(&sans_diagonale, &[1.0, 0.0], &[], ordre, TERMES_MAX),
            Err(ErreurCreuse::Mecanisme),
            "{ordre:?} : sans diagonale"
        );
        assert_eq!(creux::plus_petit_mode(&sans_diagonale, &[], ordre, TERMES_MAX), Ok(0.0), "{ordre:?}");

        // La même inconnue imposée à 3 : il ne reste que la première, `4 u = 1`.
        let (res, stats) = resoudre_avec_imposes(&sans_diagonale, &[1.0, 0.0], &[(1, 3.0)], ordre, TERMES_MAX)
            .expect("l'inconnue sans diagonale, imposée, ne gêne plus");
        assert_eq!(
            res,
            Resolution { deplacements: vec![0.25, 3.0], reactions: vec![0.0, 0.0], energie: 0.125 },
            "{ordre:?}"
        );
        assert_eq!(
            stats,
            Statistiques { inconnues: 1, termes_de_a: 1, termes_de_l: 1, plus_petit_mode: 1.0 },
            "{ordre:?}"
        );

        // Tout imposé : rien à résoudre, le mode est `+∞`, même sous un plafond de 0.
        let tout = MatriceCreuse::depuis_pleine(&[2.0, 1.0, 1.0, 2.0], 2);
        let (res, stats) = resoudre_avec_imposes(&tout, &[1.0, 0.0], &[(1, 1.0), (0, 2.0)], ordre, TERMES_MAX)
            .expect("tout imposé se résout");
        assert_eq!(
            res,
            Resolution { deplacements: vec![2.0, 1.0], reactions: vec![4.0, 4.0], energie: 7.0 },
            "{ordre:?}"
        );
        assert_eq!(
            stats,
            Statistiques { inconnues: 0, termes_de_a: 0, termes_de_l: 0, plus_petit_mode: f64::INFINITY },
            "{ordre:?}"
        );
        assert_eq!(creux::plus_petit_mode(&tout, &[(1, 1.0), (0, 2.0)], ordre, 0), Ok(f64::INFINITY), "{ordre:?}");
    }
    assert_eq!(ErreurCreuse::from(Mecanisme), ErreurCreuse::Mecanisme);
}

// ---------------------------------------------------------------------------------------------------------------------
// S6 : le remplissage est compté avant le calcul et borné par le plafond
// ---------------------------------------------------------------------------------------------------------------------

/// La flèche de `n` inconnues : la diagonale vaut `n`, la première ligne et la première colonne ont des uns.
fn fleche(n: usize) -> Vec<f64> {
    let mut a = vec![0.0; n * n];
    for i in 0..n {
        a[i * n + i] = n as f64;
    }
    for i in 1..n {
        a[i] = 1.0;
        a[i * n] = 1.0;
    }
    a
}

/// Les triplets d'un graphe de voisins de diagonale `diagonale`, de terme `couplage` entre voisins.
fn termes_du_graphe(n: usize, diagonale: f64, couplage: f64, voisins: &[(usize, usize)]) -> Vec<(usize, usize, f64)> {
    let mut termes: Vec<(usize, usize, f64)> = (0..n).map(|i| (i, i, diagonale)).collect();
    for &(i, j) in voisins {
        termes.push((i, j, couplage));
        termes.push((j, i, couplage));
    }
    termes
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn le_remplissage_est_compte_avant_le_calcul_et_borne_par_le_plafond() {
    // (a) la flèche : l'ordre naturel remplit tout, le degré minimal ne remplit rien.
    let n = 20;
    let k = MatriceCreuse::depuis_pleine(&fleche(n), n);
    for (ordre, attendu) in [(Renumerotation::Aucune, n * (n + 1) / 2), (Renumerotation::DegreMinimal, 2 * n - 1)] {
        let (_, stats) = resoudre_avec_imposes(&k, &des_uns(n), &[], ordre, TERMES_MAX).expect("la flèche se résout");
        assert_eq!((stats.termes_de_a, stats.termes_de_l), (2 * n - 1, attendu), "{ordre:?}");
        le_plafond_decide(&k, &des_uns(n), &[], ordre, attendu);
    }

    // (b) la même flèche avec `a[3][3] = 0` : un mécanisme, avant tout compte, même sous un plafond de 0.
    let mut trouee = fleche(n);
    trouee[3 * n + 3] = 0.0;
    let mut termes_troues = termes_du_graphe(n, n as f64, 1.0, &(1..n).map(|i| (0, i)).collect::<Vec<_>>());
    termes_troues[3] = (3, 3, 0.0);
    for k in [MatriceCreuse::depuis_pleine(&trouee, n), MatriceCreuse::depuis_termes(n, &termes_troues)] {
        for ordre in ORDRES {
            for plafond in [TERMES_MAX, 0] {
                assert_eq!(
                    resoudre_avec_imposes(&k, &des_uns(n), &[], ordre, plafond),
                    Err(ErreurCreuse::Mecanisme),
                    "{ordre:?}, plafond {plafond}"
                );
                assert_eq!(creux::plus_petit_mode(&k, &[], ordre, plafond), Ok(0.0), "{ordre:?}, plafond {plafond}");
            }
        }
    }

    // (c) `[1, 1, 1, 1]` sous un plafond de 2 : trop grand (3 termes), avant le refus du mécanisme.
    let singuliere = MatriceCreuse::depuis_pleine(&[1.0, 1.0, 1.0, 1.0], 2);
    for ordre in ORDRES {
        assert_eq!(
            resoudre_avec_imposes(&singuliere, &[1.0, 1.0], &[], ordre, 2),
            Err(ErreurCreuse::TropGrand { termes_de_l: 3 }),
            "{ordre:?}"
        );
        assert_eq!(
            resoudre_avec_imposes(&singuliere, &[1.0, 1.0], &[], ordre, 3),
            Err(ErreurCreuse::Mecanisme),
            "{ordre:?} : au plafond, le mécanisme"
        );
    }

    // (d) des matrices creuses : le compte de L est celui de l'élimination à la main, dans les deux ordres.
    let mut h = Hasard(2907);
    let mut vus = 0;
    for essai in 0..100 {
        let n = 2 + essai % 40;
        let termes = creuse(&mut h, n, 4);
        let k = MatriceCreuse::depuis_termes(n, &termes);
        let f: Vec<f64> = (0..n).map(|_| h.pm()).collect();
        let noeuds: Vec<usize> = (0..n).collect();
        for ordre in ORDRES {
            let (m, termes_de_a, termes_de_l) = compte_dans_l_ordre(&k, &noeuds, &[], ordre);
            let (_, stats) = resoudre_avec_imposes(&k, &f, &[], ordre, TERMES_MAX)
                .unwrap_or_else(|e| panic!("essai {essai}, {ordre:?} : {e:?}"));
            assert_eq!(
                (stats.inconnues, stats.termes_de_a, stats.termes_de_l),
                (m, termes_de_a, termes_de_l),
                "essai {essai}, {ordre:?}"
            );
            le_plafond_decide(&k, &f, &[], ordre, termes_de_l);
        }
        vus += 1;
    }
    assert_eq!(vus, 100, "les 100 matrices creuses sont vues");

    // (e) un terme `(1, 0)` rangé nul compte : (5, 6) dans l'ordre naturel (l'inconnue 0 joint 1 et 2 : 2 et 1 se
    // remplissent). Le degré minimal ôte d'abord l'inconnue 1 (le plus petit numéro des deux de degré un), puis 0 : `L`
    // n'a plus de remplissage.
    let k = MatriceCreuse::depuis_termes(
        3,
        &[(0, 0, 4.0), (1, 1, 4.0), (2, 2, 4.0), (1, 0, 0.0), (0, 1, 0.0), (2, 0, 1.0), (0, 2, 1.0)],
    );
    for (ordre, attendu) in [(Renumerotation::Aucune, (5, 6)), (Renumerotation::DegreMinimal, (5, 5))] {
        let (_, stats) =
            resoudre_avec_imposes(&k, &des_uns(3), &[], ordre, TERMES_MAX).expect("elle est définie positive");
        assert_eq!((stats.termes_de_a, stats.termes_de_l), attendu, "{ordre:?}");
    }

    // (f) la grille plane 8 × 8 : le numéro du nœud `(i, j)` est `p = j * 8 + i`.
    let mut voisins = Vec::new();
    for j in 0..8 {
        for i in 0..8 {
            if i + 1 < 8 {
                voisins.push((j * 8 + i, j * 8 + i + 1));
            }
            if j + 1 < 8 {
                voisins.push((j * 8 + i, (j + 1) * 8 + i));
            }
        }
    }
    let k = MatriceCreuse::depuis_termes(64, &termes_du_graphe(64, 4.5, -1.0, &voisins));
    let noeuds: Vec<usize> = (0..64).collect();
    for (ordre, attendu) in [(Renumerotation::Aucune, (176, 519)), (Renumerotation::DegreMinimal, (176, 359))] {
        let (_, stats) = resoudre_avec_imposes(&k, &des_uns(64), &[], ordre, TERMES_MAX).expect("la grille se résout");
        assert_eq!((stats.termes_de_a, stats.termes_de_l), attendu, "{ordre:?}");
        let (_, termes_de_a, termes_de_l) = compte_dans_l_ordre(&k, &noeuds, &[], ordre);
        assert_eq!((termes_de_a, termes_de_l), attendu, "{ordre:?} : à la main");
        le_plafond_decide(&k, &des_uns(64), &[], ordre, attendu.1);
    }

    // (g) la chaîne de 30 inconnues, la `i`-ième numérotée `(7 i) % 30` : le degré minimal ne remplit rien.
    let place = |i: usize| (7 * i) % 30;
    let chaine: Vec<(usize, usize)> = (0..29).map(|i| (place(i), place(i + 1))).collect();
    let k = MatriceCreuse::depuis_termes(30, &termes_du_graphe(30, 3.0, -1.0, &chaine));
    let noeuds: Vec<usize> = (0..30).collect();
    let (_, stats) = resoudre_avec_imposes(&k, &des_uns(30), &[], Renumerotation::DegreMinimal, TERMES_MAX)
        .expect("la chaîne se résout");
    assert_eq!((stats.termes_de_a, stats.termes_de_l), (59, 59), "degré minimal");
    let (_, stats) = resoudre_avec_imposes(&k, &des_uns(30), &[], Renumerotation::Aucune, TERMES_MAX)
        .expect("la chaîne se résout dans l'ordre naturel");
    assert!(stats.termes_de_l > 59, "l'ordre naturel remplit : {}", stats.termes_de_l);
    assert_eq!((stats.termes_de_a, stats.termes_de_l), (59, 80), "naturel");
    for ordre in ORDRES {
        let (m, termes_de_a, termes_de_l) = compte_dans_l_ordre(&k, &noeuds, &[], ordre);
        let (_, stats) = resoudre_avec_imposes(&k, &des_uns(30), &[], ordre, TERMES_MAX).expect("la chaîne se résout");
        assert_eq!((stats.inconnues, stats.termes_de_a, stats.termes_de_l), (m, termes_de_a, termes_de_l), "{ordre:?}");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// S7 : l'assemblage
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_matrice_creuse_s_assemble_comme_une_pleine() {
    // Plusieurs triplets à la même place s'ajoutent dans l'ordre, à partir de zéro ; `-0.0` rangé devient `0.0`.
    let k = MatriceCreuse::depuis_termes(
        3,
        &[(1, 1, 0.1), (1, 1, 0.2), (1, 1, 0.3), (2, 2, -0.0), (0, 0, 1.0), (1, 2, 0.5), (1, 0, 0.25)],
    );
    let dans_l_ordre: f64 = ((0.0 + 0.1) + 0.2) + 0.3;
    assert_eq!(k.n(), 3);
    assert_eq!(k.terme(1, 1).to_bits(), dans_l_ordre.to_bits(), "la somme dans l'ordre de la liste");
    assert_ne!(k.terme(1, 1).to_bits(), (0.1 + (0.2 + 0.3_f64)).to_bits(), "pas dans un autre ordre");
    assert_eq!(k.terme(2, 2).to_bits(), 0.0_f64.to_bits(), "-0.0 rangé devient +0.0");
    assert_eq!(k.ligne(2), (&[2_usize][..], &[0.0][..]), "le zéro est rangé");
    assert_eq!(k.termes(), 5, "(0,0), (1,0), (1,1), (1,2), (2,2)");
    // Les colonnes d'une ligne sont croissantes, quel que soit l'ordre des triplets.
    assert_eq!(k.ligne(1).0, &[0, 1, 2]);
    assert_eq!(bits(k.ligne(1).1), bits(&[0.25, dans_l_ordre, 0.5]));
    assert_eq!(k.terme(0, 2), 0.0, "un terme non rangé est zéro");

    // Deux triplets qui s'annulent laissent un terme rangé nul.
    let k = MatriceCreuse::depuis_termes(2, &[(0, 1, 1.5), (0, 1, -1.5), (1, 1, 1.0)]);
    assert_eq!(k.termes(), 2);
    assert_eq!(k.ligne(0), (&[1_usize][..], &[0.0][..]));
    assert_eq!(k.terme(0, 1).to_bits(), 0.0_f64.to_bits());

    // `NaN` est un terme non nul ; `-0.0` d'une matrice pleine est un zéro, pas rangé.
    let k = MatriceCreuse::depuis_pleine(&[1.0, 0.0, f64::NAN, 2.0], 2);
    assert_eq!(k.termes(), 3);
    assert!(k.terme(1, 0).is_nan(), "le NaN est rangé");
    assert_eq!(k.ligne(0), (&[0_usize][..], &[1.0][..]));
    let k = MatriceCreuse::depuis_pleine(&[1.0, -0.0, 0.0, 2.0], 2);
    assert_eq!(k.termes(), 2, "les zéros ne sont pas rangés");
    assert_eq!(k.ligne(0), (&[0_usize][..], &[1.0][..]));
    assert_eq!(k.ligne(1), (&[1_usize][..], &[2.0][..]));

    // Le produit : chaque ligne sommée dans l'ordre de ses colonnes, à partir de zéro.
    let k = MatriceCreuse::depuis_pleine(&[0.1, 0.2, 0.3, 0.2, 1.0, 0.0, 0.3, 0.0, 1.0], 3);
    assert_eq!(k.termes(), 7);
    let y = k.produit(&[1.0; 3]);
    assert_eq!(y[0].to_bits(), (((0.0 + 0.1) + 0.2) + 0.3_f64).to_bits(), "la ligne 0 du produit");
    assert_eq!(y[1].to_bits(), ((0.0 + 0.2) + 1.0_f64).to_bits(), "la ligne 1 du produit");
    assert_eq!(y[2].to_bits(), ((0.0 + 0.3) + 1.0_f64).to_bits(), "la ligne 2 du produit");

    // La matrice vide se résout : rien à calculer.
    let vide = MatriceCreuse::depuis_termes(0, &[]);
    assert_eq!((vide.n(), vide.termes()), (0, 0));
    for ordre in ORDRES {
        let (res, stats) =
            resoudre_avec_imposes(&vide, &[], &[], ordre, TERMES_MAX).expect("la matrice vide se résout");
        assert_eq!(res, Resolution { deplacements: vec![], reactions: vec![], energie: 0.0 }, "{ordre:?}");
        assert_eq!(
            stats,
            Statistiques { inconnues: 0, termes_de_a: 0, termes_de_l: 0, plus_petit_mode: f64::INFINITY },
            "{ordre:?}"
        );
        assert_eq!(creux::plus_petit_mode(&vide, &[], ordre, TERMES_MAX), Ok(f64::INFINITY), "{ordre:?}");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// S8 à S12 : les paniques
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
#[should_panic(expected = "imposé deux fois")]
fn un_degre_de_liberte_impose_deux_fois_panique() {
    let k = MatriceCreuse::depuis_pleine(&[2.0, 1.0, 1.0, 2.0], 2);
    let _ = resoudre_avec_imposes(&k, &[0.0, 0.0], &[(1, 0.0), (1, 1.0)], Renumerotation::DegreMinimal, TERMES_MAX);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
#[should_panic(expected = "imposé deux fois")]
fn un_degre_de_liberte_impose_hors_de_la_matrice_panique() {
    let k = MatriceCreuse::depuis_pleine(&[2.0, 1.0, 1.0, 2.0], 2);
    let _ = creux::plus_petit_mode(&k, &[(2, 0.0)], Renumerotation::DegreMinimal, TERMES_MAX);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
#[should_panic(expected = "forces sont attendues")]
fn un_second_membre_mal_compte_panique() {
    let k = MatriceCreuse::depuis_pleine(&[2.0, 1.0, 1.0, 2.0], 2);
    let _ = resoudre_avec_imposes(&k, &[0.0], &[], Renumerotation::DegreMinimal, TERMES_MAX);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
#[should_panic(expected = "hors d'une matrice")]
fn un_terme_hors_de_la_matrice_panique() {
    let _ = MatriceCreuse::depuis_termes(2, &[(0, 2, 1.0)]);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
#[should_panic(expected = "un nœud par inconnue")]
fn des_noeuds_mal_comptes_paniquent() {
    let _ = MatriceCreuse::depuis_pleine(&[1.0], 1).avec_noeuds(vec![0, 0]);
}
