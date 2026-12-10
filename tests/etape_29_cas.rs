//! Étape 29 (M4) : la matrice de la poutre en volume et les cas d'école exacts : la matrice contre la forme des cours
//! (`Tᵀ k T`, pour n'importe quel repère de section), contre la 2D (une poutre le long d'un axe, une poutre du plan
//! `xy`) et en fractions exactes (la console oblique, de direction `(2, 3, 6)/7`), puis les consoles, l'arbre, l'étoile
//! et les portiques de l'étape 14 tournés dans l'espace, dont les nombres sont des fractions calculées à part.
//!
//! Partout `EA = 5`, `EI = 3`, `GJ = 2`, sauf mention. Les nombres exacts sont comparés à `2e-12 ×` leur valeur (ou
//! `2e-12 ×` l'échelle du cas quand l'exact est zéro) : une erreur de formule fait des écarts de 1e-2 à 1.

#[path = "etape_29/donnees.rs"]
mod donnees;
#[path = "etape_13/outils.rs"]
mod outils;

use donnees::{CasPlan, cas_plans, termes_ecrits_du_contrat};
use mycelium_lab::poutres;
use mycelium_lab::poutres3d::{
    Noeud3d, Poutre3d, SolutionPoutres3d, matrice_de_la_poutre, matrice_de_raideur, resoudre,
};
use mycelium_lab::raideur::{Appui, Charge, Noeud};
use outils::Hasard;

const TOLERANCE: f64 = 2e-12;
const EA: f64 = 5.0;
const EI: f64 = 3.0;
const GJ: f64 = 2.0;

type M12 = [[f64; 12]; 12];

/// La plus grande valeur absolue de `valeurs`.
fn plus_grand(valeurs: &[f64]) -> f64 {
    valeurs.iter().fold(0.0_f64, |m, v| m.max(v.abs()))
}

/// Chaque nombre calculé à `2e-12 × |exact|` près, ou à `2e-12 × échelle` près quand l'exact est zéro.
fn compare(quoi: &str, calcules: &[f64], exacts: &[f64], echelle: f64) {
    assert_eq!(
        calcules.len(),
        exacts.len(),
        "{quoi} : {} nombres calculés pour {} exacts",
        calcules.len(),
        exacts.len()
    );
    assert!(!exacts.is_empty(), "{quoi} : aucun nombre à comparer");
    assert!(echelle > 0.0, "{quoi} : une échelle nulle ne mesure rien");
    for (q, (calcule, exact)) in calcules.iter().zip(exacts).enumerate() {
        let tolerance = TOLERANCE * if *exact == 0.0 { echelle } else { exact.abs() };
        assert!(
            (calcule - exact).abs() <= tolerance,
            "{quoi}[{q}] : {calcule:e} au lieu de {exact:e} (tolérance {tolerance:e})"
        );
    }
}

fn noeud(x: f64, y: f64, z: f64) -> Noeud3d {
    Noeud3d { x, y, z }
}

fn poutre(a: usize, b: usize) -> Poutre3d {
    Poutre3d { a, b, ea: EA, ei: EI, gj: GJ }
}

/// Les six degrés de liberté du nœud `n` tenus à zéro.
fn encastre(n: usize) -> Vec<Appui> {
    (0..6).map(|axe| Appui { noeud: n, axe, valeur: 0.0 }).collect()
}

fn charge(noeud: usize, axe: usize, valeur: f64) -> Charge {
    Charge { noeud, axe, valeur }
}

fn resolu(noeuds: &[Noeud3d], poutres: &[Poutre3d], appuis: &[Appui], charges: &[Charge]) -> SolutionPoutres3d {
    resoudre(noeuds, poutres, appuis, charges).expect("un cas d'école bien tenu se résout")
}

fn scalaire(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn vectoriel(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn normer(v: [f64; 3]) -> [f64; 3] {
    let n = scalaire(v, v).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

/// Les six nombres de `a` suivis des six de `b` : les degrés de liberté de deux nœuds.
fn deux(a: [f64; 6], b: [f64; 6]) -> Vec<f64> {
    a.into_iter().chain(b).collect()
}

/// Les efforts attendus d'une poutre ; les zéros par défaut.
#[derive(Clone, Copy)]
struct AttenduPoutre {
    normal: f64,
    torsion: f64,
    flexion_a: [f64; 3],
    flexion_b: [f64; 3],
    energie: f64,
    extremites: Option<[f64; 12]>,
}

const NULLE: AttenduPoutre = AttenduPoutre {
    normal: 0.0,
    torsion: 0.0,
    flexion_a: [0.0; 3],
    flexion_b: [0.0; 3],
    energie: 0.0,
    extremites: None,
};

/// Une solution contre ses nombres exacts : déplacements, réactions, efforts de chaque poutre et énergie du réseau,
/// l'échelle des zéros étant la plus grande valeur exacte du cas (énergies exclues).
fn verifie(
    quoi: &str,
    s: &SolutionPoutres3d,
    deplacements: &[f64],
    reactions: &[f64],
    poutres: &[AttenduPoutre],
    energie: f64,
) {
    assert_eq!(s.efforts.len(), poutres.len(), "{quoi} : le nombre de poutres");
    let mut tout: Vec<f64> = deplacements.iter().chain(reactions).copied().collect();
    for p in poutres {
        tout.extend([p.normal, p.torsion]);
        tout.extend(p.flexion_a);
        tout.extend(p.flexion_b);
    }
    let echelle = plus_grand(&tout);
    compare(&format!("{quoi} : déplacements"), &s.deplacements, deplacements, echelle);
    compare(&format!("{quoi} : réactions"), &s.reactions, reactions, echelle);
    for (i, (calculees, attendues)) in s.efforts.iter().zip(poutres).enumerate() {
        let (quoi, c) = (format!("{quoi} : poutre {i}"), calculees);
        compare(&format!("{quoi} : effort normal"), &[c.normal], &[attendues.normal], echelle);
        compare(&format!("{quoi} : torsion"), &[c.torsion], &[attendues.torsion], echelle);
        compare(&format!("{quoi} : flexion en a"), &c.flexion_a, &attendues.flexion_a, echelle);
        compare(&format!("{quoi} : flexion en b"), &c.flexion_b, &attendues.flexion_b, echelle);
        compare(&format!("{quoi} : énergie"), &[c.energie], &[attendues.energie], echelle);
        if let Some(extremites) = attendues.extremites {
            compare(&format!("{quoi} : extrémités"), &c.extremites, &extremites, echelle);
        }
    }
    compare(&format!("{quoi} : énergie du réseau"), &[s.energie], &[energie], echelle);
}

/// La console oblique des cas K5 à K8 : de `(0, 0, 0)` à `(2, 3, 6)`, de longueur 7 et de direction `(2, 3, 6)/7`,
/// encastrée en `a`.
fn console_oblique() -> (Vec<Noeud3d>, Vec<Poutre3d>, Vec<Appui>) {
    (vec![noeud(0.0, 0.0, 0.0), noeud(2.0, 3.0, 6.0)], vec![poutre(0, 1)], encastre(0))
}

const E_OBLIQUE: [f64; 3] = [2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0];

// ---------------------------------------------------------------------------------------------------------------------
// La matrice de la poutre
// ---------------------------------------------------------------------------------------------------------------------

/// Le repère de section de `e` sans trigonométrie : l'axe le plus éloigné de `e`, projeté sur le plan de la section,
/// puis tourné de `(c, s)/√(c² + s²)`. Les lignes sont `e`, `y'` et `z' = e × y'`.
fn repere_de_section(e: [f64; 3], c: f64, s: f64) -> [[f64; 3]; 3] {
    let k = (1..3).fold(0, |k, i| if e[i].abs() < e[k].abs() { i } else { k });
    let projete = std::array::from_fn(|i| if i == k { 1.0 - e[k] * e[i] } else { -(e[k] * e[i]) });
    let u1 = normer(projete);
    let u2 = vectoriel(e, u1);
    let n = (c * c + s * s).sqrt();
    let (c, s) = (c / n, s / n);
    let y: [f64; 3] = std::array::from_fn(|i| c * u1[i] + s * u2[i]);
    [e, y, vectoriel(e, y)]
}

/// Les 26 termes du triangle supérieur de la matrice 12 × 12 de l'élément de portique spatial dans son repère
/// (`x'` selon la poutre), pour `[u, v, w, θx, θy, θz]` du nœud `a` puis du nœud `b` : l'étirement, la torsion, la
/// flexion dans le plan `x'y'` (`v`, `θz`) et dans le plan `x'z'` (`w`, `θy`, dont les couplages changent de signe).
fn matrice_des_cours(l: f64, ea: f64, ei: f64, gj: f64) -> M12 {
    let (a, b, t) = (ea / l, ei / (l * l * l), gj / l);
    let (b12, b6l, b4l2, b2l2) = (12.0 * b, 6.0 * b * l, 4.0 * b * l * l, 2.0 * b * l * l);
    let termes = [
        (0, 0, a),
        (0, 6, -a),
        (6, 6, a),
        (3, 3, t),
        (3, 9, -t),
        (9, 9, t),
        (1, 1, b12),
        (1, 5, b6l),
        (1, 7, -b12),
        (1, 11, b6l),
        (5, 5, b4l2),
        (5, 7, -b6l),
        (5, 11, b2l2),
        (7, 7, b12),
        (7, 11, -b6l),
        (11, 11, b4l2),
        (2, 2, b12),
        (2, 4, -b6l),
        (2, 8, -b12),
        (2, 10, -b6l),
        (4, 4, b4l2),
        (4, 8, b6l),
        (4, 10, b2l2),
        (8, 8, b12),
        (8, 10, b6l),
        (10, 10, b4l2),
    ];
    assert_eq!(termes.len(), 26);
    let mut k = [[0.0; 12]; 12];
    for (i, j, v) in termes {
        k[i][j] = v;
        k[j][i] = v;
    }
    k
}

fn produit(a: &M12, b: &M12) -> M12 {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..12).map(|p| a[i][p] * b[p][j]).sum::<f64>()))
}

fn transposee(a: &M12) -> M12 {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i]))
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_matrice_de_la_poutre_est_t_transpose_k_t_pour_tout_repere_de_section() {
    let mut h = Hasard(2909);
    for essai in 0..500 {
        let e = normer([h.pm(), h.pm(), h.pm()]);
        let (c, s) = (h.pm(), h.pm());
        let l = 0.1 + 3.0 * (h.pm() + 1.0);
        let (ea, ei, gj) = (h.raideur(3), h.raideur(3), h.raideur(3));
        let omega = [h.pm(), h.pm(), h.pm()];

        // Le repère de section est orthonormé, direct, et son premier axe est `e`.
        let repere = repere_de_section(e, c, s);
        for (i, ligne) in repere.iter().enumerate() {
            for (j, autre) in repere.iter().enumerate() {
                let attendu = if i == j { 1.0 } else { 0.0 };
                assert!((scalaire(*ligne, *autre) - attendu).abs() < 1e-14, "essai {essai} : repère {i} {j}");
            }
        }
        let mut t = [[0.0; 12]; 12];
        for bloc in 0..4 {
            for (i, ligne) in repere.iter().enumerate() {
                for (j, v) in ligne.iter().enumerate() {
                    t[3 * bloc + i][3 * bloc + j] = *v;
                }
            }
        }
        let cours = produit(&transposee(&t), &produit(&matrice_des_cours(l, ea, ei, gj), &t));
        let k = matrice_de_la_poutre(e, l, ea, ei, gj);

        // Chaque terme à `1e-14 ×` la plus grande valeur.
        let plus = plus_grand(&cours.concat());
        assert!(plus > 0.0, "essai {essai} : la matrice des cours n'est pas nulle");
        for (i, (ligne, attendue)) in k.iter().zip(&cours).enumerate() {
            for (j, (v, a)) in ligne.iter().zip(attendue).enumerate() {
                assert!((v - a).abs() <= 1e-14 * plus, "essai {essai} : K[{i}][{j}] = {v:e} et non {a:e}");
            }
        }
        // Exactement symétrique.
        for (i, ligne) in k.iter().enumerate() {
            for (j, v) in ligne.iter().enumerate() {
                assert_eq!(v.to_bits(), k[j][i].to_bits(), "essai {essai} : symétrie de K[{i}][{j}]");
            }
        }
        // Trois translations et une rotation d'ensemble (`θ = ω`, `u_b = ω × L e`) ne coûtent rien.
        let bras = vectoriel(omega, [l * e[0], l * e[1], l * e[2]]);
        let mut mouvements = [[0.0; 12]; 4];
        for axe in 0..3 {
            mouvements[axe][axe] = 1.0;
            mouvements[axe][6 + axe] = 1.0;
        }
        mouvements[3][3..6].copy_from_slice(&omega);
        mouvements[3][6..9].copy_from_slice(&bras);
        mouvements[3][9..12].copy_from_slice(&omega);
        for (quoi, mouvement) in mouvements.iter().enumerate() {
            for (i, ligne) in k.iter().enumerate() {
                let force: f64 = ligne.iter().zip(mouvement).map(|(p, q)| p * q).sum();
                assert!(
                    force.abs() < 1e-13 * plus * l.max(1.0),
                    "essai {essai} : mouvement {quoi}, force {force:e} sur le degré de liberté {i}"
                );
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_matrice_d_une_poutre_le_long_d_un_axe_est_celle_de_la_2d_au_bit_pres() {
    let plan_xy = [0, 1, 5, 6, 7, 11];
    let plan_xz = [0, 2, 4, 6, 8, 10];
    for (l, ea, ei, gj) in [(2.0, 5.0, 3.0, 2.0), (3.0, 1.7, 0.9, 1.3), (0.7, 22.9, 18.3 / 49.0, 0.287)] {
        let k = matrice_de_la_poutre([1.0, 0.0, 0.0], l, ea, ei, gj);
        let plane = poutres::matrice_locale(ea, ei, l);
        let mut attendue = [[0.0; 12]; 12];
        // Le plan `xy` : la matrice de la 2D, terme pour terme.
        for (i, &di) in plan_xy.iter().enumerate() {
            for (j, &dj) in plan_xy.iter().enumerate() {
                attendue[di][dj] = plane[i][j];
            }
        }
        // Le plan `xz` : la même, au signe près des couplages entre une translation et une rotation.
        for (i, &di) in plan_xz.iter().enumerate() {
            for (j, &dj) in plan_xz.iter().enumerate() {
                let signe = if (i % 3 == 2) != (j % 3 == 2) { -1.0 } else { 1.0 };
                attendue[di][dj] = signe * plane[i][j];
            }
        }
        // La torsion.
        attendue[3][3] = gj / l;
        attendue[9][9] = gj / l;
        attendue[3][9] = -(gj / l);
        attendue[9][3] = -(gj / l);
        assert!(attendue[3][3] > 0.0 && attendue[0][0] > 0.0 && attendue[1][1] > 0.0 && attendue[2][2] > 0.0);
        // Tout y est, **exact** : y compris le zéro entre la torsion et le reste, et entre les deux plans.
        for (i, (ligne, voulue)) in k.iter().zip(&attendue).enumerate() {
            for (j, (v, a)) in ligne.iter().zip(voulue).enumerate() {
                assert!(v == a, "(L, EA, EI, GJ) = ({l}, {ea}, {ei}, {gj}) : K[{i}][{j}] = {v:e} et non {a:e}");
            }
        }
        assert!(k[3][3] == gj / l && k[9][9] == gj / l && k[3][9] == -(gj / l));
    }
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_matrice_de_la_console_oblique_a_ses_valeurs_exactes() {
    let k = matrice_de_la_poutre(E_OBLIQUE, 7.0, EA, EI, GJ);
    let exacts = [
        (0, 0, 2600.0 / 16807.0),
        (0, 1, 1254.0 / 16807.0),
        (1, 2, 3762.0 / 16807.0),
        (0, 4, 108.0 / 343.0),
        (0, 5, -54.0 / 343.0),
        (1, 3, -108.0 / 343.0),
        (3, 3, 548.0 / 343.0),
        (3, 4, -60.0 / 343.0),
        (0, 6, -2600.0 / 16807.0),
        (3, 9, 262.0 / 343.0),
        (4, 9, -48.0 / 343.0),
        (4, 10, 222.0 / 343.0),
        (0, 10, 108.0 / 343.0),
        (6, 10, -108.0 / 343.0),
        (9, 11, -120.0 / 343.0),
    ];
    for (i, j, exact) in exacts {
        assert!((k[i][j] - exact).abs() <= 1e-14 * exact.abs(), "K[{i}][{j}] = {:e} et non {exact:e}", k[i][j]);
    }
    assert!((0..9).all(|i| k[i][i + 3] == 0.0), "K[i][i + 3] est nul");
    // Au bit : les quinze termes, dont cinq de la diagonale, par l'écriture du contrat.
    let ecrits = termes_ecrits_du_contrat(7.0, E_OBLIQUE, EA, EI, GJ);
    assert_eq!(ecrits.len(), 15, "les quinze termes du contrat");
    for (i, j, valeur) in ecrits {
        assert_eq!(k[i][j].to_bits(), valeur.to_bits(), "K[{i}][{j}] = {:e} et non {valeur:e}, au bit", k[i][j]);
    }
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn une_poutre_du_plan_xy_a_la_matrice_de_la_2d() {
    let mut h = Hasard(2910);
    let premieres = [(2.0, 0.0), (0.0, 3.0), (-1.5, 0.0), (0.0, -0.5)];
    let plan = [0, 1, 5, 6, 7, 11];
    let hors_du_plan = [2, 3, 4, 8, 9, 10];
    for essai in 0..300 {
        let (x, y) = premieres.get(essai).copied().unwrap_or_else(|| (3.0 * h.pm(), 3.0 * h.pm()));
        let (ea, ei, gj) = (h.raideur(3), h.raideur(3), h.raideur(3));
        let plane = poutres::matrice_de_raideur(
            &[Noeud { x: 0.0, y: 0.0 }, Noeud { x, y }],
            &[poutres::Poutre { a: 0, b: 1, ea, ei }],
        )
        .expect("la poutre du plan");
        let k = matrice_de_raideur(&[noeud(0.0, 0.0, 0.0), noeud(x, y, 0.0)], &[Poutre3d { a: 0, b: 1, ea, ei, gj }])
            .expect("la poutre en volume");
        assert_eq!((k.n(), k.termes()), (12, 144), "essai {essai}");
        let plus = plus_grand(&plane);
        assert!(plus > 0.0, "essai {essai} : la matrice de la 2D n'est pas nulle");
        for (i, &di) in plan.iter().enumerate() {
            for (j, &dj) in plan.iter().enumerate() {
                let (calcule, attendu) = (k.terme(di, dj), plane[6 * i + j]);
                if essai < 4 {
                    assert!(calcule == attendu, "essai {essai} : K[{di}][{dj}] = {calcule:e} et non {attendu:e}");
                } else {
                    assert!(
                        (calcule - attendu).abs() <= 2e-15 * plus,
                        "essai {essai} : K[{di}][{dj}] = {calcule:e} et non {attendu:e}"
                    );
                }
            }
        }
        for &i in &plan {
            for &j in &hors_du_plan {
                assert!(k.terme(i, j) == 0.0, "essai {essai} : K[{i}][{j}] = {:e} et non zéro", k.terme(i, j));
                assert!(k.terme(j, i) == 0.0, "essai {essai} : K[{j}][{i}] = {:e} et non zéro", k.terme(j, i));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Les consoles obliques
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_console_oblique_tiree_s_allonge_de_f_l_sur_ea() {
    let (noeuds, poutres, pied) = console_oblique();
    let s = resolu(&noeuds, &poutres, &pied, &[charge(1, 0, 2.0), charge(1, 1, 3.0), charge(1, 2, 6.0)]);
    let deplacements = deux([0.0; 6], [14.0 / 5.0, 21.0 / 5.0, 42.0 / 5.0, 0.0, 0.0, 0.0]);
    let reactions = deux([-2.0, -3.0, -6.0, 0.0, 0.0, 0.0], [0.0; 6]);
    let extremites = [-2.0, -3.0, -6.0, 0.0, 0.0, 0.0, 2.0, 3.0, 6.0, 0.0, 0.0, 0.0];
    let efforts = [AttenduPoutre { normal: 7.0, energie: 343.0 / 10.0, extremites: Some(extremites), ..NULLE }];
    verifie("console tirée", &s, &deplacements, &reactions, &efforts, 343.0 / 10.0);
    // L'allongement : `e·(u_b − u_a)`.
    let (u_a, u_b) = (
        [s.deplacements[0], s.deplacements[1], s.deplacements[2]],
        [s.deplacements[6], s.deplacements[7], s.deplacements[8]],
    );
    let allongement = scalaire(E_OBLIQUE, [u_b[0] - u_a[0], u_b[1] - u_a[1], u_b[2] - u_a[2]]);
    compare("allongement", &[allongement], &[49.0 / 5.0], 49.0 / 5.0);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_console_oblique_flechie_a_la_fleche_p_l3_sur_3_ei() {
    let (noeuds, poutres, pied) = console_oblique();
    // Une force de 7 selon `p = (3, −6, 2)/7`, perpendiculaire à `e` : `P L³/(3EI)` et `P L²/(2EI)`.
    let s = resolu(&noeuds, &poutres, &pied, &[charge(1, 0, 3.0), charge(1, 1, -6.0), charge(1, 2, 2.0)]);
    let deplacements = deux([0.0; 6], [343.0 / 3.0, -686.0 / 3.0, 686.0 / 9.0, 49.0, 49.0 / 3.0, -49.0 / 2.0]);
    let reactions = deux([-3.0, 6.0, -2.0, -42.0, -14.0, 21.0], [0.0; 6]);
    let efforts = [AttenduPoutre { flexion_a: [42.0, 14.0, -21.0], energie: 16807.0 / 18.0, ..NULLE }];
    verifie("console fléchie", &s, &deplacements, &reactions, &efforts, 16807.0 / 18.0);
    let p = [3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0];
    let q = vectoriel(E_OBLIQUE, p);
    let u_b = [s.deplacements[6], s.deplacements[7], s.deplacements[8]];
    let theta_b = [s.deplacements[9], s.deplacements[10], s.deplacements[11]];
    compare("flèche selon p", &[scalaire(u_b, p)], &[2401.0 / 9.0], 2401.0 / 9.0);
    compare("rotation selon q", &[scalaire(theta_b, q)], &[343.0 / 6.0], 343.0 / 6.0);
    // Le moment de flexion au pied est `49 q`.
    compare("moment au pied selon q", &[scalaire(s.efforts[0].flexion_a, q)], &[49.0], 49.0);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_console_oblique_tordue_tourne_de_t_l_sur_gj() {
    let (noeuds, poutres, pied) = console_oblique();
    let s = resolu(&noeuds, &poutres, &pied, &[charge(1, 3, 2.0), charge(1, 4, 3.0), charge(1, 5, 6.0)]);
    let deplacements = deux([0.0; 6], [0.0, 0.0, 0.0, 7.0, 21.0 / 2.0, 21.0]);
    let reactions = deux([0.0, 0.0, 0.0, -2.0, -3.0, -6.0], [0.0; 6]);
    let efforts = [AttenduPoutre { torsion: 7.0, energie: 343.0 / 4.0, ..NULLE }];
    verifie("console tordue", &s, &deplacements, &reactions, &efforts, 343.0 / 4.0);
    let theta_b = [s.deplacements[9], s.deplacements[10], s.deplacements[11]];
    compare("rotation selon e", &[scalaire(theta_b, E_OBLIQUE)], &[49.0 / 2.0], 49.0 / 2.0);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn un_moment_autour_de_p_flechit_la_console_oblique_selon_p_vectoriel_e() {
    let (noeuds, poutres, pied) = console_oblique();
    // Un moment de 7 autour de `p = (3, −6, 2)/7` : la pointe fléchit selon `q = e × p`, dans le sens `p × e`.
    let s = resolu(&noeuds, &poutres, &pied, &[charge(1, 3, 3.0), charge(1, 4, -6.0), charge(1, 5, 2.0)]);
    let deplacements = deux([0.0; 6], [-49.0, -49.0 / 3.0, 49.0 / 2.0, 7.0, -14.0, 14.0 / 3.0]);
    let reactions = deux([0.0, 0.0, 0.0, -3.0, 6.0, -2.0], [0.0; 6]);
    let efforts =
        [AttenduPoutre { flexion_a: [3.0, -6.0, 2.0], flexion_b: [3.0, -6.0, 2.0], energie: 343.0 / 6.0, ..NULLE }];
    verifie("moment autour de p", &s, &deplacements, &reactions, &efforts, 343.0 / 6.0);
    let p = [3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0];
    let q = vectoriel(E_OBLIQUE, p);
    let u_b = [s.deplacements[6], s.deplacements[7], s.deplacements[8]];
    let theta_b = [s.deplacements[9], s.deplacements[10], s.deplacements[11]];
    compare("rotation selon p", &[scalaire(theta_b, p)], &[49.0 / 3.0], 49.0 / 3.0);
    compare("flèche selon q", &[scalaire(u_b, q)], &[-343.0 / 6.0], 343.0 / 6.0);
}

// ---------------------------------------------------------------------------------------------------------------------
// La console en L, l'arbre, la console selon x
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_console_en_l_flechit_et_se_tord() {
    let noeuds = [noeud(0.0, 0.0, 0.0), noeud(4.0, 0.0, 0.0), noeud(4.0, 3.0, 0.0)];
    let s = resolu(&noeuds, &[poutre(0, 1), poutre(1, 2)], &encastre(0), &[charge(2, 2, -7.0)]);
    let coin = [0.0, 0.0, -448.0 / 9.0, -42.0, 56.0 / 3.0, 0.0];
    let bout = [0.0, 0.0, -1771.0 / 9.0, -105.0 / 2.0, 56.0 / 3.0, 0.0];
    let deplacements: Vec<f64> = [[0.0; 6], coin, bout].concat();
    let reactions: Vec<f64> = [[0.0, 0.0, 7.0, 21.0, -28.0, 0.0], [0.0; 6], [0.0; 6]].concat();
    let efforts = [
        AttenduPoutre { torsion: -21.0, flexion_a: [0.0, 28.0, 0.0], energie: 5537.0 / 9.0, ..NULLE },
        AttenduPoutre { flexion_a: [-21.0, 0.0, 0.0], energie: 147.0 / 2.0, ..NULLE },
    ];
    verifie("console en L", &s, &deplacements, &reactions, &efforts, 12397.0 / 18.0);
    // L'énergie est aussi `½ P w` au bout.
    compare("demi-travail de la charge", &[0.5 * -7.0 * s.deplacements[14]], &[12397.0 / 18.0], 12397.0 / 18.0);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn l_arbre_en_torsion_tourne_de_t_l_sur_gj_troncon_par_troncon() {
    let noeuds = [noeud(0.0, 0.0, 0.0), noeud(0.0, 0.0, 2.0), noeud(0.0, 0.0, 5.0)];
    let poutres = [Poutre3d { gj: 2.0, ..poutre(0, 1) }, Poutre3d { gj: 6.0, ..poutre(1, 2) }];
    let s = resolu(&noeuds, &poutres, &encastre(0), &[charge(2, 5, 6.0)]);
    let deplacements: Vec<f64> = [[0.0; 6], [0.0, 0.0, 0.0, 0.0, 0.0, 6.0], [0.0, 0.0, 0.0, 0.0, 0.0, 9.0]].concat();
    let reactions: Vec<f64> = [[0.0, 0.0, 0.0, 0.0, 0.0, -6.0], [0.0; 6], [0.0; 6]].concat();
    let efforts =
        [AttenduPoutre { torsion: 6.0, energie: 18.0, ..NULLE }, AttenduPoutre { torsion: 6.0, energie: 9.0, ..NULLE }];
    verifie("arbre en torsion", &s, &deplacements, &reactions, &efforts, 27.0);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn les_efforts_d_une_console_selon_x_ont_leur_signe() {
    let noeuds = [noeud(0.0, 0.0, 0.0), noeud(2.0, 0.0, 0.0)];
    // Pour chaque axe du bout, chargé de 7 : le déplacement du bout, les réactions (l'équilibre : force et moment
    // autour du pied), la poutre et l'énergie.
    let cas: [([f64; 6], [f64; 6], AttenduPoutre, f64); 6] = [
        (
            [14.0 / 5.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [-7.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            AttenduPoutre { normal: 7.0, ..NULLE },
            49.0 / 5.0,
        ),
        (
            [0.0, 56.0 / 9.0, 0.0, 0.0, 0.0, 14.0 / 3.0],
            [0.0, -7.0, 0.0, 0.0, 0.0, -14.0],
            AttenduPoutre { flexion_a: [0.0, 0.0, 14.0], ..NULLE },
            196.0 / 9.0,
        ),
        (
            [0.0, 0.0, 56.0 / 9.0, 0.0, -14.0 / 3.0, 0.0],
            [0.0, 0.0, -7.0, 0.0, 14.0, 0.0],
            AttenduPoutre { flexion_a: [0.0, -14.0, 0.0], ..NULLE },
            196.0 / 9.0,
        ),
        (
            [0.0, 0.0, 0.0, 7.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, -7.0, 0.0, 0.0],
            AttenduPoutre { torsion: 7.0, ..NULLE },
            49.0 / 2.0,
        ),
        (
            [0.0, 0.0, -14.0 / 3.0, 0.0, 14.0 / 3.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, -7.0, 0.0],
            AttenduPoutre { flexion_a: [0.0, 7.0, 0.0], flexion_b: [0.0, 7.0, 0.0], ..NULLE },
            49.0 / 3.0,
        ),
        (
            [0.0, 14.0 / 3.0, 0.0, 0.0, 0.0, 14.0 / 3.0],
            [0.0, 0.0, 0.0, 0.0, 0.0, -7.0],
            AttenduPoutre { flexion_a: [0.0, 0.0, 7.0], flexion_b: [0.0, 0.0, 7.0], ..NULLE },
            49.0 / 3.0,
        ),
    ];
    for (axe, (bout, reaction, attendue, energie)) in cas.into_iter().enumerate() {
        let s = resolu(&noeuds, &[poutre(0, 1)], &encastre(0), &[charge(1, axe, 7.0)]);
        let attendue = AttenduPoutre { energie, ..attendue };
        verifie(
            &format!("console selon x, axe {axe}"),
            &s,
            &deux([0.0; 6], bout),
            &deux(reaction, [0.0; 6]),
            &[attendue],
            energie,
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Le réseau cubique
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn le_reseau_cubique_a_le_module_ea_sur_l_carre() {
    let epsilon = 1e-3;
    // L'étoile : un nœud libre en 0, six voisins à ±2 sur chaque axe, déplacés de `(ε x, 0, 0)`, rotations nulles.
    let voisins =
        [[2.0, 0.0, 0.0], [-2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, -2.0, 0.0], [0.0, 0.0, 2.0], [0.0, 0.0, -2.0]];
    let mut noeuds = vec![noeud(0.0, 0.0, 0.0)];
    noeuds.extend(voisins.iter().map(|v| noeud(v[0], v[1], v[2])));
    let mut appuis = Vec::new();
    for (i, v) in voisins.iter().enumerate() {
        for axe in 0..6 {
            appuis.push(Appui { noeud: 1 + i, axe, valeur: if axe == 0 { epsilon * v[0] } else { 0.0 } });
        }
    }
    for (ei, gj) in [(3.0, 2.0), (1e-6, 1e-6), (1e6, 1e6)] {
        let poutres: Vec<Poutre3d> = (1..=6).map(|i| Poutre3d { a: 0, b: i, ea: EA, ei, gj }).collect();
        let s = resolu(&noeuds, &poutres, &appuis, &[]);
        let quoi = format!("(EI, GJ) = ({ei}, {gj})");
        // `E* = énergie / 2 / (½ ε²) / 8 = EA/l² = 5/4`, et l'énergie `2 × EA ε² l/2 = 1/100000`.
        let module = s.energie / 2.0 / (0.5 * epsilon * epsilon) / 8.0;
        compare(&format!("{quoi} : module"), &[module], &[5.0 / 4.0], 5.0 / 4.0);
        compare(&format!("{quoi} : énergie"), &[s.energie], &[1.0 / 100000.0], 1.0 / 100000.0);
        // Le centre ne bouge pas.
        assert_eq!(s.deplacements.len(), 42, "{quoi} : sept nœuds de six degrés de liberté");
        for (i, d) in s.deplacements[..6].iter().enumerate() {
            assert!(d.abs() < 1e-15, "{quoi} : le centre bouge, degré de liberté {i} : {d:e}");
        }
        // Les efforts normaux : `EA ε` vers `+x` et vers `−x`, rien vers `+y`.
        let normaux = [s.efforts[0].normal, s.efforts[1].normal, s.efforts[2].normal];
        compare(&format!("{quoi} : efforts normaux"), &normaux, &[EA * epsilon, EA * epsilon, 0.0], EA * epsilon);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Les portiques de l'étape 14, tournés dans l'espace
// ---------------------------------------------------------------------------------------------------------------------

/// La rotation du plan `xy` dans l'espace, `R = [[2, −1, 2], [2, 2, −1], [−1, 2, 2]]/3` (sa colonne `k` est l'image
/// de l'axe `k`) : `R v`.
const R: [[f64; 3]; 3] = [[2.0, -1.0, 2.0], [2.0, 2.0, -1.0], [-1.0, 2.0, 2.0]];

fn tourne(v: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (R[i][0] * v[0] + R[i][1] * v[1] + R[i][2] * v[2]) / 3.0)
}

/// `Rᵀ v` : la lecture dans le repère du plan.
fn lit(v: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (R[0][i] * v[0] + R[1][i] * v[1] + R[2][i] * v[2]) / 3.0)
}

/// Un cas plan de l'étape 14 tourné par `R` et résolu en volume : les nœuds `R (x, y, 0)`, les nœuds d'appui
/// encastrés (les six degrés de liberté), une charge d'axe 0 ou 1 devenue une force selon `R x` ou `R y`, une charge
/// d'axe 2 un moment selon `R z`, tous les autres degrés de liberté libres. Rend la solution et les déplacements de
/// chaque nœud lus par `Rᵀ`, dans l'ordre `[u, v, w, θx, θy, θz]` du plan.
fn tourne_et_resolu(cas: &CasPlan) -> (SolutionPoutres3d, Vec<f64>) {
    let (points, segments, (ea, ei), appuis, charges) = cas;
    let noeuds: Vec<Noeud3d> = points
        .iter()
        .map(|&(x, y)| {
            let p = tourne([x, y, 0.0]);
            noeud(p[0], p[1], p[2])
        })
        .collect();
    let poutres: Vec<Poutre3d> = segments.iter().map(|&(a, b)| Poutre3d { a, b, ea: *ea, ei: *ei, gj: GJ }).collect();
    let mut pieds: Vec<usize> = Vec::new();
    for &(n, _) in appuis {
        if !pieds.contains(&n) {
            pieds.push(n);
        }
    }
    let tenus: Vec<Appui> = pieds.iter().flat_map(|&n| encastre(n)).collect();
    let mut en_volume = Vec::new();
    for &(n, axe, valeur) in charges {
        let direction = tourne([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]][axe]);
        for (k, d) in direction.iter().enumerate() {
            en_volume.push(charge(n, if axe == 2 { 3 + k } else { k }, valeur * d));
        }
    }
    let s = resolu(&noeuds, &poutres, &tenus, &en_volume);
    let lus: Vec<f64> = s
        .deplacements
        .chunks(6)
        .flat_map(|d| {
            let (u, theta) = (lit([d[0], d[1], d[2]]), lit([d[3], d[4], d[5]]));
            u.into_iter().chain(theta)
        })
        .collect();
    (s, lus)
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn les_portiques_de_l_etape_14_tournes_dans_l_espace_gardent_leurs_nombres() {
    let cas = cas_plans();
    let zero = [0.0; 6];
    // La console (`L = 2`, 7 selon `y`).
    let (s, lus) = tourne_et_resolu(&cas[0]);
    let attendus: Vec<f64> = [zero, [0.0, 56.0 / 9.0, 0.0, 0.0, 0.0, 14.0 / 3.0]].concat();
    compare("console tournée", &lus, &attendus, plus_grand(&attendus));
    compare("console tournée : énergie", &[s.energie], &[196.0 / 9.0], 196.0 / 9.0);
    let torsions: Vec<f64> = s.efforts.iter().map(|e| e.torsion).collect();
    compare("console tournée : torsion", &torsions, &[0.0], plus_grand(&attendus));

    // Le portique en L : `(0, 0)`, `(0, 3)`, `(4, 3)`, `−7` selon `y` au bout.
    let (s, lus) = tourne_et_resolu(&cas[7]);
    let coin = [42.0, -21.0 / 5.0, 0.0, 0.0, 0.0, -28.0];
    let bout = [42.0, -7469.0 / 45.0, 0.0, 0.0, 0.0, -140.0 / 3.0];
    let attendus: Vec<f64> = [zero, coin, bout].concat();
    compare("portique en L tourné", &lus, &attendus, plus_grand(&attendus));
    compare("portique en L tourné : énergie", &[s.energie], &[52283.0 / 90.0], 52283.0 / 90.0);
    let torsions: Vec<f64> = s.efforts.iter().map(|e| e.torsion).collect();
    compare("portique en L tourné : torsion", &torsions, &[0.0, 0.0], plus_grand(&attendus));

    // Le portique : `(0, 0)`, `(0, 3)`, `(4, 3)`, `(4, 0)`, pieds encastrés, 7 selon `x` au nœud 1.
    let (s, lus) = tourne_et_resolu(&cas[8]);
    let noeud_1 = [298137.0 / 50635.0, 567.0 / 494.0, 0.0, 0.0, 0.0, -371427.0 / 202540.0];
    let noeud_2 = [184023.0 / 50635.0, -567.0 / 494.0, 0.0, 0.0, 0.0, -205443.0 / 202540.0];
    let attendus: Vec<f64> = [zero, noeud_1, noeud_2, zero].concat();
    compare("portique tourné", &lus, &attendus, plus_grand(&attendus));
    compare("portique tourné : énergie", &[s.energie], &[2086959.0 / 101270.0], 2086959.0 / 101270.0);
    let normaux: Vec<f64> = s.efforts.iter().map(|e| e.normal).collect();
    compare(
        "portique tourné : efforts normaux",
        &normaux,
        &[945.0 / 494.0, -231.0 / 82.0, -945.0 / 494.0],
        plus_grand(&attendus),
    );
    let torsions: Vec<f64> = s.efforts.iter().map(|e| e.torsion).collect();
    compare("portique tourné : torsion", &torsions, &[0.0, 0.0, 0.0], plus_grand(&attendus));
}
