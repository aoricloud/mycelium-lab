//! Les données tirées des tests de l'étape 29, communes aux trois fichiers (`etape_29_creux`, `etape_29_cas`,
//! `etape_29_reseaux`) : les matrices et les réseaux au hasard, le petit système, les cas plans, la grille cubique et
//! les quinze termes du contrat. Recopiées à la lettre des modèles du juge : les nombres mesurés par le juge en
//! dépendent, et un autre tirage serait un autre test.
//!
//! Chaque fichier de tests l'inclut par `#[path = "etape_29/donnees.rs"] mod donnees;` et déclare déjà
//! `#[path = "etape_13/outils.rs"] mod outils;`.

#![allow(dead_code)]

use std::collections::BTreeSet;

use crate::outils::Hasard;
use mycelium_lab::creux::MatriceCreuse;
use mycelium_lab::poutres3d::{Noeud3d, Poutre3d};
use mycelium_lab::raideur::{Appui, Charge};

// ---------------------------------------------------------------------------------------------------------------------
// De `etape_29_creux.rs`
// ---------------------------------------------------------------------------------------------------------------------

/// Une matrice symétrique définie positive au hasard (celle de l'étape 13) : la somme de `rang` matrices `g gᵀ`, plus
/// `plus` fois l'identité.
pub fn matrice(h: &mut Hasard, n: usize, rang: usize, plus: f64) -> Vec<f64> {
    let mut a = vec![0.0; n * n];
    for _ in 0..rang {
        let g: Vec<f64> = (0..n).map(|_| h.pm()).collect();
        for i in 0..n {
            for j in 0..n {
                a[i * n + j] += g[i] * g[j];
            }
        }
    }
    for i in 0..n {
        a[i * n + i] += plus;
    }
    a
}

/// Une matrice creuse symétrique à diagonale dominante au hasard, en triplets : la diagonale vaut `2n` plus un nombre
/// de `[-1, 1)`, et chaque terme sous la diagonale existe une fois sur `part` (lui et son symétrique).
pub fn creuse(h: &mut Hasard, n: usize, part: usize) -> Vec<(usize, usize, f64)> {
    let mut termes = Vec::new();
    for i in 0..n {
        termes.push((i, i, 2.0 * n as f64 + h.pm()));
        for j in 0..i {
            if h.jusqu_a(part) == 0 {
                let v = h.pm();
                termes.push((i, j, v));
                termes.push((j, i, v));
            }
        }
    }
    termes
}

/// Des degrés de liberté imposés au hasard, sans répétition, avec des valeurs au hasard.
pub fn imposes_au_hasard(h: &mut Hasard, n: usize, nombre: usize) -> Vec<(usize, f64)> {
    let mut imposes: Vec<(usize, f64)> = Vec::new();
    for _ in 0..nombre {
        let ddl = h.jusqu_a(n);
        if !imposes.iter().any(|&(d, _)| d == ddl) {
            imposes.push((ddl, h.pm()));
        }
    }
    imposes
}

/// Des nœuds au hasard : les inconnues groupées par un à trois, les groupes numérotés dans un ordre mélangé.
pub fn noeuds_au_hasard(h: &mut Hasard, n: usize) -> Vec<usize> {
    let taille = 1 + h.jusqu_a(3);
    let mut numeros: Vec<usize> = (0..n.div_ceil(taille)).collect();
    for i in (1..numeros.len()).rev() {
        numeros.swap(i, h.jusqu_a(i + 1));
    }
    (0..n).map(|i| numeros[i / taille]).collect()
}

/// L'ordre de degré minimal **par sa définition**, sur le graphe d'élimination tenu en clair : les nœuds qui ont une
/// inconnue libre ; deux nœuds sont voisins si un terme rangé joint une inconnue libre de l'un à une inconnue libre de
/// l'autre ; on retire le nœud qui a le moins de voisins (le plus petit numéro à égalité), ses voisins deviennent
/// voisins deux à deux, et on recommence. Les inconnues libres d'un nœud sortent ensemble, numéros croissants.
pub fn ordre_de_reference(k: &MatriceCreuse, noeud_de: &[usize], est_libre: &[bool]) -> Vec<usize> {
    let n = k.n();
    let mut voisins: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut present = vec![false; n];
    for i in (0..n).filter(|&i| est_libre[i]) {
        present[noeud_de[i]] = true;
        for &j in k.ligne(i).0 {
            if est_libre[j] && noeud_de[j] != noeud_de[i] {
                voisins[noeud_de[i]].insert(noeud_de[j]);
                voisins[noeud_de[j]].insert(noeud_de[i]);
            }
        }
    }
    let mut ordre = Vec::new();
    while let Some(p) = (0..n).filter(|&v| present[v]).min_by_key(|&v| (voisins[v].len(), v)) {
        present[p] = false;
        ordre.extend((0..n).filter(|&i| est_libre[i] && noeud_de[i] == p));
        let autour: Vec<usize> = voisins[p].iter().copied().collect();
        for &u in &autour {
            voisins[u].remove(&p);
            for &v in &autour {
                if u != v {
                    voisins[u].insert(v);
                }
            }
        }
        voisins[p].clear();
    }
    ordre
}

/// Dix inconnues, cinq nœuds de deux inconnues numérotés `[4, 4, 1, 1, 3, 3, 0, 0, 2, 2]`, deux inconnues imposées.
/// Les bits attendus ont été calculés à part du dépôt (`bits_creux.py` du juge : le degré minimal par sa définition,
/// puis le Cholesky plein de `systeme.rs` réécrit en Python, en double précision IEEE 754).
pub fn petit_systeme() -> (MatriceCreuse, Vec<f64>, Vec<(usize, f64)>) {
    let diagonales: [[[f64; 2]; 2]; 5] = [
        [[4.1, 0.6], [0.6, 3.7]],
        [[5.3, -0.4], [-0.4, 4.9]],
        [[3.9, 0.2], [0.2, 4.4]],
        [[6.1, -0.9], [-0.9, 5.2]],
        [[4.7, 0.3], [0.3, 3.3]],
    ];
    let couplages: [(usize, usize, [[f64; 2]; 2]); 6] = [
        (0, 1, [[0.3, -0.7], [0.1, 0.25]]),
        (1, 2, [[-0.45, 0.15], [0.35, 0.05]]),
        (2, 3, [[0.55, 0.65], [-0.15, 0.4]]),
        (3, 4, [[-0.2, 0.75], [0.85, -0.6]]),
        (0, 4, [[0.95, -0.05], [0.7, 0.45]]),
        (0, 2, [[-0.35, 0.8], [0.5, -0.1]]),
    ];
    let mut termes = Vec::new();
    for (b, bloc) in diagonales.iter().enumerate() {
        for (i, ligne) in bloc.iter().enumerate() {
            for (j, &v) in ligne.iter().enumerate() {
                termes.push((2 * b + i, 2 * b + j, v));
            }
        }
    }
    for (bi, bj, bloc) in couplages {
        for (i, ligne) in bloc.iter().enumerate() {
            for (j, &v) in ligne.iter().enumerate() {
                termes.push((2 * bi + i, 2 * bj + j, v));
                termes.push((2 * bj + j, 2 * bi + i, v));
            }
        }
    }
    let k = MatriceCreuse::depuis_termes(10, &termes).avec_noeuds(vec![4, 4, 1, 1, 3, 3, 0, 0, 2, 2]);
    let f = vec![1.0, -2.0, 0.5, 3.0, -1.5, 0.75, 2.5, -0.25, 1.25, -3.0];
    (k, f, vec![(5, 0.25), (0, -0.5)])
}

// ---------------------------------------------------------------------------------------------------------------------
// De `etape_29_reseaux.rs`
// ---------------------------------------------------------------------------------------------------------------------

/// Un réseau de poutres en volume au hasard : une grille de `a × b × c` nœuds déplacés d'au plus 0,15, des poutres
/// selon les trois axes et une diagonale par case du plan `xy` ; `EA`, `EI` et `GJ` de 1 à 2 fois `10^k`, `k` de 0 à
/// `decades`. Encastré au nœud 0, il est valide.
pub fn reseau3d(h: &mut Hasard, decades: usize) -> (Vec<Noeud3d>, Vec<Poutre3d>) {
    let (a, b, c) = (2 + h.jusqu_a(3), 2 + h.jusqu_a(2), 1 + h.jusqu_a(3));
    let indice = |i: usize, j: usize, l: usize| (l * b + j) * a + i;
    let (mut noeuds, mut poutres) = (Vec::new(), Vec::new());
    for l in 0..c {
        for j in 0..b {
            for i in 0..a {
                let (x, y, z) = (i as f64 + 0.15 * h.pm(), j as f64 + 0.15 * h.pm(), l as f64 + 0.15 * h.pm());
                noeuds.push(Noeud3d { x, y, z });
                let n = indice(i, j, l);
                let mut voisins = Vec::new();
                if i + 1 < a {
                    voisins.push(indice(i + 1, j, l));
                }
                if j + 1 < b {
                    voisins.push(indice(i, j + 1, l));
                }
                if l + 1 < c {
                    voisins.push(indice(i, j, l + 1));
                }
                if i + 1 < a && j + 1 < b {
                    voisins.push(indice(i + 1, j + 1, l));
                }
                for m in voisins {
                    poutres.push(Poutre3d {
                        a: n,
                        b: m,
                        ea: h.raideur(decades),
                        ei: h.raideur(decades),
                        gj: h.raideur(decades),
                    });
                }
            }
        }
    }
    (noeuds, poutres)
}

pub fn charges_au_hasard(h: &mut Hasard, n: usize) -> Vec<Charge> {
    (0..1 + h.jusqu_a(4)).map(|_| Charge { noeud: h.jusqu_a(n), axe: h.jusqu_a(6), valeur: h.pm() }).collect()
}

/// Les cas plans de l'étape 14 : (points, poutres, (EA, EI), appuis (nœud, axe 0 à 2), charges (nœud, axe, valeur)).
pub type CasPlan = (Vec<(f64, f64)>, Vec<(usize, usize)>, (f64, f64), Vec<(usize, usize)>, Vec<(usize, usize, f64)>);

pub fn cas_plans() -> Vec<CasPlan> {
    let encastre = vec![(0, 0), (0, 1), (0, 2)];
    let deux_bouts = vec![(0, 0), (0, 1), (0, 2), (2, 0), (2, 1), (2, 2)];
    let poutre = vec![(0.0, 0.0), (2.0, 0.0), (4.0, 0.0)];
    vec![
        (vec![(0.0, 0.0), (2.0, 0.0)], vec![(0, 1)], (5.0, 3.0), encastre.clone(), vec![(1, 1, 7.0)]),
        (vec![(0.0, 0.0), (2.0, 0.0)], vec![(0, 1)], (5.0, 3.0), encastre.clone(), vec![(1, 0, 7.0), (1, 2, 7.0)]),
        (vec![(0.0, 0.0), (0.0, 2.0)], vec![(0, 1)], (5.0, 3.0), encastre.clone(), vec![(1, 0, -7.0)]),
        (poutre.clone(), vec![(0, 1), (1, 2)], (5.0, 3.0), vec![(0, 0), (0, 1), (2, 1)], vec![(1, 1, -7.0)]),
        (poutre, vec![(0, 1), (1, 2)], (5.0, 3.0), deux_bouts.clone(), vec![(1, 1, -7.0)]),
        (vec![(0.0, 0.0), (1.0, 0.0), (4.0, 0.0)], vec![(0, 1), (1, 2)], (5.0, 3.0), deux_bouts, vec![(1, 1, -7.0)]),
        (vec![(0.0, 0.0), (3.0, 0.0)], vec![(0, 1)], (1.0, 1.0), vec![(0, 0), (0, 1), (1, 1)], vec![(1, 2, 2.0)]),
        (vec![(0.0, 0.0), (0.0, 3.0), (4.0, 3.0)], vec![(0, 1), (1, 2)], (5.0, 3.0), encastre, vec![(2, 1, -7.0)]),
        (
            vec![(0.0, 0.0), (0.0, 3.0), (4.0, 3.0), (4.0, 0.0)],
            vec![(0, 1), (1, 2), (2, 3)],
            (5.0, 3.0),
            vec![(0, 0), (0, 1), (0, 2), (3, 0), (3, 1), (3, 2)],
            vec![(1, 0, 7.0)],
        ),
        (
            vec![(-3.0, 0.0), (3.0, 0.0), (0.0, 4.0)],
            vec![(0, 2), (1, 2)],
            (1.0, 1.0),
            vec![(0, 0), (0, 1), (1, 0), (1, 1)],
            vec![(2, 1, -1.0)],
        ),
    ]
}

/// Une grille cubique de `k³` nœuds de côté 1 (le nœud `(m k + j) k + i` en `(i, j, m)`, ses poutres vers `+x`, `+y`,
/// `+z` dans cet ordre), aux raideurs d'une hyphe ; tenue en `z = 0` (six degrés de liberté à zéro) et poussée de −1
/// selon `z` en `z = k − 1` (les cinq autres à zéro).
pub fn grille_cubique(k: usize) -> (Vec<Noeud3d>, Vec<Poutre3d>, Vec<Appui>) {
    let indice = |i: usize, j: usize, m: usize| (m * k + j) * k + i;
    let (mut noeuds, mut poutres, mut appuis) = (Vec::new(), Vec::new(), Vec::new());
    for m in 0..k {
        for j in 0..k {
            for i in 0..k {
                noeuds.push(Noeud3d { x: i as f64, y: j as f64, z: m as f64 });
                let n = indice(i, j, m);
                for (di, dj, dm) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                    if i + di < k && j + dj < k && m + dm < k {
                        poutres.push(Poutre3d {
                            a: n,
                            b: indice(i + di, j + dj, m + dm),
                            ea: 22.9,
                            ei: 18.3 / 49.0,
                            gj: 18.3 / 49.0 / 1.3,
                        });
                    }
                }
                if m == 0 || m == k - 1 {
                    for axe in 0..6 {
                        let valeur = if m == k - 1 && axe == 2 { -1.0 } else { 0.0 };
                        appuis.push(Appui { noeud: n, axe, valeur });
                    }
                }
            }
        }
    }
    (noeuds, poutres, appuis)
}

// ---------------------------------------------------------------------------------------------------------------------
// De `etape_29_cas.rs`
// ---------------------------------------------------------------------------------------------------------------------

/// Les quinze termes que `la_matrice_de_la_console_oblique_a_ses_valeurs_exactes` recalcule « au bit » par l'écriture
/// du contrat : `(i, j, valeur)`, la valeur calculée par la même expression que dans le modèle du juge, dans le même
/// ordre. Un coefficient fois un terme de E plus un coefficient fois un terme de P (P = 1 − e e sur la diagonale,
/// −(e e) ailleurs), ou un coefficient fois un terme de S. Le test l'appelle avec `l = 7`, `e = (2, 3, 6)/7`,
/// `EA = 5`, `EI = 3`, `GJ = 2`.
pub fn termes_ecrits_du_contrat(l: f64, e: [f64; 3], ea: f64, ei: f64, gj: f64) -> Vec<(usize, usize, f64)> {
    let (a, b, t) = (ea / l, ei / (l * l * l), gj / l);
    let (b12, b6l, b4l2, b2l2) = (12.0 * b, 6.0 * b * l, 4.0 * b * l * l, 2.0 * b * l * l);
    vec![
        (0, 0, a * (e[0] * e[0]) + b12 * (1.0 - e[0] * e[0])),
        (1, 1, a * (e[1] * e[1]) + b12 * (1.0 - e[1] * e[1])),
        (2, 2, a * (e[2] * e[2]) + b12 * (1.0 - e[2] * e[2])),
        (4, 4, t * (e[1] * e[1]) + b4l2 * (1.0 - e[1] * e[1])),
        (5, 5, t * (e[2] * e[2]) + b4l2 * (1.0 - e[2] * e[2])),
        (0, 1, a * (e[0] * e[1]) + b12 * -(e[0] * e[1])),
        (1, 2, a * (e[1] * e[2]) + b12 * -(e[1] * e[2])),
        (3, 3, t * (e[0] * e[0]) + b4l2 * (1.0 - e[0] * e[0])),
        (3, 4, t * (e[0] * e[1]) + b4l2 * -(e[0] * e[1])),
        (3, 9, -(t * (e[0] * e[0])) + b2l2 * (1.0 - e[0] * e[0])),
        (4, 9, -(t * (e[1] * e[0])) + b2l2 * -(e[1] * e[0])),
        (0, 6, -(a * (e[0] * e[0]) + b12 * (1.0 - e[0] * e[0]))),
        (0, 4, -(b6l * -e[2])),
        (0, 5, -(b6l * e[1])),
        (6, 10, b6l * -e[2]),
    ]
}
