//! Outils des tests des étapes 37 et 38 : des solides faits à la main, leurs fichiers STL, et la règle de la découpe refaite
//! autrement (`#[path = "etape_37/solides.rs"] mod solides;`).
//!
//! Les solides ont des sommets **entiers**. Dans les tests qui recomptent les cases, leur boîte va de 0 à 32 768 sur son plus
//! grand côté : l'échelle de la pose
//! vaut alors 1, un sommet est sa place sur la grille, et tout se refait ici en entiers.
#![allow(dead_code)]

use mycelium_lab::objet3d::{SEUIL, Triangle};

/// Un sommet entier.
pub type P = [i64; 3];
/// Un triangle entier.
pub type T = [P; 3];

/// Le côté de la boîte, en pas de la grille : 32 cases de 1 024 pas.
pub const COTE_GRILLE: i64 = 32_768;

/// Les douze triangles d'un pavé, tournés vers le dehors.
pub fn pave(bas: P, haut: P) -> Vec<T> {
    let s = |i: usize| std::array::from_fn(|k| if i >> k & 1 == 0 { bas[k] } else { haut[k] });
    [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]]
        .iter()
        .flat_map(|&[a, b, c, d]| [[s(a), s(b), s(c)], [s(a), s(c), s(d)]])
        .collect()
}

/// Six fois le volume signé du tétraèdre `(a, b, c, d)`.
pub fn volume([a, b, c, d]: [P; 4]) -> i64 {
    let v = |p: P| [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let (u, v, w) = (v(b), v(c), v(d));
    u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0]) + u[2] * (v[0] * w[1] - v[1] * w[0])
}

/// Les quatre triangles d'un tétraèdre, tournés vers le dehors, quel que soit l'ordre de ses sommets.
pub fn tetraedre([a, b, c, d]: [P; 4]) -> Vec<T> {
    let (b, c) = if volume([a, b, c, d]) > 0 { (b, c) } else { (c, b) };
    vec![[a, c, b], [a, b, d], [b, c, d], [a, d, c]]
}

/// Vrai si `q` est strictement dans le tétraèdre, faux s'il est strictement dehors ; `None` s'il est sur le plan d'une face.
pub fn dans_le_tetraedre(t: [P; 4], q: P) -> Option<bool> {
    let entier = volume(t);
    let parts: [i64; 4] = std::array::from_fn(|i| {
        let mut autre = t;
        autre[i] = q;
        volume(autre)
    });
    if parts.contains(&0) { None } else { Some(parts.iter().all(|p| p.signum() == entier.signum())) }
}

/// Les mêmes triangles, vus de l'autre côté.
pub fn retourner(triangles: &[T]) -> Vec<T> {
    triangles.iter().map(|&[a, b, c]| [a, c, b]).collect()
}

/// Les triangles du moteur.
pub fn en_f32(triangles: &[T]) -> Vec<Triangle> {
    triangles.iter().map(|t| t.map(|p| p.map(|v| v as f32))).collect()
}

/// Les octets d'un STL binaire, l'en-tête donné, les normales nulles.
pub fn binaire(entete: &[u8], triangles: &[Triangle]) -> Vec<u8> {
    let mut octets = entete.to_vec();
    octets.resize(80, b' ');
    octets.extend((triangles.len() as u32).to_le_bytes());
    for t in triangles {
        octets.extend([0; 12]);
        octets.extend(t.iter().flatten().flat_map(|v| v.to_le_bytes()));
        octets.extend([0; 2]);
    }
    octets
}

/// Le texte d'un STL d'un seul solide.
pub fn texte(nom: &str, triangles: &[Triangle]) -> String {
    let mut ecrit = format!("solid {nom}\n");
    for t in triangles {
        ecrit += "  facet normal 0 0 0\n    outer loop\n";
        for [x, y, z] in t {
            ecrit += &format!("      vertex {x:e} {y:e} {z:e}\n");
        }
        ecrit += "    endloop\n  endfacet\n";
    }
    ecrit + &format!("endsolid {nom}\n")
}

/// Les cases d'une boîte de `boite` cases, d'après `dedans`, qui dit si un point est dans le solide : une case est prise si
/// [`SEUIL`] de ses 512 points d'essai y sont.
pub fn cases_de(boite: [usize; 3], dedans: impl Fn(P) -> bool) -> Vec<bool> {
    let mut cases = Vec::new();
    for z in 0..boite[2] {
        for y in 0..boite[1] {
            for x in 0..boite[0] {
                let essais = (0..512).filter(|n| {
                    let place = |case: usize, rang: usize| (case * 1024 + rang * 128 + 64) as i64;
                    dedans([place(x, n % 8), place(y, n / 8 % 8), place(z, n / 64)])
                });
                cases.push(essais.count() >= SEUIL);
            }
        }
    }
    cases
}
