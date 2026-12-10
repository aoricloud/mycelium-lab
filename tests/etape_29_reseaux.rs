//! Étape 29 (M4) : les réseaux de poutres en volume, `poutres3d` sur le solveur creux de `creux` : l'égalité avec le
//! solveur plein dans l'ordre naturel, le degré minimal, le déterminisme, les portiques plans de l'étape 14 posés dans
//! les trois plans, un champ affine, les invariants (équilibre, énergie, superposition, réciprocité, corps rigide,
//! échelle, ordre), les branches pendantes, les mécanismes, le seuil, les poutres très courtes, le remplissage, le
//! plafond, les données invalides et les couches du dépôt.
//!
//! Les données (`reseau3d`, `cas_plans`, `grille_cubique`…) sont dans `etape_29/donnees.rs`, recopiées des modèles du
//! juge : les nombres mesurés en dépendent. Sans la fonctionnalité `etape-29`, ces tests sont ignorés.

#[path = "etape_13/outils.rs"]
mod outils;

#[path = "etape_29/donnees.rs"]
mod donnees;

use std::path::Path;

use donnees::{cas_plans, charges_au_hasard, grille_cubique, reseau3d};
use mycelium_lab::creux::{self, ErreurCreuse, MatriceCreuse, Renumerotation, TERMES_MAX};
use mycelium_lab::poutres;
use mycelium_lab::poutres3d::{
    ErreurPoutres3d, Noeud3d, Poutre3d, SolutionPoutres3d, longueur_et_direction, matrice_de_la_poutre,
    matrice_de_raideur, resoudre, resoudre_avec,
};
use mycelium_lab::raideur::{Appui, Charge, ErreurRaideur, Noeud};
use mycelium_lab::systeme::{self, SEUIL_SINGULIER};
use outils::{Hasard, ecart, partie_libre};

const TOLERANCE: f64 = 2e-11;
const EA: f64 = 5.0;
const EI: f64 = 3.0;
const GJ: f64 = 2.0;
const ORDRES: [Renumerotation; 2] = [Renumerotation::Aucune, Renumerotation::DegreMinimal];
/// Les raideurs d'une hyphe (un tube rond) : `EA = 22.9`, `EI = 18.3 / 49.0`, `GJ = EI / 1.3`.
const HYPHE_EA: f64 = 22.9;
const HYPHE_EI: f64 = 18.3 / 49.0;
const HYPHE_GJ: f64 = HYPHE_EI / 1.3;

type Vec3 = [f64; 3];
/// Un cas à refuser : son nom, ses nœuds, ses poutres, ses appuis.
type Cas = (String, Vec<Noeud3d>, Vec<Poutre3d>, Vec<Appui>);

fn plus(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn moins(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn fois_scalaire(s: f64, a: Vec3) -> Vec3 {
    [s * a[0], s * a[1], s * a[2]]
}

fn scalaire(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn vectoriel(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Le plus grand écart de deux vecteurs de trois nombres.
fn distance(a: Vec3, b: Vec3) -> f64 {
    moins(a, b).iter().fold(0.0_f64, |m, v| m.max(v.abs()))
}

fn plus_grand(v: &[f64]) -> f64 {
    v.iter().fold(0.0_f64, |m, x| m.max(x.abs()))
}

fn position(n: &Noeud3d) -> Vec3 {
    [n.x, n.y, n.z]
}

/// Les trois translations du nœud `i` dans un vecteur de déplacements (ou de réactions).
fn translation(u: &[f64], i: usize) -> Vec3 {
    [u[6 * i], u[6 * i + 1], u[6 * i + 2]]
}

/// Les trois rotations du nœud `i`.
fn rotation(u: &[f64], i: usize) -> Vec3 {
    [u[6 * i + 3], u[6 * i + 4], u[6 * i + 5]]
}

/// Les six degrés de liberté du nœud `noeud` tenus à zéro.
fn encastre(noeud: usize) -> Vec<Appui> {
    tenus(noeud, &[0, 1, 2, 3, 4, 5])
}

/// Les degrés de liberté `axes` du nœud `noeud` tenus à zéro.
fn tenus(noeud: usize, axes: &[usize]) -> Vec<Appui> {
    axes.iter().map(|&axe| Appui { noeud, axe, valeur: 0.0 }).collect()
}

fn resolu_avec(
    noeuds: &[Noeud3d],
    poutres: &[Poutre3d],
    appuis: &[Appui],
    charges: &[Charge],
    ordre: Renumerotation,
) -> SolutionPoutres3d {
    resoudre_avec(noeuds, poutres, appuis, charges, ordre, TERMES_MAX)
        .unwrap_or_else(|e| panic!("un réseau au hasard avec son encastrement se résout : {e:?}"))
}

fn resolu(noeuds: &[Noeud3d], poutres: &[Poutre3d], appuis: &[Appui], charges: &[Charge]) -> SolutionPoutres3d {
    resoudre(noeuds, poutres, appuis, charges)
        .unwrap_or_else(|e| panic!("un réseau au hasard avec son encastrement se résout : {e:?}"))
}

/// Les douze efforts d'extrémité de toutes les poutres, bout à bout.
fn efforts_a_plat(s: &SolutionPoutres3d) -> Vec<f64> {
    s.efforts.iter().flat_map(|e| e.extremites).collect()
}

/// Les termes rangés d'une matrice creuse, en triplets `(ligne, colonne, valeur)`.
fn termes_de(k: &MatriceCreuse) -> Vec<(usize, usize, f64)> {
    let mut termes = Vec::new();
    for i in 0..k.n() {
        let (colonnes, valeurs) = k.ligne(i);
        for (&j, &v) in colonnes.iter().zip(valeurs) {
            termes.push((i, j, v));
        }
    }
    termes
}

/// La matrice creuse recopiée dans une matrice pleine, rangée ligne par ligne.
fn recopie_pleine(k: &MatriceCreuse) -> Vec<f64> {
    let n = k.n();
    let mut pleine = vec![0.0; n * n];
    for (i, j, v) in termes_de(k) {
        pleine[i * n + j] = v;
    }
    pleine
}

/// Le vecteur des forces : les charges qui tombent sur le même degré de liberté s'ajoutent, dans l'ordre de la liste.
fn forces(noeuds: usize, charges: &[Charge]) -> Vec<f64> {
    let mut f = vec![0.0; 6 * noeuds];
    for c in charges {
        f[6 * c.noeud + c.axe] += c.valeur;
    }
    f
}

/// La longueur et la direction d'une poutre, écrites comme au contrat de `longueur_et_direction`.
fn longueur_du_contrat(noeuds: &[Noeud3d], p: &Poutre3d) -> (f64, Vec3) {
    let (a, b) = (&noeuds[p.a], &noeuds[p.b]);
    let (dx, dy, dz) = (b.x - a.x, b.y - a.y, b.z - a.z);
    let l = (dx * dx + dy * dy + dz * dz).sqrt();
    (l, [dx / l, dy / l, dz / l])
}

/// Les douze degrés de liberté d'une poutre : ceux de son nœud `a`, puis ceux de son nœud `b`.
fn deplacements_de_la_poutre(u: &[f64], p: &Poutre3d) -> [f64; 12] {
    std::array::from_fn(|d| if d < 6 { u[6 * p.a + d] } else { u[6 * p.b + d - 6] })
}

fn est_donnee_invalide<T>(resultat: &Result<T, ErreurPoutres3d>) -> bool {
    matches!(resultat, Err(ErreurPoutres3d::DonneeInvalide(_)))
}

// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn dans_l_ordre_naturel_un_reseau_en_volume_a_les_nombres_du_solveur_plein() {
    let mut h = Hasard(2903);
    let mut termes_vus = 0;
    for essai in 0..50 {
        let (noeuds, poutres) = reseau3d(&mut h, 2);
        let (n, ddl) = (noeuds.len(), 6 * noeuds.len());
        let charges = charges_au_hasard(&mut h, n);
        // Le nœud 0 est déplacé, pas seulement tenu : les réactions et le second membre en dépendent.
        let appuis: Vec<Appui> = (0..6).map(|axe| Appui { noeud: 0, axe, valeur: 1e-2 * h.pm() }).collect();
        let k = matrice_de_raideur(&noeuds, &poutres).expect("un réseau au hasard s'assemble");
        assert_eq!(k.n(), ddl, "essai {essai}");

        // La matrice est celle de ses termes, avec un nœud pour six inconnues (et pas sans).
        let termes = termes_de(&k);
        assert_eq!(termes.len(), k.termes(), "essai {essai} : les termes rangés");
        termes_vus += termes.len();
        let refaite = MatriceCreuse::depuis_termes(ddl, &termes).avec_noeuds((0..ddl).map(|i| i / 6).collect());
        assert!(k == refaite, "essai {essai} : la matrice refaite de ses termes, avec ses nœuds");
        assert!(k != MatriceCreuse::depuis_termes(ddl, &termes), "essai {essai} : sans les nœuds, une autre matrice");
        // Symétrique au bit.
        for &(i, j, v) in &termes {
            assert_eq!(k.terme(j, i).to_bits(), v.to_bits(), "essai {essai} : terme ({i}, {j})");
        }

        // Dans l'ordre naturel : les nombres de `systeme`, sur la matrice recopiée pleine.
        let pleine = recopie_pleine(&k);
        let imposes: Vec<(usize, f64)> = appuis.iter().map(|a| (6 * a.noeud + a.axe, a.valeur)).collect();
        let attendue = systeme::resoudre_avec_imposes(&pleine, &forces(n, &charges), &imposes)
            .expect("le solveur plein résout le réseau");
        let s = resolu_avec(&noeuds, &poutres, &appuis, &charges, Renumerotation::Aucune);
        assert!(s.deplacements == attendue.deplacements, "essai {essai} : déplacements");
        assert!(s.reactions == attendue.reactions, "essai {essai} : réactions");
        assert!(s.energie == attendue.energie, "essai {essai} : énergie {} et {}", s.energie, attendue.energie);
        let mode = systeme::plus_petit_mode(&partie_libre(&pleine, ddl, &[0, 1, 2, 3, 4, 5]), ddl - 6);
        assert!(s.statistiques.plus_petit_mode == mode, "essai {essai} : le mode {mode:e}");
        assert_eq!(s.statistiques.inconnues, ddl - 6, "essai {essai} : inconnues");
    }
    assert!(termes_vus > 0, "aucun terme rangé n'a été lu");
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn le_degre_minimal_rend_les_nombres_de_l_ordre_naturel_a_l_arrondi_pres() {
    let mut h = Hasard(2905);
    for essai in 0..50 {
        let (noeuds, poutres) = reseau3d(&mut h, 2);
        let charges = charges_au_hasard(&mut h, noeuds.len());
        let appuis = encastre(0);
        let naturel = resolu_avec(&noeuds, &poutres, &appuis, &charges, Renumerotation::Aucune);
        let minimal = resolu_avec(&noeuds, &poutres, &appuis, &charges, Renumerotation::DegreMinimal);
        let dep = ecart(&minimal.deplacements, &naturel.deplacements);
        assert!(dep < 1e-11, "essai {essai} : déplacements {dep:e}");
        let rea = ecart(&minimal.reactions, &naturel.reactions);
        assert!(rea < 1e-11, "essai {essai} : réactions {rea:e}");
        assert!(
            (minimal.energie - naturel.energie).abs() <= 1e-11 * naturel.energie.abs(),
            "essai {essai} : énergie {} et {}",
            minimal.energie,
            naturel.energie
        );
        let (m, p) = (minimal.statistiques, naturel.statistiques);
        assert!(
            m.termes_de_l <= p.termes_de_l,
            "essai {essai} : L a {} termes, contre {}",
            m.termes_de_l,
            p.termes_de_l
        );
        assert_eq!(m.termes_de_a, p.termes_de_a, "essai {essai} : termes de A");
        assert_eq!(m.inconnues, p.inconnues, "essai {essai} : inconnues");
        // `resoudre` est le degré minimal sous le plafond de 20 millions.
        assert_eq!(resolu(&noeuds, &poutres, &appuis, &charges), minimal, "essai {essai} : resoudre");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn deux_executions_rendent_les_memes_bits() {
    // Tout ce que la solution contient, au bit près.
    fn bits(s: &SolutionPoutres3d) -> Vec<u64> {
        let mut tout: Vec<f64> = s.deplacements.iter().chain(&s.reactions).copied().collect();
        tout.extend([s.energie, s.statistiques.plus_petit_mode]);
        for e in &s.efforts {
            tout.extend(e.extremites);
            tout.extend([e.normal, e.torsion, e.energie]);
            tout.extend(e.flexion_a);
            tout.extend(e.flexion_b);
        }
        tout.iter().map(|v| v.to_bits()).collect()
    }
    let mut h = Hasard(2908);
    let mut compares = 0;
    for essai in 0..5 {
        let (noeuds, poutres) = reseau3d(&mut h, 4);
        let charges = charges_au_hasard(&mut h, noeuds.len());
        for ordre in ORDRES {
            let a = resolu_avec(&noeuds, &poutres, &encastre(0), &charges, ordre);
            let b = resolu_avec(&noeuds, &poutres, &encastre(0), &charges, ordre);
            assert!(!a.efforts.is_empty(), "essai {essai} : des efforts à comparer");
            assert_eq!(bits(&a), bits(&b), "essai {essai}, {ordre:?}");
            assert_eq!(a.statistiques, b.statistiques, "essai {essai}, {ordre:?}");
            compares += bits(&a).len();
        }
    }
    assert!(compares > 0, "rien n'a été comparé");
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn les_portiques_de_l_etape_14_rendent_les_nombres_de_la_2d() {
    // Pour chaque plan : l'axe de `x` du plan, l'axe de `y`, et l'axe de la rotation (3 + l'axe de la normale).
    let plans = [(0, 1, 5), (1, 2, 3), (2, 0, 4)];
    let (mut cas, mut le_long_des_axes, mut au_bit, mut compares) = (0, 0, 0, 0);
    for (numero, (points, segments, (ea, ei), appuis_2d, charges_2d)) in cas_plans().into_iter().enumerate() {
        cas += 1;
        let noeuds_2d: Vec<Noeud> = points.iter().map(|&(x, y)| Noeud { x, y }).collect();
        let poutres_2d: Vec<poutres::Poutre> =
            segments.iter().map(|&(a, b)| poutres::Poutre { a, b, ea, ei }).collect();
        let appuis_plans: Vec<Appui> =
            appuis_2d.iter().map(|&(noeud, axe)| Appui { noeud, axe, valeur: 0.0 }).collect();
        let charges_plans: Vec<Charge> =
            charges_2d.iter().map(|&(noeud, axe, valeur)| Charge { noeud, axe, valeur }).collect();
        let s2 = poutres::resoudre(&noeuds_2d, &poutres_2d, &appuis_plans, &charges_plans)
            .unwrap_or_else(|e| panic!("cas {numero} : la 2D résout son portique : {e:?}"));
        let le_long_d_un_axe = segments.iter().all(|&(a, b)| points[a].0 == points[b].0 || points[a].1 == points[b].1);
        if le_long_d_un_axe {
            le_long_des_axes += 1;
        }
        for (plan, &(ia, ib, ir)) in plans.iter().enumerate() {
            let normale = ir - 3;
            let axe_3d = |axe: usize| [ia, ib, ir][axe];
            let noeuds: Vec<Noeud3d> = points
                .iter()
                .map(|&(x, y)| {
                    let mut c = [0.0; 3];
                    c[ia] = x;
                    c[ib] = y;
                    Noeud3d { x: c[0], y: c[1], z: c[2] }
                })
                .collect();
            let poutres_3d: Vec<Poutre3d> = segments.iter().map(|&(a, b)| Poutre3d { a, b, ea, ei, gj: GJ }).collect();
            // Les trois degrés de liberté du plan comme dans la 2D, les trois autres tenus à chaque nœud.
            let mut appuis: Vec<Appui> =
                appuis_plans.iter().map(|a| Appui { noeud: a.noeud, axe: axe_3d(a.axe), valeur: 0.0 }).collect();
            for noeud in 0..noeuds.len() {
                let hors_du_plan: Vec<usize> = (0..6).filter(|axe| ![ia, ib, ir].contains(axe)).collect();
                appuis.extend(tenus(noeud, &hors_du_plan));
            }
            let charges: Vec<Charge> =
                charges_plans.iter().map(|c| Charge { noeud: c.noeud, axe: axe_3d(c.axe), valeur: c.valeur }).collect();
            for ordre in ORDRES {
                let s3 = resolu_avec(&noeuds, &poutres_3d, &appuis, &charges, ordre);
                compares += 1;
                let dans_le_plan = |v: &[f64]| -> Vec<f64> {
                    (0..noeuds.len()).flat_map(|i| [v[6 * i + ia], v[6 * i + ib], v[6 * i + ir]]).collect()
                };
                let (u, r) = (dans_le_plan(&s3.deplacements), dans_le_plan(&s3.reactions));
                let etiquette = format!("cas {numero}, plan {plan}, {ordre:?}");
                if plan == 0 && ordre == Renumerotation::Aucune && le_long_d_un_axe {
                    // Les termes de la 3D sont ceux de la 2D, et l'ordre est le même : les mêmes nombres.
                    assert!(u == s2.deplacements, "{etiquette} : déplacements {u:?} et {:?}", s2.deplacements);
                    assert!(r == s2.reactions, "{etiquette} : réactions {r:?} et {:?}", s2.reactions);
                    assert!(s3.energie == s2.energie, "{etiquette} : énergie {} et {}", s3.energie, s2.energie);
                    au_bit += 1;
                } else {
                    let (du, dr) = (ecart(&u, &s2.deplacements), ecart(&r, &s2.reactions));
                    assert!(du < 1e-12 && dr < 1e-12, "{etiquette} : écarts {du:e} {dr:e}");
                    assert!(
                        (s3.energie - s2.energie).abs() <= 1e-12 * s2.energie.abs(),
                        "{etiquette} : énergie {} et {}",
                        s3.energie,
                        s2.energie
                    );
                }
                // Hors du plan : rien ne bouge, rien ne pousse.
                for i in 0..noeuds.len() {
                    for axe in (0..6).filter(|axe| ![ia, ib, ir].contains(axe)) {
                        assert!(s3.deplacements[6 * i + axe] == 0.0, "{etiquette} : déplacement hors du plan");
                        assert!(s3.reactions[6 * i + axe].abs() < 1e-12, "{etiquette} : réaction hors du plan");
                    }
                }
                // Les efforts : `N` de la 2D, pas de torsion, et le moment de flexion de la 2D sur la normale.
                assert_eq!(s3.efforts.len(), s2.efforts.len(), "{etiquette}");
                for (e, e2) in s3.efforts.iter().zip(&s2.efforts) {
                    assert!((e.normal - e2[3]).abs() < 1e-12, "{etiquette} : N {} et {}", e.normal, e2[3]);
                    assert!(e.torsion.abs() < 1e-12, "{etiquette} : T {}", e.torsion);
                    assert!((e.flexion_a[normale] + e2[2]).abs() < 1e-12, "{etiquette} : m_a {}", e.flexion_a[normale]);
                    assert!((e.flexion_b[normale] - e2[5]).abs() < 1e-12, "{etiquette} : m_b {}", e.flexion_b[normale]);
                }
            }
        }
    }
    assert_eq!(cas, 10, "dix cas plans");
    assert_eq!(le_long_des_axes, 9, "neuf cas sur dix ont leurs poutres le long des axes");
    assert_eq!(au_bit, 9, "neuf cas comparés au bit, dans le plan xy et l'ordre naturel");
    assert_eq!(compares, 60, "dix cas, trois plans, deux ordres");
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn un_morceau_du_reseau_cubique_suit_un_champ_affine_et_porte_ea_e_g_e() {
    let mut h = Hasard(2911);
    let champ = |g: &[[f64; 3]; 3], x: Vec3| -> Vec3 { [0, 1, 2].map(|i| scalaire(g[i], x)) };
    let mut poutres_vues = 0;
    for k in 2..=5_usize {
        let mut g = [[0.0; 3]; 3];
        for ligne in &mut g {
            for terme in ligne.iter_mut() {
                *terme = 1e-3 * h.pm();
            }
        }
        // Le vecteur axial de la partie antisymétrique de `G` : la rotation locale du champ.
        let omega = [0.5 * (g[2][1] - g[1][2]), 0.5 * (g[0][2] - g[2][0]), 0.5 * (g[1][0] - g[0][1])];
        let indice = |i: usize, j: usize, m: usize| (m * k + j) * k + i;
        let (mut noeuds, mut poutres, mut appuis) = (Vec::new(), Vec::new(), Vec::new());
        for m in 0..k {
            for j in 0..k {
                for i in 0..k {
                    let x = [1.5 * i as f64, 1.5 * j as f64, 1.5 * m as f64];
                    noeuds.push(Noeud3d { x: x[0], y: x[1], z: x[2] });
                    for (di, dj, dm) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                        if i + di < k && j + dj < k && m + dm < k {
                            let (a, b) = (indice(i, j, m), indice(i + di, j + dj, m + dm));
                            poutres.push(Poutre3d { a, b, ea: EA, ei: EI, gj: GJ });
                        }
                    }
                    // Le bord est déplacé de `G x` et tourné de `ω` ; l'intérieur est libre.
                    if [i, j, m].iter().any(|&c| c == 0 || c == k - 1) {
                        let u = champ(&g, x);
                        for axe in 0..6 {
                            let valeur = if axe < 3 { u[axe] } else { omega[axe - 3] };
                            appuis.push(Appui { noeud: indice(i, j, m), axe, valeur });
                        }
                    }
                }
            }
        }
        let s = resolu(&noeuds, &poutres, &appuis, &[]);
        let libres = (k - 2) * (k - 2) * (k - 2);
        assert_eq!(s.statistiques.inconnues, 6 * libres, "k = {k} : inconnues");
        for (i, n) in noeuds.iter().enumerate() {
            let (du, dt) = (
                distance(translation(&s.deplacements, i), champ(&g, position(n))),
                distance(rotation(&s.deplacements, i), omega),
            );
            assert!(du < 1e-15 && dt < 1e-15, "k = {k}, nœud {i} : écarts {du:e} {dt:e}");
        }
        assert_eq!(s.efforts.len(), poutres.len(), "k = {k}");
        for (p, e) in poutres.iter().zip(&s.efforts) {
            let (_, direction) = longueur_du_contrat(&noeuds, p);
            let attendu = EA * scalaire(direction, champ(&g, direction));
            assert!((e.normal - attendu).abs() < 1e-14, "k = {k} : N = {} au lieu de {attendu}", e.normal);
            assert!(e.torsion.abs() < 1e-14, "k = {k} : T = {}", e.torsion);
            poutres_vues += 1;
        }
    }
    // Trois directions de `k² (k − 1)` poutres, pour `k` de 2 à 5.
    assert_eq!(poutres_vues, 3 * (4 + 18 + 48 + 100), "les poutres des quatre réseaux");
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_solution_tient_l_equilibre_l_energie_et_les_efforts() {
    let mut h = Hasard(2912);
    let mut poutres_vues = 0;
    for essai in 0..100 {
        let (noeuds, poutres) = reseau3d(&mut h, 0);
        let (n, ddl) = (noeuds.len(), 6 * noeuds.len());
        let charges = charges_au_hasard(&mut h, n);
        let s = resolu(&noeuds, &poutres, &encastre(0), &charges);
        let (k, f) = (matrice_de_raideur(&noeuds, &poutres).unwrap(), forces(n, &charges));

        // K u = f + R, les réactions n'étant qu'à l'encastrement : exactement.
        let totales: Vec<f64> = f.iter().zip(&s.reactions).map(|(f, r)| f + r).collect();
        assert!(ecart(&k.produit(&s.deplacements), &totales) < TOLERANCE, "essai {essai} : K u = f + R");
        assert!((0..6).all(|d| s.deplacements[d] == 0.0), "essai {essai} : l'encastrement ne bouge pas");
        assert!((6..ddl).all(|d| s.reactions[d] == 0.0), "essai {essai} : pas de réaction hors de l'encastrement");

        // Les forces et les moments (à l'origine) du réseau, appuis compris, sont en équilibre.
        let (mut force, mut moment) = ([0.0; 3], [0.0; 3]);
        for (i, nd) in noeuds.iter().enumerate() {
            let (fi, mi) = (translation(&totales, i), rotation(&totales, i));
            force = plus(force, fi);
            moment = plus(moment, plus(mi, vectoriel(position(nd), fi)));
        }
        assert!(
            plus_grand(&force).max(plus_grand(&moment)) < TOLERANCE,
            "essai {essai} : équilibre {force:?} {moment:?}"
        );

        let (mut travail, mut somme_des_energies) = (0.0, 0.0);
        for (d, fd) in f.iter().enumerate() {
            travail += 0.5 * fd * s.deplacements[d];
        }
        assert_eq!(s.efforts.len(), poutres.len(), "essai {essai}");
        for (p, e) in poutres.iter().zip(&s.efforts) {
            poutres_vues += 1;
            let (l, direction) = longueur_du_contrat(&noeuds, p);
            assert!(
                longueur_et_direction(&noeuds, p.a, p.b) == Ok((l, direction)),
                "essai {essai} : longueur et direction"
            );
            let x = &e.extremites;
            let (f_a, m_a, f_b, m_b) =
                ([x[0], x[1], x[2]], [x[3], x[4], x[5]], [x[6], x[7], x[8]], [x[9], x[10], x[11]]);
            let d = moins(position(&noeuds[p.b]), position(&noeuds[p.a]));
            // La poutre est en équilibre : forces et moments.
            let somme_des_forces = plus_grand(&plus(f_a, f_b));
            let somme_des_moments = plus_grand(&plus(plus(m_a, m_b), vectoriel(d, f_b)));
            assert!(somme_des_forces.max(somme_des_moments) < TOLERANCE, "essai {essai} : équilibre d'une poutre");
            // L'effort normal et la torsion sont la raideur fois l'allongement et la torsion relative.
            let (u_a, u_b) = (translation(&s.deplacements, p.a), translation(&s.deplacements, p.b));
            let (t_a, t_b) = (rotation(&s.deplacements, p.a), rotation(&s.deplacements, p.b));
            let allongement = scalaire(direction, moins(u_b, u_a));
            let torsion = scalaire(direction, moins(t_b, t_a));
            assert!((e.normal - p.ea / l * allongement).abs() < TOLERANCE, "essai {essai} : N = {}", e.normal);
            assert!((e.torsion - p.gj / l * torsion).abs() < TOLERANCE, "essai {essai} : T = {}", e.torsion);
            // Les définitions : N, T, m_a, m_b, et le saut de moment le long de la poutre.
            assert!((e.normal - scalaire(direction, f_b)).abs() < TOLERANCE, "essai {essai} : N = e·F_b");
            assert!((e.torsion - scalaire(direction, m_b)).abs() < TOLERANCE, "essai {essai} : T = e·M_b");
            assert!((e.torsion + scalaire(direction, m_a)).abs() < TOLERANCE, "essai {essai} : T = −e·M_a");
            let perpendiculaire = |v: Vec3| moins(v, fois_scalaire(scalaire(direction, v), direction));
            assert!(
                distance(e.flexion_a, fois_scalaire(-1.0, perpendiculaire(m_a))) < TOLERANCE,
                "essai {essai} : m_a"
            );
            assert!(distance(e.flexion_b, perpendiculaire(m_b)) < TOLERANCE, "essai {essai} : m_b");
            let saut = moins(e.flexion_b, e.flexion_a);
            let attendu = fois_scalaire(-l, vectoriel(direction, f_b));
            assert!(distance(saut, attendu) < TOLERANCE, "essai {essai} : m_b − m_a");
            assert!(scalaire(direction, e.flexion_a).abs() < TOLERANCE, "essai {essai} : m_a ⟂ e");
            assert!(scalaire(direction, e.flexion_b).abs() < TOLERANCE, "essai {essai} : m_b ⟂ e");
            // L'énergie de la poutre est `½ u_eᵀ K_e u_e`, et celle du réseau la somme des leurs.
            let ke = matrice_de_la_poutre(direction, l, p.ea, p.ei, p.gj);
            let ue = deplacements_de_la_poutre(&s.deplacements, p);
            let mut demi_energie = 0.0;
            for (i, ligne) in ke.iter().enumerate() {
                let kue: f64 = ligne.iter().zip(&ue).map(|(a, b)| a * b).sum();
                demi_energie += 0.5 * ue[i] * kue;
            }
            assert!((e.energie - demi_energie).abs() < TOLERANCE, "essai {essai} : énergie {}", e.energie);
            somme_des_energies += e.energie;
        }
        assert!((s.energie - somme_des_energies).abs() < TOLERANCE, "essai {essai} : somme des énergies");
        assert!((s.energie - travail).abs() < TOLERANCE, "essai {essai} : énergie {} et ½ f·u = {travail}", s.energie);
    }
    assert!(poutres_vues > 0, "aucune poutre n'a été vue");
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn la_superposition_la_reciprocite_le_corps_rigide_l_echelle_et_l_ordre() {
    let mut h = Hasard(2913);
    let somme = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x + y).collect::<Vec<f64>>();
    for essai in 0..60 {
        let (noeuds, poutres) = reseau3d(&mut h, 0);
        let (n, appuis) = (noeuds.len(), encastre(0));
        let (charges, autres) = (charges_au_hasard(&mut h, n), charges_au_hasard(&mut h, n));
        let s = resolu(&noeuds, &poutres, &appuis, &charges);

        // Superposition : la solution de deux jeux de charges est la somme des deux solutions.
        let seule = resolu(&noeuds, &poutres, &appuis, &autres);
        let ensemble = resolu(&noeuds, &poutres, &appuis, &[charges.clone(), autres].concat());
        let attendus = somme(&s.deplacements, &seule.deplacements);
        assert!(ecart(&ensemble.deplacements, &attendus) < TOLERANCE, "essai {essai} : superposition");
        let attendues = somme(&s.reactions, &seule.reactions);
        assert!(ecart(&ensemble.reactions, &attendues) < TOLERANCE, "essai {essai} : superposition, réactions");
        let efforts = somme(&efforts_a_plat(&s), &efforts_a_plat(&seule));
        assert!(ecart(&efforts_a_plat(&ensemble), &efforts) < TOLERANCE, "essai {essai} : superposition, efforts");

        // Réciprocité de Maxwell-Betti : le déplacement en `i` dû à une charge 1 en `j` égale celui en `j` dû à `i`.
        // `i` et `j` : deux degrés de liberté libres, différents (hors de l'encastrement).
        let libres = 6 * n - 6;
        let rang = h.jusqu_a(libres);
        let (i, j) = (6 + rang, 6 + (rang + 1 + h.jusqu_a(libres - 1)) % libres);
        let unite = |ddl: usize| {
            resolu(&noeuds, &poutres, &appuis, &[Charge { noeud: ddl / 6, axe: ddl % 6, valeur: 1.0 }]).deplacements
        };
        assert!(i != j, "deux degrés de liberté différents");
        assert!((unite(j)[i] - unite(i)[j]).abs() < TOLERANCE, "essai {essai} : Maxwell {i} {j}");

        // L'échelle : `EA`, `EI` et `GJ` fois trois divisent les déplacements par trois ; les efforts restent.
        let raides: Vec<Poutre3d> =
            poutres.iter().map(|p| Poutre3d { ea: 3.0 * p.ea, ei: 3.0 * p.ei, gj: 3.0 * p.gj, ..*p }).collect();
        let raide = resolu(&noeuds, &raides, &appuis, &charges);
        let tiers: Vec<f64> = s.deplacements.iter().map(|u| u / 3.0).collect();
        assert!(ecart(&raide.deplacements, &tiers) < TOLERANCE, "essai {essai} : échelle");
        assert!(ecart(&efforts_a_plat(&raide), &efforts_a_plat(&s)) < TOLERANCE, "essai {essai} : échelle, efforts");

        // L'ordre : les poutres renversées et prises à rebours donnent les mêmes déplacements ; `N` et `T` gardent leur
        // signe, `m_a` et `m_b` s'échangent et changent de signe.
        let renversees: Vec<Poutre3d> = poutres.iter().rev().map(|p| Poutre3d { a: p.b, b: p.a, ..*p }).collect();
        let r = resolu(&noeuds, &renversees, &appuis, &charges);
        assert!(ecart(&r.deplacements, &s.deplacements) < TOLERANCE, "essai {essai} : déplacements à rebours");
        let total = poutres.len();
        assert_eq!(r.efforts.len(), total, "essai {essai}");
        for (p, e) in s.efforts.iter().enumerate() {
            let rebours = &r.efforts[total - 1 - p];
            assert!((rebours.normal - e.normal).abs() < TOLERANCE, "essai {essai}, poutre {p} : N à rebours");
            assert!((rebours.torsion - e.torsion).abs() < TOLERANCE, "essai {essai}, poutre {p} : T à rebours");
            let (m_a, m_b) = (fois_scalaire(-1.0, e.flexion_b), fois_scalaire(-1.0, e.flexion_a));
            assert!(distance(rebours.flexion_a, m_a) < TOLERANCE, "essai {essai}, poutre {p} : m_a à rebours");
            assert!(distance(rebours.flexion_b, m_b) < TOLERANCE, "essai {essai}, poutre {p} : m_b à rebours");
        }

        // Corps rigide : l'encastrement déplacé d'une translation `t` et d'une petite rotation `ω`, sans charge : tout le
        // réseau suit (`u = t + ω × x`, `θ = ω`), sans réaction ni énergie.
        let t = [h.pm(), h.pm(), h.pm()];
        let omega = fois_scalaire(1e-3, [h.pm(), h.pm(), h.pm()]);
        let rigide = |x: Vec3| plus(t, vectoriel(omega, x));
        let u_0 = rigide(position(&noeuds[0]));
        let pousses: Vec<Appui> = (0..6)
            .map(|axe| Appui { noeud: 0, axe, valeur: if axe < 3 { u_0[axe] } else { omega[axe - 3] } })
            .collect();
        let mouvement = resolu(&noeuds, &poutres, &pousses, &[]);
        let attendus: Vec<f64> = noeuds.iter().flat_map(|nd| [rigide(position(nd)), omega].concat()).collect();
        let suit = ecart(&mouvement.deplacements, &attendus);
        assert!(suit < 1e-12, "essai {essai} : le réseau suit le mouvement rigide à {suit:e}");
        assert!(plus_grand(&mouvement.reactions) < 1e-11, "essai {essai} : réactions du corps rigide");
        assert!(mouvement.energie.abs() < 1e-13, "essai {essai} : énergie du corps rigide {}", mouvement.energie);
    }
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn une_branche_pendante_ne_porte_rien_et_ne_change_rien() {
    let mut h = Hasard(2917);
    for essai in 0..40 {
        let (noeuds, poutres) = reseau3d(&mut h, 0);
        let n = noeuds.len();
        let charges = charges_au_hasard(&mut h, n);
        let avant = resolu(&noeuds, &poutres, &encastre(0), &charges);

        // Une branche de trois poutres, accrochée à un nœud autre que l'encastrement, sans charge.
        let attache = 1 + h.jusqu_a(n - 1);
        let (mut noeuds_2, mut poutres_2) = (noeuds.clone(), poutres.clone());
        let (mut dernier, mut ou) = (attache, position(&noeuds[attache]));
        for _ in 0..3 {
            let pas = [0.3 + 0.2 * h.pm(), 0.3 * h.pm(), 0.4 + 0.2 * h.pm()];
            ou = plus(ou, pas);
            noeuds_2.push(Noeud3d { x: ou[0], y: ou[1], z: ou[2] });
            poutres_2.push(Poutre3d { a: dernier, b: noeuds_2.len() - 1, ea: 1.5, ei: 1.2, gj: 1.1 });
            dernier = noeuds_2.len() - 1;
        }
        let apres = resolu(&noeuds_2, &poutres_2, &encastre(0), &charges);

        // Le réseau ne change pas.
        assert!(ecart(&apres.deplacements[..6 * n], &avant.deplacements) < TOLERANCE, "essai {essai} : déplacements");
        assert!(ecart(&apres.reactions[..6 * n], &avant.reactions) < TOLERANCE, "essai {essai} : réactions");
        assert!(apres.reactions[6 * n..].iter().all(|&r| r == 0.0), "essai {essai} : réactions de la branche");
        assert!((apres.energie - avant.energie).abs() < TOLERANCE, "essai {essai} : énergie");
        assert_eq!(apres.efforts.len(), poutres.len() + 3, "essai {essai}");

        // La branche suit son attache comme un corps rigide : `u = u₀ + θ₀ × bras`, `θ = θ₀`.
        let (u_0, theta_0) = (translation(&apres.deplacements, attache), rotation(&apres.deplacements, attache));
        for i in n..n + 3 {
            let bras = moins(position(&noeuds_2[i]), position(&noeuds_2[attache]));
            let suit = distance(translation(&apres.deplacements, i), plus(u_0, vectoriel(theta_0, bras)));
            assert!(suit < TOLERANCE, "essai {essai}, nœud {i} : la branche suit son attache à {suit:e}");
            assert!(distance(rotation(&apres.deplacements, i), theta_0) < TOLERANCE, "essai {essai}, nœud {i} : θ");
        }

        // Ses efforts et son énergie sont nuls.
        for e in &apres.efforts[poutres.len()..] {
            let tout = [&e.extremites[..], &e.flexion_a, &e.flexion_b, &[e.normal, e.torsion, e.energie]].concat();
            assert!(plus_grand(&tout) < TOLERANCE, "essai {essai} : une branche pendante ne porte rien : {e:?}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn les_mecanismes_en_volume_ne_rendent_jamais_un_nombre() {
    let poutre = |a: usize, b: usize| Poutre3d { a, b, ea: EA, ei: EI, gj: GJ };
    let noeud = |x: f64, y: f64, z: f64| Noeud3d { x, y, z };
    let translations = [0, 1, 2];
    let tout_sauf = |libre: usize| -> Vec<usize> { (0..6).filter(|&axe| axe != libre).collect() };

    // Les mécanismes : (nom, nœuds, poutres, appuis).
    let droite = vec![noeud(0.0, 0.0, 0.0), noeud(2.0, 3.0, 6.0)];
    let chaine = vec![noeud(0.0, 0.0, 0.0), noeud(1.0, 0.5, 0.0), noeud(2.0, 0.7, 0.4), noeud(3.0, 0.0, 0.0)];
    let chaine_poutres = vec![poutre(0, 1), poutre(1, 2), poutre(2, 3)];
    let deux_rotules = [tenus(0, &translations), tenus(3, &translations)].concat();
    let mut mecanismes: Vec<Cas> = vec![
        ("une rotule".into(), droite.clone(), vec![poutre(0, 1)], tenus(0, &translations)),
        (
            "deux rotules".into(),
            droite.clone(),
            vec![poutre(0, 1)],
            [tenus(0, &translations), tenus(1, &translations)].concat(),
        ),
        ("aucun appui".into(), droite.clone(), vec![poutre(0, 1)], vec![]),
        (
            "un nœud sans poutre".into(),
            [droite.clone(), vec![noeud(5.0, 5.0, 5.0)]].concat(),
            vec![poutre(0, 1)],
            encastre(0),
        ),
        ("la chaîne entre deux rotules".into(), chaine.clone(), chaine_poutres.clone(), deux_rotules.clone()),
    ];
    for libre in 0..6 {
        mecanismes.push((
            format!("cinq appuis sur six, le degré {libre} libre"),
            droite.clone(),
            vec![poutre(0, 1)],
            tenus(0, &tout_sauf(libre)),
        ));
    }
    let pousse = [Charge { noeud: 1, axe: 1, valeur: 1.0 }];
    let mut refuses = 0;
    for (nom, noeuds, poutres, appuis) in &mecanismes {
        for ordre in ORDRES {
            for charges in [&[][..], &pousse[..]] {
                let r = resoudre_avec(noeuds, poutres, appuis, charges, ordre, TERMES_MAX);
                assert_eq!(r.err(), Some(ErreurPoutres3d::Mecanisme), "{nom}, {ordre:?}, {} charge(s)", charges.len());
                refuses += 1;
            }
        }
    }
    assert_eq!(refuses, 11 * 2 * 2, "les mécanismes à la main");

    // Deux cas valides : la chaîne tenue en plus en rotation autour de son axe, et le nœud sans poutre entièrement tenu.
    let chaine_tenue = [deux_rotules, tenus(0, &[3])].concat();
    let isole = [droite.clone(), vec![noeud(5.0, 5.0, 5.0)]].concat();
    let isole_tenu = [encastre(0), encastre(2)].concat();
    let mut valides = 0;
    for ordre in ORDRES {
        for charges in [&[][..], &pousse[..]] {
            let r = resoudre_avec(&chaine, &chaine_poutres, &chaine_tenue, charges, ordre, TERMES_MAX);
            assert!(r.is_ok(), "la chaîne tenue en θx : {r:?}");
            let r = resoudre_avec(&isole, &[poutre(0, 1)], &isole_tenu, charges, ordre, TERMES_MAX);
            assert!(r.is_ok(), "un nœud sans poutre entièrement tenu : {r:?}");
            valides += 2;
        }
    }
    assert_eq!(valides, 8);

    // Des réseaux au hasard, de raideurs proches ou très différentes (jusqu'à 2e12 fois), privés d'un appui tiré :
    // jamais un nombre.
    let mut h = Hasard(2914);
    let mut au_hasard = 0;
    for essai in 0..120 {
        let (noeuds, poutres) = reseau3d(&mut h, essai % 13);
        let libre = h.jusqu_a(6);
        let charges = charges_au_hasard(&mut h, noeuds.len());
        let appuis = tenus(0, &tout_sauf(libre));
        for ordre in ORDRES {
            for charges in [&[][..], &charges[..]] {
                let r = resoudre_avec(&noeuds, &poutres, &appuis, charges, ordre, TERMES_MAX);
                assert_eq!(r.err(), Some(ErreurPoutres3d::Mecanisme), "essai {essai}, degré {libre}, {ordre:?}");
                au_hasard += 1;
            }
        }
    }
    assert_eq!(au_hasard, 120 * 2 * 2);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn le_seuil_separe_les_reseaux_valides_des_mecanismes() {
    let mut h = Hasard(2915);
    let tenus_a_zero = |axes: &[usize]| -> Vec<(usize, f64)> { axes.iter().map(|&axe| (axe, 0.0)).collect() };
    let (mut valides, mut refuses) = (0, 0);
    for essai in 0..200 {
        let (noeuds, poutres) = reseau3d(&mut h, essai % 10);
        let k = matrice_de_raideur(&noeuds, &poutres).expect("un réseau au hasard s'assemble");
        let libere = h.jusqu_a(6);
        let encastre_libere: Vec<usize> = (0..6).filter(|&axe| axe != libere).collect();
        for ordre in ORDRES {
            // Valide : encastré au nœud 0.
            let valide = creux::plus_petit_mode(&k, &tenus_a_zero(&[0, 1, 2, 3, 4, 5]), ordre, TERMES_MAX)
                .expect("le plafond n'est pas atteint");
            assert!(valide > 1e-9, "essai {essai}, {ordre:?} : mode {valide:e} d'un réseau valide");
            let s = resolu_avec(&noeuds, &poutres, &encastre(0), &[], ordre);
            assert_eq!(
                s.statistiques.plus_petit_mode.to_bits(),
                valide.to_bits(),
                "essai {essai}, {ordre:?} : le mode de la solution est celui de `plus_petit_mode`"
            );
            valides += 1;
            // Mécanisme : un degré de liberté de l'encastrement libéré.
            let refuse = creux::plus_petit_mode(&k, &tenus_a_zero(&encastre_libere), ordre, TERMES_MAX)
                .expect("le plafond n'est pas atteint");
            assert!(refuse < 1e-14, "essai {essai}, {ordre:?}, degré {libere} libre : mode {refuse:e}");
            assert!(refuse <= SEUIL_SINGULIER && SEUIL_SINGULIER < valide, "le seuil est entre les deux");
            let r = resoudre_avec(&noeuds, &poutres, &tenus(0, &encastre_libere), &[], ordre, TERMES_MAX);
            assert_eq!(r.err(), Some(ErreurPoutres3d::Mecanisme), "essai {essai}, {ordre:?}");
            refuses += 1;
        }
    }
    assert_eq!((valides, refuses), (400, 400));
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn une_poutre_bien_trop_courte_fait_refuser_le_reseau_plutot_que_de_rendre_un_nombre_faux() {
    // Une console en trois poutres le long de `x`, aux abscisses 0, 1, 1 + c, 2 + c : la poutre du milieu, de
    // longueur c, est de plus en plus courte devant les autres (donc de plus en plus raide).
    let console = |c: f64| {
        let noeuds: Vec<Noeud3d> =
            [0.0, 1.0, 1.0 + c, 2.0 + c].iter().map(|&x| Noeud3d { x, y: 0.0, z: 0.0 }).collect();
        let poutres: Vec<Poutre3d> =
            (0..3).map(|a| Poutre3d { a, b: a + 1, ea: HYPHE_EA, ei: HYPHE_EI, gj: HYPHE_GJ }).collect();
        (noeuds, poutres)
    };
    let charge = [Charge { noeud: 3, axe: 2, valeur: 1.0 }];
    let (mut acceptees, mut refusees) = (0, 0);
    for c in [1.0, 1e-1, 1e-2, 1e-3] {
        let (noeuds, poutres) = console(c);
        for ordre in ORDRES {
            let s = resoudre_avec(&noeuds, &poutres, &encastre(0), &charge, ordre, TERMES_MAX)
                .unwrap_or_else(|e| panic!("c = {c:e}, {ordre:?} : la console est valide : {e:?}"));
            let mode = s.statistiques.plus_petit_mode;
            assert!(mode > 1e-11, "c = {c:e}, {ordre:?} : mode {mode:e}");
            // La flèche d'une console de longueur 2 + c, chargée de 1 au bout : (2 + c)³ / (3 EI), à 2,2e-15 / mode près.
            let longueur = 2.0 + c;
            let fleche = s.deplacements[6 * 3 + 2];
            let erreur = (fleche * 3.0 * HYPHE_EI / (longueur * longueur * longueur) - 1.0).abs();
            assert!(
                erreur <= 2.2e-15 / mode,
                "c = {c:e}, {ordre:?} : flèche {fleche}, erreur {erreur:e}, mode {mode:e}"
            );
            acceptees += 1;
        }
    }
    for c in [1e-4, 1e-5, 1e-6, 1e-7] {
        let (noeuds, poutres) = console(c);
        for ordre in ORDRES {
            let r = resoudre_avec(&noeuds, &poutres, &encastre(0), &charge, ordre, TERMES_MAX);
            assert_eq!(r.err(), Some(ErreurPoutres3d::Mecanisme), "c = {c:e}, {ordre:?}");
            refusees += 1;
        }
    }
    assert_eq!((acceptees, refusees), (8, 8));
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn le_remplissage_d_un_arbre_est_nul_et_celui_d_une_grille_est_un_nombre_fixe() {
    // Un arbre de 60 nœuds (celui du prototype) : le nœud `i` pend au nœud `i / 2` si `i % 3 == 0`, sinon à `i − 1`.
    let noeuds: Vec<Noeud3d> =
        (0..60).map(|i| Noeud3d { x: 0.5 * i as f64, y: 0.3 * (i % 7) as f64, z: 0.2 * (i % 5) as f64 }).collect();
    let poutres: Vec<Poutre3d> =
        (1..60).map(|i| Poutre3d { a: if i % 3 == 0 { i / 2 } else { i - 1 }, b: i, ea: EA, ei: EI, gj: GJ }).collect();
    assert_eq!(poutres.len(), 59);
    let minimal = resolu_avec(&noeuds, &poutres, &encastre(0), &[], Renumerotation::DegreMinimal).statistiques;
    assert_eq!(minimal.inconnues, 354);
    // 21 termes par nœud libre qui porte une poutre, 36 par poutre entre deux nœuds libres (une seule touche le nœud 0).
    assert_eq!(minimal.termes_de_a, 59 * 21 + 58 * 36);
    assert_eq!(minimal.termes_de_l, 59 * 21 + 58 * 36, "un arbre éliminé par les feuilles ne remplit rien");
    // Dans l'ordre naturel, il remplit.
    let naturel = resolu_avec(&noeuds, &poutres, &encastre(0), &[], Renumerotation::Aucune).statistiques;
    assert_eq!(naturel.termes_de_a, minimal.termes_de_a);
    assert_eq!(naturel.termes_de_l, 13_083, "l'ordre naturel remplit l'arbre");

    // Une grille cubique de `k³` nœuds, tenue en bas, poussée de −1 en haut : (k, termes de A, termes de L).
    let mut grilles = 0;
    for (k, termes_de_a, termes_de_l) in [(5, 7695, 20619), (6, 15552, 62136)] {
        let (noeuds, poutres, appuis) = grille_cubique(k);
        let s = resolu(&noeuds, &poutres, &appuis, &[]);
        let inconnues = 6 * k * k * (k - 2);
        let st = s.statistiques;
        assert_eq!((st.inconnues, st.termes_de_a, st.termes_de_l), (inconnues, termes_de_a, termes_de_l), "k = {k}");
        // La face poussée porte `k²` colonnes de `k − 1` poutres : la raideur est `k² EA / (k − 1)`.
        let haut = k * k * (k - 1);
        let raideur: f64 = (haut..k * k * k).map(|i| -s.reactions[6 * i + 2]).sum();
        let attendue = (k * k) as f64 * HYPHE_EA / (k - 1) as f64;
        assert!(ecart(&[raideur], &[attendue]) < 1e-12, "k = {k} : raideur {raideur} au lieu de {attendue}");
        grilles += 1;
    }
    assert_eq!(grilles, 2);
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn au_dela_du_plafond_le_reseau_est_refuse_avec_son_compte() {
    assert_eq!(TERMES_MAX, 20_000_000);
    let (noeuds, poutres, appuis) = grille_cubique(5);
    let ordre = Renumerotation::DegreMinimal;
    // Sous le plafond de 20619 − 1 : refusée avec son compte ; sous 20619 : acceptée (à l'égalité, on accepte).
    let r = resoudre_avec(&noeuds, &poutres, &appuis, &[], ordre, 20619 - 1);
    assert_eq!(r.err(), Some(ErreurPoutres3d::TropGrand { termes_de_l: 20619 }));
    let r = resoudre_avec(&noeuds, &poutres, &appuis, &[], ordre, 20619);
    assert!(r.is_ok(), "{:?}", r.err());
    // Sans appui, la grille est un mécanisme, mais on ne le voit qu'au calcul : le plafond vient d'abord.
    let r = resoudre_avec(&noeuds, &poutres, &[], &[], ordre, 0);
    assert!(matches!(r, Err(ErreurPoutres3d::TropGrand { .. })), "{:?}", r.err());
    // Une poutre de longueur nulle : les données d'abord.
    let mut avec_une_poutre_nulle = poutres.clone();
    avec_une_poutre_nulle.push(Poutre3d { a: 0, b: 0, ea: HYPHE_EA, ei: HYPHE_EI, gj: HYPHE_GJ });
    let r = resoudre_avec(&noeuds, &avec_une_poutre_nulle, &appuis, &[], ordre, 0);
    assert!(est_donnee_invalide(&r), "{:?}", r.err());
    // Une grille de 20³ nœuds : `resoudre` la refuse, avec le compte des termes de `L`, avant de prendre la mémoire.
    let (noeuds, poutres, appuis) = grille_cubique(20);
    let r = resoudre(&noeuds, &poutres, &appuis, &[]);
    assert_eq!(r.err(), Some(ErreurPoutres3d::TropGrand { termes_de_l: 26_569_188 }));
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn les_donnees_invalides_sont_refusees() {
    let noeuds = [Noeud3d { x: 0.0, y: 0.0, z: 0.0 }, Noeud3d { x: 1.0, y: 2.0, z: 2.0 }];
    let poutre = Poutre3d { a: 0, b: 1, ea: EA, ei: EI, gj: GJ };
    let pousse = [Charge { noeud: 1, axe: 1, valeur: 1.0 }];
    let mut refus = 0;
    // Un réseau est refusé en `DonneeInvalide`, dans les deux ordres.
    let mut refuse = |noeuds: &[Noeud3d], poutres: &[Poutre3d], appuis: &[Appui], charges: &[Charge], quoi: &str| {
        for ordre in ORDRES {
            let r = resoudre_avec(noeuds, poutres, appuis, charges, ordre, TERMES_MAX);
            assert!(est_donnee_invalide(&r), "{quoi}, {ordre:?} : {:?}", r.err());
        }
        refus += 1;
    };
    // Le réseau de départ est valide.
    for ordre in ORDRES {
        let r = resoudre_avec(&noeuds, &[poutre], &encastre(0), &pousse, ordre, TERMES_MAX);
        assert!(r.is_ok(), "le réseau de départ est valide : {:?}", r.err());
    }
    for mauvaise in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        for (nom, p) in [
            ("ea", Poutre3d { ea: mauvaise, ..poutre }),
            ("ei", Poutre3d { ei: mauvaise, ..poutre }),
            ("gj", Poutre3d { gj: mauvaise, ..poutre }),
        ] {
            refuse(&noeuds, &[p], &encastre(0), &pousse, &format!("{nom} = {mauvaise}"));
            assert!(matrice_de_raideur(&noeuds, &[p]).is_err(), "{nom} = {mauvaise} : l'assemblage");
        }
    }
    for mauvaise in [f64::NAN, f64::INFINITY] {
        for axe in 0..3 {
            // Une coordonnée non finie sur un nœud de poutre, puis sur un nœud sans poutre, tenu.
            let mut abime = noeuds[1];
            match axe {
                0 => abime.x = mauvaise,
                1 => abime.y = mauvaise,
                _ => abime.z = mauvaise,
            }
            refuse(&[noeuds[0], abime], &[poutre], &encastre(0), &pousse, &format!("nœud {axe} = {mauvaise}"));
            let seul = [noeuds[0], noeuds[1], abime];
            let tenus_tous = [encastre(0), encastre(2)].concat();
            refuse(&seul, &[poutre], &tenus_tous, &pousse, &format!("nœud sans poutre {axe} = {mauvaise}"));
        }
        let charge = [Charge { noeud: 1, axe: 2, valeur: mauvaise }];
        refuse(&noeuds, &[poutre], &encastre(0), &charge, &format!("charge {mauvaise}"));
        let appui = [encastre(0), vec![Appui { noeud: 1, axe: 2, valeur: mauvaise }]].concat();
        refuse(&noeuds, &[poutre], &appui, &pousse, &format!("appui {mauvaise}"));
    }
    // Un indice, un nœud ou un axe hors limites (il y a deux nœuds et six axes).
    refuse(&noeuds, &[Poutre3d { b: 2, ..poutre }], &encastre(0), &pousse, "poutre vers le nœud 2");
    refuse(&noeuds, &[Poutre3d { a: 2, ..poutre }], &encastre(0), &pousse, "poutre depuis le nœud 2");
    for (noeud, axe) in [(2, 0), (1, 6)] {
        let appuis = [encastre(0), tenus(noeud, &[axe])].concat();
        refuse(&noeuds, &[poutre], &appuis, &pousse, &format!("appui {noeud} {axe}"));
        let charge = [Charge { noeud, axe, valeur: 1.0 }];
        refuse(&noeuds, &[poutre], &encastre(0), &charge, &format!("charge {noeud} {axe}"));
    }
    // Une longueur nulle ; un appui répété.
    refuse(&noeuds, &[poutre, Poutre3d { a: 1, b: 1, ..poutre }], &encastre(0), &pousse, "longueur nulle");
    refuse(&noeuds, &[poutre], &[encastre(0), tenus(0, &[2])].concat(), &pousse, "appui répété");
    assert_eq!(refus, 12 + 12 + 2 + 2 + 6 + 1 + 1, "tous les refus ont été essayés");

    // La longueur et la direction, dans les deux sens ; les refus.
    assert_eq!(longueur_et_direction(&noeuds, 0, 1), Ok((3.0, [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0])));
    assert_eq!(longueur_et_direction(&noeuds, 1, 0), Ok((3.0, [-1.0 / 3.0, -2.0 / 3.0, -2.0 / 3.0])));
    for (a, b) in [(0, 2), (2, 0), (1, 1)] {
        assert!(matches!(longueur_et_direction(&noeuds, a, b), Err(ErreurPoutres3d::DonneeInvalide(_))), "{a}-{b}");
    }

    // Les erreurs du dessous se convertissent, sans rien perdre.
    assert_eq!(ErreurPoutres3d::from(ErreurRaideur::Mecanisme), ErreurPoutres3d::Mecanisme);
    assert_eq!(
        ErreurPoutres3d::from(ErreurRaideur::DonneeInvalide("un texte")),
        ErreurPoutres3d::DonneeInvalide("un texte")
    );
    assert_eq!(ErreurPoutres3d::from(ErreurCreuse::Mecanisme), ErreurPoutres3d::Mecanisme);
    assert_eq!(
        ErreurPoutres3d::from(ErreurCreuse::TropGrand { termes_de_l: 7 }),
        ErreurPoutres3d::TropGrand { termes_de_l: 7 }
    );

    // Deux charges au même degré de liberté s'ajoutent : 0,25 + 0,75 = 1.
    let deux = [Charge { noeud: 1, axe: 1, valeur: 0.25 }, Charge { noeud: 1, axe: 1, valeur: 0.75 }];
    for ordre in ORDRES {
        let ensemble = resolu_avec(&noeuds, &[poutre], &encastre(0), &deux, ordre);
        let une = resolu_avec(&noeuds, &[poutre], &encastre(0), &pousse, ordre);
        assert_eq!(ensemble, une, "{ordre:?}");
        assert!(une.deplacements[7] != 0.0, "la poutre fléchit sous la charge");
    }

    // Un réseau sans nœud se résout : une solution vide.
    for ordre in ORDRES {
        let vide = resoudre_avec(&[], &[], &[], &[], ordre, TERMES_MAX).expect("un réseau vide se résout");
        assert!(vide.deplacements.is_empty() && vide.reactions.is_empty() && vide.efforts.is_empty());
        assert_eq!(vide.energie, 0.0);
        let st = vide.statistiques;
        assert_eq!((st.inconnues, st.termes_de_a, st.termes_de_l), (0, 0, 0));
        assert_eq!(st.plus_petit_mode, f64::INFINITY, "sans inconnue libre, rien n'est singulier");
    }
    assert!(resoudre(&[], &[], &[], &[]).is_ok());
}

#[test]
#[cfg_attr(not(feature = "etape-29"), ignore)]
fn le_noyau_ne_connait_ni_le_solveur_creux_ni_les_poutres_en_volume() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lire = |chemin: &str| -> String {
        let texte = std::fs::read_to_string(racine.join(chemin)).unwrap_or_else(|e| panic!("{chemin} : {e}"));
        assert!(texte.lines().next().is_some(), "{chemin} est lu, donc il a des lignes");
        texte
    };

    // Le noyau ne connaît ni `creux` ni `poutres3d`.
    let noyau = [
        "croissance",
        "simulation",
        "substrat",
        "voisinage",
        "colonie3d",
        "substrat3d",
        "systeme",
        "poutres",
        "raideur",
        "main",
    ];
    for nom in noyau {
        let texte = lire(&format!("src/{nom}.rs"));
        for interdit in ["creux", "poutres3d"] {
            assert!(!texte.contains(interdit), "src/{nom}.rs ne doit pas contenir « {interdit} »");
        }
    }
    // Ce qu'on a lu est bien du code du noyau : ses fonctions publiques sont là.
    assert!(lire("src/systeme.rs").contains("pub fn resoudre_avec_imposes"));
    assert!(lire("src/raideur.rs").contains("pub fn ranger_appuis_et_charges"));
    assert!(lire("src/poutres.rs").contains("pub fn matrice_de_raideur"));

    // Les deux modules sont déclarés, sans dépendance Cargo.
    let lib = lire("src/lib.rs");
    assert!(lib.contains("\npub mod creux;\n"), "lib.rs déclare creux");
    assert!(lib.contains("\npub mod poutres3d;\n"), "lib.rs déclare poutres3d");
    assert!(lire("Cargo.toml").contains("[dependencies]\n\n[features]"), "aucune dépendance Cargo");

    // `creux` ne connaît ni les poutres ni la raideur ; ni l'un ni l'autre n'a d'`unsafe`, de fil ni d'horloge.
    let creux = lire("src/creux.rs");
    let poutres_3d = lire("src/poutres3d.rs");
    assert!(creux.contains("pub fn resoudre_avec_imposes"), "src/creux.rs est le solveur creux");
    assert!(poutres_3d.contains("pub fn resoudre_avec"), "src/poutres3d.rs est le calcul des poutres en volume");
    for interdit in ["use crate::poutres", "use crate::raideur"] {
        assert!(!creux.contains(interdit), "src/creux.rs ne doit pas contenir « {interdit} »");
    }
    for (nom, texte) in [("creux", &creux), ("poutres3d", &poutres_3d)] {
        for interdit in ["unsafe {", "unsafe fn", "rayon", "std::thread", "std::time"] {
            assert!(!texte.contains(interdit), "src/{nom}.rs ne doit pas contenir « {interdit} »");
        }
    }
}
