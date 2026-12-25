//! Étape 35, première correction : la matrice de raideur s'assemble bloc par bloc, chaque terme à sa place, sans garder la
//! liste des 144 termes de chaque poutre. Mêmes additions, dans le même ordre : mêmes bits.
//!
//! 1. `les_blocs_donnent_la_matrice_de_la_liste_au_bit_pres` : `MatriceCreuse::depuis_blocs` contre
//!    `MatriceCreuse::depuis_termes` sur la liste des mêmes ajouts, et contre une matrice pleine remplie dans le même
//!    ordre, sur 400 motifs au hasard (des blocs de 1, 2, 3 et 6 de côté, des nœuds sans bloc, des motifs qui ne sont pas
//!    symétriques) ; les ajouts sont mélangés, et leurs valeurs choisies pour qu'une somme faite dans un autre ordre ait
//!    d'autres bits ;
//! 2. `la_matrice_d_un_reseau_est_celle_de_sa_liste_de_144_termes_par_poutre` : `matrice_de_raideur` contre
//!    l'assemblage d'avant, refait ici : des réseaux au hasard et celui d'une colonie, ponts compris ;
//! 3. `un_ajout_dans_un_bloc_absent_panique`, `un_ajout_sous_un_bloc_panique` et `un_ajout_a_cote_d_un_bloc_panique` : les
//!    trois refus du contrat.
//!
//! La mémoire, qui est la raison de la correction, est mesurée à part, dans `etape_35_memoire.rs`. Parmi les fonctions de
//! `f64`, seulement `to_bits`.

#[path = "etape_13/outils.rs"]
mod outils;

#[path = "etape_29/donnees.rs"]
mod donnees;

use std::path::Path;

use donnees::reseau3d;
use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::creux::MatriceCreuse;
use mycelium_lab::ecrasement::{HYPHE, Plaques, contacts, extraire};
use mycelium_lab::poutres3d::{Noeud3d, Poutre3d, longueur_et_direction, matrice_de_la_poutre, matrice_de_raideur};
use outils::Hasard;

/// Un ajout : le bloc `(a, b)`, la place `(i, j)` dans le bloc, la valeur.
type Ajout = (usize, usize, usize, usize, f64);

/// Compare deux matrices creuses terme rangé par terme rangé : la taille, les places de chaque ligne, les bits de chaque
/// valeur ; puis l'égalité de la structure entière, où compte aussi le nœud de chaque inconnue.
fn comparer(obtenue: &MatriceCreuse, attendue: &MatriceCreuse, cas: &str) {
    assert_eq!(obtenue.n(), attendue.n(), "{cas} : le nombre de lignes");
    assert_eq!(obtenue.termes(), attendue.termes(), "{cas} : le nombre de termes rangés");
    for i in 0..attendue.n() {
        let ((colonnes, valeurs), (places, nombres)) = (obtenue.ligne(i), attendue.ligne(i));
        assert_eq!(colonnes, places, "{cas} : les colonnes de la ligne {i}");
        for ((valeur, nombre), j) in valeurs.iter().zip(nombres).zip(colonnes) {
            assert_eq!(valeur.to_bits(), nombre.to_bits(), "{cas} : le terme ({i}, {j}), {valeur} contre {nombre}");
        }
    }
    assert_eq!(obtenue, attendue, "{cas} : la structure entière, les nœuds des inconnues compris");
}

/// Une valeur dont l'ordre des additions change l'arrondi : très grande, petite, ou un zéro signé.
fn valeur(h: &mut Hasard) -> f64 {
    match h.jusqu_a(8) {
        0 => 1e16,
        1 => -1e16,
        2 => -0.0,
        3 => 0.0,
        _ => h.pm(),
    }
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
fn les_blocs_donnent_la_matrice_de_la_liste_au_bit_pres() {
    let mut h = Hasard(3501);
    let (mut termes_en_tout, mut noeuds_sans_bloc, mut sommes_sensibles) = (0usize, 0usize, 0usize);
    for essai in 0..400 {
        let cote = [1usize, 2, 3, 6][essai % 4];
        let noeuds = h.jusqu_a(9);
        // Le motif : pour chaque nœud, des voisins au hasard, dans l'ordre croissant ; rien ne le veut symétrique.
        let voisins: Vec<Vec<usize>> =
            (0..noeuds).map(|_| (0..noeuds).filter(|_| h.jusqu_a(3) == 0).collect()).collect();
        noeuds_sans_bloc += voisins.iter().filter(|liste| liste.is_empty()).count();
        // Chaque place de chaque bloc rangé reçoit un ajout au moins, de un à trois en moyenne ; puis tout est mélangé.
        let mut ajouts: Vec<Ajout> = Vec::new();
        for (a, liste) in voisins.iter().enumerate() {
            for &b in liste {
                for i in 0..cote {
                    for j in 0..cote {
                        for _ in 0..1 + h.jusqu_a(4) {
                            ajouts.push((a, b, i, j, valeur(&mut h)));
                        }
                    }
                }
            }
        }
        for i in (1..ajouts.len()).rev() {
            ajouts.swap(i, h.jusqu_a(i + 1));
        }

        let n = cote * noeuds;
        let cas = format!("essai {essai}, {noeuds} nœuds, blocs de {cote}");
        let obtenue = MatriceCreuse::depuis_blocs(cote, &voisins, |ajouter| {
            for &(a, b, i, j, v) in &ajouts {
                ajouter(a, b, i, j, v);
            }
        });
        let liste: Vec<(usize, usize, f64)> =
            ajouts.iter().map(|&(a, b, i, j, v)| (cote * a + i, cote * b + j, v)).collect();
        let noeud_de: Vec<usize> = (0..n).map(|inconnue| inconnue / cote).collect();
        comparer(&obtenue, &MatriceCreuse::depuis_termes(n, &liste).avec_noeuds(noeud_de), &cas);

        // Un second témoin, sans `depuis_termes` : une matrice pleine remplie dans le même ordre.
        let mut pleine = vec![0.0; n * n];
        for &(i, j, v) in &liste {
            pleine[i * n + j] += v;
        }
        let mut a_l_envers = vec![0.0; n * n];
        for &(i, j, v) in liste.iter().rev() {
            a_l_envers[i * n + j] += v;
        }
        let mut ranges = 0;
        for i in 0..n {
            let (colonnes, valeurs) = obtenue.ligne(i);
            for (&j, v) in colonnes.iter().zip(valeurs) {
                assert_eq!(v.to_bits(), pleine[i * n + j].to_bits(), "{cas} : ({i}, {j}) contre la matrice pleine");
                sommes_sensibles += usize::from(v.to_bits() != a_l_envers[i * n + j].to_bits());
                ranges += 1;
            }
        }
        assert_eq!(ranges, cote * cote * voisins.iter().map(Vec::len).sum::<usize>(), "{cas} : tout bloc est entier");
        termes_en_tout += ranges;
    }
    // Les données voient ce qu'elles doivent voir : des nœuds sans bloc, et des sommes que l'ordre change.
    assert!(termes_en_tout > 20_000, "{termes_en_tout} termes comparés");
    assert!(noeuds_sans_bloc > 50, "{noeuds_sans_bloc} nœuds sans bloc");
    assert!(sommes_sensibles > 1_000, "{sommes_sensibles} sommes changent de bits quand les ajouts vont à l'envers");
}

/// La matrice de raideur d'un réseau comme l'étape 29 l'assemblait : la liste des 144 termes de chaque poutre, poutre après
/// poutre, donnée à `depuis_termes`, et les six inconnues de chaque nœud rattachées à lui.
fn matrice_de_la_liste(noeuds: &[Noeud3d], poutres: &[Poutre3d]) -> MatriceCreuse {
    let mut termes = Vec::with_capacity(144 * poutres.len());
    for p in poutres {
        let (longueur, e) = longueur_et_direction(noeuds, p.a, p.b).expect("une poutre valide");
        let k = matrice_de_la_poutre(e, longueur, p.ea, p.ei, p.gj);
        let ddl: Vec<usize> = (0..12).map(|i| if i < 6 { 6 * p.a + i } else { 6 * p.b + i - 6 }).collect();
        for i in 0..12 {
            for j in 0..12 {
                termes.push((ddl[i], ddl[j], k[i][j]));
            }
        }
    }
    let n = 6 * noeuds.len();
    MatriceCreuse::depuis_termes(n, &termes).avec_noeuds((0..n).map(|ddl| ddl / 6).collect())
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
fn la_matrice_d_un_reseau_est_celle_de_sa_liste_de_144_termes_par_poutre() {
    let mut h = Hasard(3502);
    let mut poutres_en_tout = 0;
    for essai in 0..60 {
        let (mut noeuds, mut poutres) = reseau3d(&mut h, 6);
        // Un nœud sans poutre, au milieu de la liste, et une poutre en double dans l'autre sens.
        noeuds.push(Noeud3d { x: 9.0, y: 9.0, z: 9.0 });
        let doublee = poutres[h.jusqu_a(poutres.len())];
        poutres.push(Poutre3d { a: doublee.b, b: doublee.a, ..doublee });
        poutres_en_tout += poutres.len();
        let obtenue = matrice_de_raideur(&noeuds, &poutres).expect("un réseau valide");
        comparer(&obtenue, &matrice_de_la_liste(&noeuds, &poutres), &format!("réseau {essai}"));
        assert_eq!(obtenue.ligne(6 * (noeuds.len() - 1)).0.len(), 0, "réseau {essai} : le nœud sans poutre");
    }
    assert!(poutres_en_tout > 300, "{poutres_en_tout} poutres au hasard");

    // Le réseau entier d'une colonie qui s'anastomose : des milliers de poutres, et des ponts qui ferment des boucles.
    let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios/colonie-anastomose.txt");
    let texte = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
    let scenario = lire_scenario_colonie3d(&texte).expect("la scène de l'anastomose se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, 1).expect("la colonie se construit");
    colonie.avancer_n(colonie.duree());
    let plaques = Plaques { profondeur: scenario.profondeur, epaisseur: 1 };
    let reseau = extraire(colonie.segments(), &contacts(&colonie), HYPHE, plaques).expect("le réseau s'extrait");
    assert!(reseau.poutres.len() > 12_000 && reseau.ponts() > 50, "le réseau d'une vraie colonie, avec ses ponts");
    let obtenue = matrice_de_raideur(&reseau.noeuds, &reseau.poutres).expect("le réseau s'assemble");
    comparer(&obtenue, &matrice_de_la_liste(&reseau.noeuds, &reseau.poutres), "la colonie de l'anastomose");
}

/// Deux nœuds et des blocs de 2 × 2 : le nœud 0 a son bloc et celui du nœud 1, le nœud 1 n'a que le sien.
fn deux_noeuds(ajout: Ajout) -> MatriceCreuse {
    let (a, b, i, j, v) = ajout;
    MatriceCreuse::depuis_blocs(2, &[vec![0, 1], vec![1]], |ajouter| ajouter(a, b, i, j, v))
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
#[should_panic(expected = "le bloc (1, 0) est hors du motif")]
fn un_ajout_dans_un_bloc_absent_panique() {
    deux_noeuds((1, 0, 0, 0, 1.0));
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
#[should_panic(expected = "le terme (2, 0) d'un bloc de 2 × 2 est hors du motif")]
fn un_ajout_sous_un_bloc_panique() {
    deux_noeuds((0, 0, 2, 0, 1.0));
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
#[should_panic(expected = "le terme (0, 2) d'un bloc de 2 × 2 est hors du motif")]
fn un_ajout_a_cote_d_un_bloc_panique() {
    // Sans ce refus, la valeur irait dans le bloc voisin, à la place (0, 0) du bloc (0, 1).
    deux_noeuds((0, 0, 0, 2, 1.0));
}
