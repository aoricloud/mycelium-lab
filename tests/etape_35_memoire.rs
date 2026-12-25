//! Étape 35, première correction : l'assemblage de la matrice de raideur ne garde pas la liste des 144 termes de chaque
//! poutre. C'est elle, plus lourde que la matrice, qui faisait la mémoire de la page.
//!
//! `l_assemblage_ne_prend_guere_plus_que_la_matrice` compte les octets demandés pendant `matrice_de_raideur`, par un
//! allocateur qui passe la main à celui du système et tient deux nombres : les octets pris en ce moment, et leur plus haut.
//! Le plus haut de l'assemblage reste sous une fois et quart la matrice rendue ; le même compteur voit la liste quand on
//! assemble comme avant : plus de trois fois la matrice.
//!
//! Un seul test dans ce fichier : le compteur est celui de tout le binaire, et un autre test le fausserait. Aucune fonction
//! de `f64`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use mycelium_lab::creux::MatriceCreuse;
use mycelium_lab::poutres3d::{Noeud3d, Poutre3d, longueur_et_direction, matrice_de_la_poutre, matrice_de_raideur};

/// L'allocateur du système, avec deux compteurs d'octets.
struct Compteur;

/// Les octets pris et pas encore rendus.
static PRIS: AtomicUsize = AtomicUsize::new(0);
/// Le plus haut de [`PRIS`] depuis la dernière remise à niveau.
static PLUS_HAUT: AtomicUsize = AtomicUsize::new(0);

// SAFETY : chaque appel passe tel quel à l'allocateur du système, qui respecte le contrat ; les compteurs n'y touchent pas.
unsafe impl GlobalAlloc for Compteur {
    unsafe fn alloc(&self, forme: Layout) -> *mut u8 {
        let pris = PRIS.fetch_add(forme.size(), Ordering::SeqCst) + forme.size();
        PLUS_HAUT.fetch_max(pris, Ordering::SeqCst);
        // SAFETY : la forme est celle que l'appelant garantit.
        unsafe { System.alloc(forme) }
    }

    unsafe fn dealloc(&self, adresse: *mut u8, forme: Layout) {
        PRIS.fetch_sub(forme.size(), Ordering::SeqCst);
        // SAFETY : l'adresse et la forme viennent de `alloc`, qui les a prises au système.
        unsafe { System.dealloc(adresse, forme) }
    }
}

#[global_allocator]
static ALLOCATEUR: Compteur = Compteur;

/// Joue `calcul` et rend son résultat avec les octets de plus qu'il a pris, à son plus haut.
fn mesurer<T>(calcul: impl FnOnce() -> T) -> (T, usize) {
    let avant = PRIS.load(Ordering::SeqCst);
    PLUS_HAUT.store(avant, Ordering::SeqCst);
    let resultat = calcul();
    (resultat, PLUS_HAUT.load(Ordering::SeqCst) - avant)
}

/// Un arbre de nœuds au quart de case près, comme une colonie : chaque nœud tient à l'un des trois d'avant.
fn arbre(n: usize) -> (Vec<Noeud3d>, Vec<Poutre3d>) {
    let noeuds: Vec<Noeud3d> = (0..n)
        .map(|i| Noeud3d { x: (i % 97) as f64 * 0.25, y: (i / 97 % 89) as f64 * 0.25, z: (i / 8633) as f64 * 0.25 })
        .collect();
    let poutres = (1..n)
        .map(|b| Poutre3d { a: b - 1 - (b * 7 % 3).min(b - 1), b, ea: 22.9, ei: 18.3 / 49.0, gj: 18.3 / 49.0 / 1.3 })
        .collect();
    (noeuds, poutres)
}

/// L'assemblage d'avant : la liste des 144 termes de chaque poutre, donnée à `depuis_termes`.
fn par_la_liste(noeuds: &[Noeud3d], poutres: &[Poutre3d]) -> MatriceCreuse {
    let mut termes = Vec::with_capacity(144 * poutres.len());
    for p in poutres {
        let (longueur, e) = longueur_et_direction(noeuds, p.a, p.b).expect("une poutre valide");
        let k = matrice_de_la_poutre(e, longueur, p.ea, p.ei, p.gj);
        for (i, ligne) in k.iter().enumerate() {
            for (j, &v) in ligne.iter().enumerate() {
                let ddl = |rang: usize| 6 * if rang < 6 { p.a } else { p.b } + rang % 6;
                termes.push((ddl(i), ddl(j), v));
            }
        }
    }
    let n = 6 * noeuds.len();
    MatriceCreuse::depuis_termes(n, &termes).avec_noeuds((0..n).map(|ddl| ddl / 6).collect())
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
fn l_assemblage_ne_prend_guere_plus_que_la_matrice() {
    let (noeuds, poutres) = arbre(20_000);
    let (matrice, plus_haut) = mesurer(|| matrice_de_raideur(&noeuds, &poutres).expect("l'arbre s'assemble"));
    // Ce que la matrice garde : une colonne et une valeur par terme, un début de ligne et un nœud par inconnue.
    let n = 6 * noeuds.len();
    assert_eq!(
        (matrice.n(), matrice.termes()),
        (n, 36 * (noeuds.len() + 2 * poutres.len())),
        "la taille de la matrice"
    );
    let mot = size_of::<usize>();
    let gardes = matrice.termes() * (mot + size_of::<f64>()) + (2 * n + 1) * mot;
    assert!(plus_haut >= gardes, "le compteur ne voit pas la matrice : {plus_haut} octets pour {gardes}");
    assert!(4 * plus_haut <= 5 * gardes, "l'assemblage monte à {plus_haut} octets pour une matrice de {gardes}");

    // Le compteur voit la liste quand elle est là, et les deux assemblages rendent la même matrice.
    let (ancienne, avec_la_liste) = mesurer(|| par_la_liste(&noeuds, &poutres));
    assert!(avec_la_liste >= 3 * gardes, "avec la liste, {avec_la_liste} octets pour une matrice de {gardes}");
    assert!(matrice == ancienne, "les deux assemblages rendent la même matrice");
}
