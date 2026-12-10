//! Les cas d'école des poutres en volume (étape 29, M4) : pour chacun, la valeur calculée par `poutres3d`, la valeur
//! exacte et le statut de sa source.
//!
//! `cargo run --release --example cas_poutres3d` écrit le tableau ; il ne lit aucun argument et n'écrit aucun fichier.
//! `tests/etape_29_exemple.rs` inclut ce fichier comme un module (`#[path]`) et appelle [`cas`]. Les valeurs exactes
//! sont écrites à la main, en fractions ; elles ont été recalculées en fractions exactes à part du dépôt, par un
//! solveur écrit autrement (la matrice locale des cours, `Tᵀ k T` avec un repère de section rationnel, une élimination
//! de Gauss exacte), qui retrouve aussi chaque forme fermée. Les statuts sont ceux de `cas_barres`. Partout `EA = 5`,
//! `EI = 3`, `GJ = 2`, sauf mention. Parmi les fonctions de `f64`, seulement `+ - * /`, `abs`, `max` et `sqrt`.

#[path = "cas_barres.rs"]
pub mod barres;

use barres::{Cas, DERIVE, LU, tableau};
use mycelium_lab::poutres3d::{Noeud3d, Poutre3d, SolutionPoutres3d, resoudre};
use mycelium_lab::raideur::{Appui, Charge};

/// Les raideurs de la plupart des cas : `(EA, EI, GJ)`.
pub const RAIDEURS: (f64, f64, f64) = (5.0, 3.0, 2.0);

/// Résout un réseau donné par ses points, ses poutres `(a, b, (EA, EI, GJ))`, ses appuis `(nœud, axe, valeur)` et ses
/// charges `(nœud, axe, valeur)` ; les axes 3 à 5 sont les rotations (ou des moments).
pub fn reseau(
    points: &[[f64; 3]],
    poutres: &[(usize, usize, (f64, f64, f64))],
    appuis: &[(usize, usize, f64)],
    charges: &[(usize, usize, f64)],
) -> SolutionPoutres3d {
    let noeuds: Vec<Noeud3d> = points.iter().map(|&[x, y, z]| Noeud3d { x, y, z }).collect();
    let poutres: Vec<Poutre3d> = poutres.iter().map(|&(a, b, (ea, ei, gj))| Poutre3d { a, b, ea, ei, gj }).collect();
    let appuis: Vec<Appui> = appuis.iter().map(|&(noeud, axe, valeur)| Appui { noeud, axe, valeur }).collect();
    let charges: Vec<Charge> = charges.iter().map(|&(noeud, axe, valeur)| Charge { noeud, axe, valeur }).collect();
    resoudre(&noeuds, &poutres, &appuis, &charges).expect("un cas d'école se résout")
}

/// Les six degrés de liberté du nœud `noeud` tenus à zéro.
pub fn encastre(noeud: usize) -> Vec<(usize, usize, f64)> {
    (0..6).map(|axe| (noeud, axe, 0.0)).collect()
}

/// Le produit scalaire de deux vecteurs de trois nombres.
pub fn scalaire(a: &[f64], b: &[f64]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Une charge `valeur · v` au nœud `noeud`, en force (`base` = 0) ou en moment (`base` = 3).
fn charge_selon(noeud: usize, base: usize, v: [f64; 3], valeur: f64) -> Vec<(usize, usize, f64)> {
    (0..3).map(|i| (noeud, base + i, valeur * v[i])).collect()
}

/// La rotation exacte `R = [[2, −1, 2], [2, 2, −1], [−1, 2, 2]] / 3` (déterminant 1).
pub const R: [[f64; 3]; 3] = [[2.0, -1.0, 2.0], [2.0, 2.0, -1.0], [-1.0, 2.0, 2.0]];

/// `R v` (avec `R` divisé par 3).
pub fn tourner(v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| (R[i][0] * v[0] + R[i][1] * v[1] + R[i][2] * v[2]) / 3.0)
}

/// `Rᵀ v` : le vecteur dans le repère du plan tourné.
pub fn detourner(v: &[f64]) -> [f64; 3] {
    [0, 1, 2].map(|i| (R[0][i] * v[0] + R[1][i] * v[1] + R[2][i] * v[2]) / 3.0)
}

/// Un portique plan de l'étape 14 (points du plan, poutres, nœuds encastrés, charges `(nœud, axe 0 à 2, valeur)` du
/// plan), tourné dans l'espace par `R`, tous les degrés de liberté libres hors des encastrements. Rend, pour chaque
/// nœud, `(u, v, θ)` lus dans le repère du plan tourné, et l'énergie.
pub fn portique_tourne(
    points: &[(f64, f64)],
    poutres: &[(usize, usize)],
    encastres: &[usize],
    charges: &[(usize, usize, f64)],
) -> (Vec<[f64; 3]>, f64, SolutionPoutres3d) {
    let points: Vec<[f64; 3]> = points.iter().map(|&(x, y)| tourner([x, y, 0.0])).collect();
    let poutres: Vec<(usize, usize, (f64, f64, f64))> = poutres.iter().map(|&(a, b)| (a, b, RAIDEURS)).collect();
    let appuis: Vec<(usize, usize, f64)> = encastres.iter().flat_map(|&noeud| encastre(noeud)).collect();
    let mut charges3d = Vec::new();
    for &(noeud, axe, valeur) in charges {
        let (base, v) = match axe {
            0 => (0, [1.0, 0.0, 0.0]),
            1 => (0, [0.0, 1.0, 0.0]),
            _ => (3, [0.0, 0.0, 1.0]),
        };
        charges3d.extend(charge_selon(noeud, base, tourner(v), valeur));
    }
    let s = reseau(&points, &poutres, &appuis, &charges3d);
    let locaux = (0..points.len())
        .map(|i| {
            let (t, r) =
                (detourner(&s.deplacements[6 * i..6 * i + 3]), detourner(&s.deplacements[6 * i + 3..6 * i + 6]));
            [t[0], t[1], r[2]]
        })
        .collect();
    (locaux, s.energie, s)
}

/// L'énergie de l'étoile d'un nœud du réseau cubique de côté `l` : le nœud au centre, libre, ses six voisins déplacés
/// de `(ε x, 0, 0)` sans tourner.
pub fn etoile_cubique(l: f64, epsilon: f64, (ea, ei, gj): (f64, f64, f64)) -> f64 {
    let mut points = vec![[0.0; 3]];
    let (mut poutres, mut appuis) = (Vec::new(), Vec::new());
    for (i, v) in [[l, 0.0, 0.0], [-l, 0.0, 0.0], [0.0, l, 0.0], [0.0, -l, 0.0], [0.0, 0.0, l], [0.0, 0.0, -l]]
        .into_iter()
        .enumerate()
    {
        points.push(v);
        poutres.push((0, i + 1, (ea, ei, gj)));
        appuis.extend((0..6).map(|axe| (i + 1, axe, if axe == 0 { epsilon * v[0] } else { 0.0 })));
    }
    reseau(&points, &poutres, &appuis, &[]).energie
}

/// Tous les cas, dans l'ordre du tableau.
pub fn cas() -> Vec<Cas> {
    let mut cas = Vec::new();
    let mut ajoute = |nom, calcule, exact, statut| cas.push(Cas { nom, calcule, exact, statut });
    let (ea, ei, gj) = RAIDEURS;

    // La console oblique : nœud 0 encastré, nœud 1 en (2, 3, 6), L = 7 ; e = (2, 3, 6)/7, p = (3, −6, 2)/7,
    // q = e × p = (6, 2, −3)/7 ; une charge 7 au bout, chacune seule.
    let console = [[0.0; 3], [2.0, 3.0, 6.0]];
    let poutre = [(0, 1, RAIDEURS)];
    let (e, p, q) =
        ([2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0], [3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0], [6.0 / 7.0, 2.0 / 7.0, -3.0 / 7.0]);
    let l = 7.0;
    let s = reseau(&console, &poutre, &encastre(0), &charge_selon(1, 0, e, 7.0));
    ajoute("console oblique tirée : allongement F L/EA", scalaire(&e, &s.deplacements[6..9]), 7.0 * l / ea, LU);
    ajoute("console oblique tirée : déplacement x", s.deplacements[6], 14.0 / 5.0, DERIVE);
    ajoute("console oblique tirée : déplacement y", s.deplacements[7], 21.0 / 5.0, DERIVE);
    ajoute("console oblique tirée : déplacement z", s.deplacements[8], 42.0 / 5.0, DERIVE);
    ajoute("console oblique tirée : effort normal", s.efforts[0].normal, 7.0, LU);
    ajoute("console oblique tirée : réaction z", s.reactions[2], -6.0, DERIVE);
    ajoute("console oblique tirée : énergie", s.energie, 343.0 / 10.0, DERIVE);
    let s = reseau(&console, &poutre, &encastre(0), &charge_selon(1, 0, p, 7.0));
    ajoute("console oblique fléchie : flèche P L³/(3 EI)", scalaire(&p, &s.deplacements[6..9]), 2401.0 / 9.0, LU);
    ajoute(
        "console oblique fléchie : rotation P L²/(2 EI) autour de e × p",
        scalaire(&q, &s.deplacements[9..12]),
        343.0 / 6.0,
        LU,
    );
    ajoute("console oblique fléchie : déplacement x", s.deplacements[6], 343.0 / 3.0, DERIVE);
    ajoute("console oblique fléchie : déplacement y", s.deplacements[7], -686.0 / 3.0, DERIVE);
    ajoute("console oblique fléchie : déplacement z", s.deplacements[8], 686.0 / 9.0, DERIVE);
    ajoute("console oblique fléchie : rotation x", s.deplacements[9], 49.0, DERIVE);
    ajoute("console oblique fléchie : rotation y", s.deplacements[10], 49.0 / 3.0, DERIVE);
    ajoute("console oblique fléchie : rotation z", s.deplacements[11], -49.0 / 2.0, DERIVE);
    ajoute("console oblique fléchie : moment d'encastrement x", s.reactions[3], -42.0, DERIVE);
    ajoute("console oblique fléchie : moment d'encastrement y", s.reactions[4], -14.0, DERIVE);
    ajoute("console oblique fléchie : moment d'encastrement z", s.reactions[5], 21.0, DERIVE);
    ajoute(
        "console oblique fléchie : moment de flexion au pied (selon e × p)",
        scalaire(&q, &s.efforts[0].flexion_a),
        49.0,
        DERIVE,
    );
    ajoute("console oblique fléchie : énergie", s.energie, 16807.0 / 18.0, DERIVE);
    let s = reseau(&console, &poutre, &encastre(0), &charge_selon(1, 3, e, 7.0));
    ajoute("console oblique tordue : rotation T L/GJ", scalaire(&e, &s.deplacements[9..12]), 7.0 * l / gj, LU);
    ajoute("console oblique tordue : rotation x", s.deplacements[9], 7.0, DERIVE);
    ajoute("console oblique tordue : rotation y", s.deplacements[10], 21.0 / 2.0, DERIVE);
    ajoute("console oblique tordue : rotation z", s.deplacements[11], 21.0, DERIVE);
    ajoute("console oblique tordue : moment de torsion", s.efforts[0].torsion, 7.0, DERIVE);
    ajoute("console oblique tordue : énergie", s.energie, 343.0 / 4.0, DERIVE);
    let s = reseau(&console, &poutre, &encastre(0), &charge_selon(1, 3, p, 7.0));
    ajoute(
        "console oblique, moment autour de p : rotation M L/EI",
        scalaire(&p, &s.deplacements[9..12]),
        7.0 * l / ei,
        DERIVE,
    );
    ajoute(
        "console oblique, moment autour de p : flèche M L²/(2 EI) selon p × e",
        scalaire(&q, &s.deplacements[6..9]),
        -343.0 / 6.0,
        DERIVE,
    );
    ajoute("console oblique, moment autour de p : déplacement x", s.deplacements[6], -49.0, DERIVE);
    ajoute("console oblique, moment autour de p : déplacement y", s.deplacements[7], -49.0 / 3.0, DERIVE);
    ajoute("console oblique, moment autour de p : déplacement z", s.deplacements[8], 49.0 / 2.0, DERIVE);
    ajoute("console oblique, moment autour de p : énergie", s.energie, 343.0 / 6.0, DERIVE);

    // La console en L : nœud 0 encastré, une poutre de a = 4 selon x, puis une de b = 3 selon y ; P = 7 selon −z au
    // bout. La seconde poutre fléchit, et tord la première de P b.
    let s = reseau(
        &[[0.0; 3], [4.0, 0.0, 0.0], [4.0, 3.0, 0.0]],
        &[(0, 1, RAIDEURS), (1, 2, RAIDEURS)],
        &encastre(0),
        &[(2, 2, -7.0)],
    );
    ajoute("console en L : flèche du coin −P a³/(3 EI)", s.deplacements[8], -448.0 / 9.0, DERIVE);
    ajoute("console en L : torsion du coin −P a b/GJ", s.deplacements[9], -42.0, DERIVE);
    ajoute("console en L : rotation y du coin P a²/(2 EI)", s.deplacements[10], 56.0 / 3.0, DERIVE);
    ajoute(
        "console en L : flèche du bout −P (a³/(3EI) + b³/(3EI) + a b²/GJ)",
        s.deplacements[14],
        -1771.0 / 9.0,
        DERIVE,
    );
    ajoute("console en L : rotation x du bout", s.deplacements[15], -105.0 / 2.0, DERIVE);
    ajoute("console en L : rotation y du bout", s.deplacements[16], 56.0 / 3.0, DERIVE);
    ajoute("console en L : réaction z", s.reactions[2], 7.0, DERIVE);
    ajoute("console en L : moment d'encastrement x", s.reactions[3], 21.0, DERIVE);
    ajoute("console en L : moment d'encastrement y", s.reactions[4], -28.0, DERIVE);
    ajoute("console en L : torsion de la première poutre", s.efforts[0].torsion, -21.0, DERIVE);
    ajoute("console en L : moment de flexion au pied", s.efforts[0].flexion_a[1], 28.0, DERIVE);
    ajoute("console en L : énergie", s.energie, 12397.0 / 18.0, DERIVE);

    // L'arbre en torsion : deux poutres le long de z (longueurs 2 et 3, GJ = 2 et 6), un moment 6 autour de z au bout.
    let s = reseau(
        &[[0.0; 3], [0.0, 0.0, 2.0], [0.0, 0.0, 5.0]],
        &[(0, 1, (ea, ei, 2.0)), (1, 2, (ea, ei, 6.0))],
        &encastre(0),
        &[(2, 5, 6.0)],
    );
    ajoute("arbre en torsion : rotation du milieu", s.deplacements[11], 6.0, DERIVE);
    ajoute("arbre en torsion : rotation du bout", s.deplacements[17], 9.0, DERIVE);
    ajoute("arbre en torsion : moment d'encastrement", s.reactions[5], -6.0, DERIVE);
    ajoute("arbre en torsion : torsion de la seconde poutre", s.efforts[1].torsion, 6.0, DERIVE);
    ajoute("arbre en torsion : énergie", s.energie, 27.0, DERIVE);

    // Le réseau cubique infini de côté l = 2, tiré selon x : l'énergie par nœud est la moitié de celle de l'étoile, le
    // volume par nœud l³ ; E* = EA/l².
    let (cote, epsilon) = (2.0, 1e-3);
    let module = etoile_cubique(cote, epsilon, RAIDEURS) / 2.0 / (0.5 * epsilon * epsilon) / (cote * cote * cote);
    ajoute("réseau cubique (l = 2) : module E*", module, ea / (cote * cote), DERIVE);

    // Les portiques de l'étape 14 tenus par des encastrements, tournés par R : les nombres de la 2D, lus dans leur
    // plan.
    let (locaux, energie, _) = portique_tourne(&[(0.0, 0.0), (2.0, 0.0)], &[(0, 1)], &[0], &[(1, 1, 7.0)]);
    ajoute("console tournée : flèche P L³/(3 EI)", locaux[1][1], 56.0 / 9.0, LU);
    ajoute("console tournée : rotation P L²/(2 EI)", locaux[1][2], 14.0 / 3.0, LU);
    ajoute("console tournée : énergie", energie, 196.0 / 9.0, DERIVE);
    let (locaux, energie, _) =
        portique_tourne(&[(0.0, 0.0), (0.0, 3.0), (4.0, 3.0)], &[(0, 1), (1, 2)], &[0], &[(2, 1, -7.0)]);
    ajoute("portique en L tourné : déplacement horizontal du coin", locaux[1][0], 42.0, DERIVE);
    ajoute("portique en L tourné : rotation du coin", locaux[1][2], -28.0, DERIVE);
    ajoute("portique en L tourné : déplacement vertical du bout", locaux[2][1], -7469.0 / 45.0, DERIVE);
    ajoute("portique en L tourné : énergie", energie, 52283.0 / 90.0, DERIVE);
    let (locaux, energie, _) = portique_tourne(
        &[(0.0, 0.0), (0.0, 3.0), (4.0, 3.0), (4.0, 0.0)],
        &[(0, 1), (1, 2), (2, 3)],
        &[0, 3],
        &[(1, 0, 7.0)],
    );
    ajoute("portique tourné : déplacement horizontal du nœud poussé", locaux[1][0], 298137.0 / 50635.0, DERIVE);
    ajoute("portique tourné : déplacement vertical du nœud poussé", locaux[1][1], 567.0 / 494.0, DERIVE);
    ajoute("portique tourné : rotation du nœud poussé", locaux[1][2], -371427.0 / 202540.0, DERIVE);
    ajoute("portique tourné : énergie", energie, 2086959.0 / 101270.0, DERIVE);
    cas
}

#[allow(dead_code)]
fn main() {
    print!("{}", tableau(&cas()));
}
