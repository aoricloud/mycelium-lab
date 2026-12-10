//! Étape 30 (M4) : des colonies en volume faites à la main. L'extraction (nœuds, coupes, ponts, poutres fondues, plaques
//! héritées), l'essai entre deux plaques et la raideur exacte de dix dessins, la torsion, les plaques et leurs refus, les
//! unités du banc. Parmi les fonctions de `f64`, seulement `+ - * /`, `sqrt`, `abs` et `max`.

use mycelium_lab::colonie3d::{Colonie3d, Segment3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{
    CASE_EN_MICROMETRES, COURT, Contact, ErreurReseau3d, HYPHE, Hyphe3d, Origine, Plaque, Plaques, Poussee3d, Reseau3d,
    contacts, elaguer, en_newtons_par_metre, extraire, extraire_avec, pousser,
};

/// La plus grande erreur relative mesurée est de 7,0e-15 : une marge de 14. Les bits sont les mêmes sur toutes les
/// machines, la marge ne sert qu'à une réécriture.
const TOLERANCE: f64 = 1e-13;

/// `EA = 5`, `EI = 3` et `GJ = 2` partout, pour les dessins à la main.
const H: Hyphe3d = Hyphe3d { ea: 5.0, ei: 3.0, gj: 2.0 };

/// 1/512 de case : un écart exact en `f64`, bien plus petit que `COURT`.
const F: f64 = 1.0 / 512.0;

/// La raideur de la fonte d'un bout de 1/512 de case : une hyphe droite de longueur `3,5 − F`, soit `EA / (3,5 − F)`.
const FONDUE: f64 = 2560.0 / 1791.0;

/// Une hyphe : la ligne brisée de ses points `(x, y, z)`.
type Ligne = &'static [(f64, f64, f64)];

/// Les segments d'une liste d'hyphes : l'apex est le rang de l'hyphe, le temps est 1, et chaque segment va d'un point au
/// suivant.
fn hyphes(liste: &[&[(f64, f64, f64)]]) -> Vec<Segment3d> {
    let mut tous = Vec::new();
    for (apex, ligne) in liste.iter().enumerate() {
        for p in ligne.windows(2) {
            tous.push(Segment3d {
                apex: apex as u32,
                temps: 1,
                x0: p[0].0,
                y0: p[0].1,
                z0: p[0].2,
                x1: p[1].0,
                y1: p[1].1,
                z1: p[1].2,
            });
        }
    }
    tous
}

/// Les deux plaques d'une couche chacune.
fn plaques(profondeur: u32) -> Plaques {
    Plaques { profondeur, epaisseur: 1 }
}

/// Les contacts d'une table `(pointe, cible)`.
fn contacts_de(table: &[(usize, usize)]) -> Vec<Contact> {
    table.iter().map(|&(pointe, cible)| Contact { pointe, cible }).collect()
}

/// Le réseau entier, l'élagué et la poussée de `delta = 1`.
fn essai(
    segments: &[Segment3d],
    contacts: &[(usize, usize)],
    profondeur: u32,
    h: Hyphe3d,
) -> (Reseau3d, Reseau3d, Poussee3d) {
    let entier = extraire(segments, &contacts_de(contacts), h, plaques(profondeur)).expect("le réseau s'extrait");
    let elague = elaguer(&entier).expect("le réseau s'élague");
    let poussee = pousser(&elague, 1.0).expect("le réseau se pousse");
    (entier, elague, poussee)
}

/// `|calcule / exact − 1|`, ou `|calcule|` si `exact` est zéro.
fn ecart_relatif(calcule: f64, exact: f64) -> f64 {
    if exact == 0.0 { calcule.abs() } else { (calcule / exact - 1.0).abs() }
}

/// La colonie de `scenarios/colonie-piece.txt` à cette graine, avancée de `pas`.
fn piece(graine: u64, pas: u32) -> Colonie3d {
    let chemin = concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios/colonie-piece.txt");
    let texte = std::fs::read_to_string(chemin).expect("le scénario de la pièce se lit");
    let scenario = lire_scenario_colonie3d(&texte).expect("le scénario de la pièce est valide");
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie se construit");
    colonie.avancer_n(pas);
    colonie
}

/// Le réseau entier d'une colonie simulée : ses ponts ou non, la fonte de `court`.
fn reseau_de(c: &Colonie3d, ponts: bool, court: f64) -> Reseau3d {
    let liste = if ponts { contacts(c) } else { Vec::new() };
    extraire_avec(c.segments(), &liste, HYPHE, plaques(c.scenario().profondeur), court)
        .expect("le réseau de la colonie s'extrait")
}

/// Vrai si le calcul est refusé comme une donnée invalide.
fn invalide<T>(r: &Result<T, ErreurReseau3d>) -> bool {
    matches!(r, Err(ErreurReseau3d::DonneeInvalide(_)))
}

/// Les bouts `(a, b)` des poutres.
fn bouts(r: &Reseau3d) -> Vec<(usize, usize)> {
    r.poutres.iter().map(|p| (p.a, p.b)).collect()
}

/// Les cotes `z` des nœuds, dans l'ordre.
fn cotes(r: &Reseau3d) -> Vec<f64> {
    r.noeuds.iter().map(|n| n.z).collect()
}

/// Un dessin à la main : ses hyphes (points `(x, y, z)`, des multiples de 1/4 ou de `F`), ses contacts `(pointe, cible)`
/// (des rangs de segments), la profondeur de la boîte, et ce que le dessin doit rendre (comptés sur le dessin) : les
/// comptes `(nœuds, poutres)` du réseau entier et de l'élagué, le nombre de ponts, `K` et `K` sans les contacts en
/// fractions `(numérateur, dénominateur)` calculées à part, avec `EA = 5`, `EI = 3` et `GJ = 2`.
struct Cas {
    nom: &'static str,
    hyphes: &'static [Ligne],
    contacts: &'static [(usize, usize)],
    profondeur: u32,
    entier: (usize, usize),
    elague: (usize, usize),
    ponts: usize,
    k: (f64, f64),
    sans: (f64, f64),
}

#[rustfmt::skip]
const COLONIES: [Cas; 10] = [
    // Une hyphe droite en quatre segments inégaux, du plancher au plafond : K = EA/L = 5/4.
    Cas { nom: "verticale en quatre segments", hyphes: &[&[(2.0, 2.0, 0.5), (2.0, 2.0, 1.25), (2.0, 2.0, 2.0), (2.0, 2.0, 3.75), (2.0, 2.0, 4.5)]],
        contacts: &[], profondeur: 5, entier: (5, 4), elague: (5, 4), ponts: 0, k: (5.0, 4.0), sans: (5.0, 4.0) },
    // Une poutre inclinée, deux segments, encastrée aux deux plaques.
    Cas { nom: "inclinée encastrée", hyphes: &[&[(1.0, 1.0, 0.5), (2.0, 2.5, 3.5), (3.0, 4.0, 6.5)]],
        contacts: &[], profondeur: 7, entier: (3, 2), elague: (3, 2), ponts: 0, k: (9288.0, 16807.0), sans: (9288.0, 16807.0) },
    // Deux hyphes qui vont d'une plaque à l'autre : leurs raideurs s'ajoutent.
    Cas { nom: "deux en parallèle", hyphes: &[&[(2.0, 2.0, 0.5), (2.0, 2.0, 4.5)], &[(5.0, 1.0, 0.5), (6.0, 3.0, 2.5), (7.0, 5.0, 4.5)]],
        contacts: &[], profondeur: 5, entier: (5, 3), elague: (5, 3), ponts: 0, k: (185.0, 108.0), sans: (185.0, 108.0) },
    // Un coude : deux poutres en série, la seconde tournée de 90°.
    Cas { nom: "deux en série par un coude", hyphes: &[&[(1.0, 1.0, 0.5), (1.0, 4.0, 4.5), (1.0, 4.0, 6.5)]],
        contacts: &[], profondeur: 7, entier: (3, 2), elague: (3, 2), ponts: 0, k: (223340.0, 401541.0), sans: (223340.0, 401541.0) },
    // Une manivelle : quatre poutres dans trois directions, la torsion y compte.
    Cas { nom: "manivelle", hyphes: &[&[(1.0, 1.0, 4.5), (1.0, 1.0, 2.5), (4.0, 1.0, 2.5), (4.0, 5.0, 2.5), (4.0, 5.0, 0.5)]],
        contacts: &[], profondeur: 5, entier: (5, 4), elague: (5, 4), ponts: 0, k: (126828222300.0, 2000051806547.0), sans: (126828222300.0, 2000051806547.0) },
    // Une boucle : la troisième hyphe s'arrête au-delà du bout du segment visé, le pont va à ce bout.
    Cas { nom: "pont qui ferme une boucle",
        hyphes: &[&[(2.0, 2.0, 0.5), (2.0, 2.0, 4.5)], &[(2.0, 2.0, 0.5), (4.0, 2.0, 0.5), (4.0, 2.0, 2.5)], &[(2.0, 2.0, 4.5), (4.0, 2.0, 4.5), (4.0, 2.0, 2.75)]],
        contacts: &[(4, 2)], profondeur: 5, entier: (6, 6), elague: (6, 6), ponts: 1, k: (5.0, 2.0), sans: (5.0, 4.0) },
    // Une hyphe qui ne touche que le plancher : elle ne traverse pas, et l'élagage ne laisse que son nœud de plaque.
    Cas { nom: "ne traverse pas", hyphes: &[&[(2.0, 2.0, 0.5), (2.0, 2.0, 2.0), (2.0, 2.0, 3.5)]],
        contacts: &[], profondeur: 5, entier: (3, 2), elague: (1, 0), ponts: 0, k: (0.0, 1.0), sans: (0.0, 1.0) },
    // La poutre inclinée et une branche pendante : l'élagage la retire, K ne change pas.
    Cas { nom: "branche pendante",
        hyphes: &[&[(1.0, 1.0, 0.5), (2.0, 2.5, 3.5), (3.0, 4.0, 6.5)], &[(2.0, 2.5, 3.5), (3.0, 2.5, 3.5), (3.0, 3.25, 4.5)]],
        contacts: &[], profondeur: 7, entier: (5, 4), elague: (3, 2), ponts: 0, k: (9288.0, 16807.0), sans: (9288.0, 16807.0) },
    // Un segment de 2F dans une ligne droite est fondu : K = EA/L comme sans lui.
    Cas { nom: "fonte dans une ligne droite", hyphes: &[&[(2.0, 2.0, 0.5), (2.0, 2.0, 2.0), (2.0, 2.0, 2.0 + 2.0 * F), (2.0, 2.0, 4.5)]],
        contacts: &[], profondeur: 5, entier: (3, 2), elague: (3, 2), ponts: 0, k: (5.0, 4.0), sans: (5.0, 4.0) },
    // Un pont qui porte : la seconde hyphe s'arrête à mi-hauteur de la première, le pont fléchit.
    Cas { nom: "pont qui porte", hyphes: &[&[(2.0, 2.0, 0.5), (2.0, 2.0, 4.5)], &[(2.0, 2.0, 4.5), (3.0, 2.0, 4.5), (3.0, 2.0, 2.5)]],
        contacts: &[(2, 0)], profondeur: 5, entier: (5, 5), elague: (5, 5), ponts: 1, k: (7855.0, 4898.0), sans: (5.0, 4.0) },
];

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn les_colonies_a_la_main_ont_le_reseau_et_la_raideur_exacte() {
    assert_eq!(COLONIES.len(), 10);
    for c in &COLONIES {
        let segments = hyphes(c.hyphes);
        assert!(!segments.is_empty(), "{} : aucun segment", c.nom);
        let (entier, elague, poussee) = essai(&segments, c.contacts, c.profondeur, H);
        assert_eq!((entier.noeuds.len(), entier.poutres.len()), c.entier, "{} : le réseau entier", c.nom);
        assert_eq!((elague.noeuds.len(), elague.poutres.len()), c.elague, "{} : le réseau élagué", c.nom);
        assert_eq!(entier.ponts(), c.ponts, "{} : les ponts", c.nom);
        // K avec les contacts.
        let exact = c.k.0 / c.k.1;
        let ecart = ecart_relatif(poussee.raideur, exact);
        assert!(ecart < TOLERANCE, "{} : K = {} et non {exact} (écart {ecart})", c.nom, poussee.raideur);
        if exact == 0.0 {
            assert!(poussee.solution.is_none(), "{} : une solution pour une colonie qui ne traverse pas", c.nom);
            assert_eq!((poussee.raideur, poussee.energie), (0.0, 0.0), "{}", c.nom);
        } else {
            let ecart = ecart_relatif(poussee.energie, 0.5 * poussee.raideur);
            assert!(ecart < 1e-12, "{} : l'énergie {} n'est pas ½ K (écart {ecart})", c.nom, poussee.energie);
        }
        // K sans les contacts.
        let (_, _, sans) = essai(&segments, &[], c.profondeur, H);
        let exact = c.sans.0 / c.sans.1;
        let ecart = ecart_relatif(sans.raideur, exact);
        assert!(ecart < TOLERANCE, "{} sans contacts : K = {} et non {exact} (écart {ecart})", c.nom, sans.raideur);
    }
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_torsion_compte_dans_la_manivelle_et_pas_ailleurs() {
    let manivelle = hyphes(COLONIES[4].hyphes);
    let cas = [
        (3.0, (13443611940.0, 190595046787.0)),
        (30.0 / 13.0, (11899026406260.0, 180736667811253.0)),
        (2.0, (126828222300.0, 2000051806547.0)),
        (6.0, (1399337460.0, 16733337253.0)),
    ];
    assert_eq!(cas.len(), 4);
    for (gj, (numerateur, denominateur)) in cas {
        let (_, _, poussee) = essai(&manivelle, &[], 5, Hyphe3d { gj, ..H });
        let exact = numerateur / denominateur;
        let ecart = ecart_relatif(poussee.raideur, exact);
        assert!(ecart < TOLERANCE, "gj = {gj} : K = {} et non {exact} (écart {ecart})", poussee.raideur);
    }
    // La verticale, l'inclinée et le coude ne tordent rien : leur raideur ne dépend pas de `GJ`.
    for i in [0, 3, 1] {
        let segments = hyphes(COLONIES[i].hyphes);
        let profondeur = COLONIES[i].profondeur;
        let (_, _, mou) = essai(&segments, &[], profondeur, Hyphe3d { gj: 1e-3, ..H });
        let (_, _, raide) = essai(&segments, &[], profondeur, Hyphe3d { gj: 1e3, ..H });
        assert!(mou.raideur > 0.0, "{} : K = {}", COLONIES[i].nom, mou.raideur);
        let ecart = ecart_relatif(mou.raideur, raide.raideur);
        assert!(
            ecart < 1e-12,
            "{} : K à gj = 1e-3 : {}, à gj = 1e3 : {} (écart {ecart})",
            COLONIES[i].nom,
            mou.raideur,
            raide.raideur
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_fonte_au_plafond_garde_la_plaque_du_noeud_fondu() {
    // Le nœud à 4 − F est dans la couche 3 (libre), celui à 4 + F dans la couche 4 (la plaque du haut) : la poutre de 2F est
    // fondue, le nœud qui reste est celui de 4 − F, qui hérite de la plaque du haut.
    let segments = hyphes(&[&[(2.0, 2.0, 0.5), (2.0, 2.0, 2.0), (2.0, 2.0, 4.0 - F), (2.0, 2.0, 4.0 + F)]]);
    let (entier, _, poussee) = essai(&segments, &[], 5, H);
    assert_eq!(entier.noeuds.len(), 3);
    assert_eq!(entier.noeuds[2].z, 4.0 - F);
    assert_eq!(entier.plaques, [Plaque::Bas, Plaque::Aucune, Plaque::Haut]);
    let ecart = ecart_relatif(poussee.raideur, 2560.0 / 1791.0);
    assert!(ecart < TOLERANCE, "K = {} (écart {ecart})", poussee.raideur);
    assert_eq!(poussee.pousses, 1);
    // Les plaques relues sur la position des nœuds : le nœud fondu est dans la couche 3, aucun nœud n'est dans la plaque du
    // haut, la colonie ne traverse pas.
    let mut relu = entier.clone();
    relu.plaques = relu.noeuds.iter().map(|n| plaques(5).plaque(n.z)).collect();
    assert_eq!(relu.plaques, [Plaque::Bas, Plaque::Aucune, Plaque::Aucune]);
    let relue = pousser(&relu, 1.0).expect("le réseau se pousse");
    assert_eq!(relue.raideur, 0.0);
    assert_eq!((relue.tenus, relue.pousses), (1, 0));
    // Sans fonte, la poutre de 2F reste (une poutre de 1/256 de case) : le nœud à 4 + F porte la plaque du haut.
    let sans_fonte = extraire_avec(&segments, &[], H, plaques(5), 0.0).expect("le réseau s'extrait");
    assert_eq!(sans_fonte.noeuds.len(), 4);
    assert_eq!(sans_fonte.plaques, [Plaque::Bas, Plaque::Aucune, Plaque::Aucune, Plaque::Haut]);
    let poussee = pousser(&sans_fonte, 1.0).expect("le réseau se pousse");
    let ecart = ecart_relatif(poussee.raideur, 2560.0 / 1793.0);
    assert!(ecart < 1e-9, "K = {} (écart {ecart})", poussee.raideur);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_fonte_au_plancher_et_la_pointe_d_un_pont_donnent_aussi_leur_plaque() {
    // Au plancher : le nœud à 1 + F est dans la couche 1 (libre), celui à 1 − F dans la couche 0 (la plaque du bas) : le
    // plus récent (1 − F) fond dans le plus ancien (1 + F), qui hérite de la plaque du bas.
    let segments = hyphes(&[&[(2.0, 2.0, 4.5), (2.0, 2.0, 1.0 + F), (2.0, 2.0, 1.0 - F)]]);
    let (entier, _, poussee) = essai(&segments, &[], 5, H);
    assert_eq!(entier.noeuds.len(), 2);
    assert_eq!(entier.plaques, [Plaque::Haut, Plaque::Bas]);
    assert_eq!(entier.noeuds[1].z, 1.0 + F);
    let ecart = ecart_relatif(poussee.raideur, 2560.0 / 1791.0);
    assert!(ecart < TOLERANCE, "K = {} (écart {ecart})", poussee.raideur);
    assert_eq!((poussee.tenus, poussee.pousses), (1, 1));

    // Par un pont : la pointe (à 4 + F, dans la plaque du haut) vise le bout (à 4 − F, libre) d'une autre hyphe ; le pont de
    // 2F est fondu, la pointe rejoint le bout, qui hérite de la plaque du haut.
    let segments = hyphes(&[&[(1.0, 1.0, 0.5), (1.0, 1.0, 4.0 - F)], &[(1.0, 1.0, 4.5), (1.0, 1.0, 4.0 + F)]]);
    let (entier, _, poussee) = essai(&segments, &[(1, 0)], 5, H);
    assert_eq!((entier.noeuds.len(), entier.poutres.len(), entier.ponts()), (3, 2, 0));
    assert_eq!(entier.plaques, [Plaque::Bas, Plaque::Haut, Plaque::Haut]);
    assert_eq!(entier.noeuds[1].z, 4.0 - F);
    assert_eq!(bouts(&entier), [(0, 1), (2, 1)]);
    // Sans l'héritage, K vaudrait 5/4.
    let ecart = ecart_relatif(poussee.raideur, FONDUE);
    assert!(ecart < TOLERANCE, "K = {} (écart {ecart})", poussee.raideur);
    assert_eq!(poussee.pousses, 2);

    // Le même dessin sans le contact : le bout à 4 − F reste libre, rien ne le relie à la plaque du haut.
    let (entier, _, poussee) = essai(&segments, &[], 5, H);
    assert_eq!(entier.noeuds.len(), 4);
    assert_eq!(entier.plaques, [Plaque::Bas, Plaque::Aucune, Plaque::Haut, Plaque::Haut]);
    assert_eq!(poussee.raideur, 0.0);
    assert!(poussee.solution.is_none());
    assert_eq!((poussee.tenus, poussee.pousses), (1, 2));
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn un_segment_vise_est_coupe_au_point_le_plus_proche_et_le_pont_va_de_ce_point_a_la_pointe() {
    // Le pont qui porte : le segment 0 est coupé en (2 ; 2 ; 2,5), aux 1/2 ; le pont va de ce point à la pointe (3 ; 2 ; 2,5).
    let c = &COLONIES[9];
    let r = extraire(&hyphes(c.hyphes), &contacts_de(c.contacts), H, plaques(c.profondeur)).expect("il s'extrait");
    let positions: Vec<(f64, f64, f64)> = r.noeuds.iter().map(|n| (n.x, n.y, n.z)).collect();
    assert_eq!(positions, [(2.0, 2.0, 0.5), (2.0, 2.0, 4.5), (3.0, 2.0, 4.5), (3.0, 2.0, 2.5), (2.0, 2.0, 2.5)]);
    assert_eq!(bouts(&r), [(0, 4), (4, 1), (1, 2), (2, 3), (4, 3)]);
    assert_eq!(
        r.origines,
        [Origine::Segment(0), Origine::Segment(0), Origine::Segment(1), Origine::Segment(2), Origine::Pont(0)]
    );
    assert_eq!(r.plaques, [Plaque::Bas, Plaque::Haut, Plaque::Haut, Plaque::Aucune, Plaque::Aucune]);
    assert_eq!(r.poutres.len(), 5);
    for (i, p) in r.poutres.iter().enumerate() {
        assert_eq!((p.ea, p.ei, p.gj), (5.0, 3.0, 2.0), "la poutre {i}");
    }

    // Deux pointes données dans le désordre : les morceaux du segment 0 sont rangés le long du segment, aux 1/4 et aux 3/4.
    let segments = hyphes(&[
        &[(1.0, 1.0, 0.5), (1.0, 1.0, 4.5)],
        &[(3.0, 1.0, 0.5), (3.0, 1.0, 3.5), (1.5, 1.0, 3.5)],
        &[(3.0, 1.0, 0.5), (3.0, 1.0, 1.5), (1.5, 1.0, 1.5)],
    ]);
    let r = extraire(&segments, &contacts_de(&[(2, 0), (4, 0)]), H, plaques(5)).expect("il s'extrait");
    let morceaux: Vec<(f64, f64)> = (0..r.poutres.len())
        .filter(|&i| r.origines[i] == Origine::Segment(0))
        .map(|i| (r.noeuds[r.poutres[i].a].z, r.noeuds[r.poutres[i].b].z))
        .collect();
    assert_eq!(morceaux, [(0.5, 1.5), (1.5, 3.5), (3.5, 4.5)]);
    assert_eq!(r.ponts(), 2);

    // La boucle : la pointe (4 ; 2 ; 2,75) est au-delà du bout du segment visé, le pont va de ce bout (2,5) à elle.
    let c = &COLONIES[5];
    let r = extraire(&hyphes(c.hyphes), &contacts_de(c.contacts), H, plaques(c.profondeur)).expect("il s'extrait");
    let pont = r.poutres.last().expect("le réseau a des poutres");
    assert_eq!((r.noeuds[pont.a].z, r.noeuds[pont.b].z), (2.5, 2.75));
    assert_eq!(r.origines.last(), Some(&Origine::Pont(0)));

    // Une pointe sur le segment visé : le point de coupe est la pointe, il n'y a pas de pont.
    let segments = hyphes(&[&[(1.0, 1.0, 0.5), (1.0, 1.0, 4.5)], &[(3.0, 1.0, 0.5), (3.0, 1.0, 2.5), (1.0, 1.0, 2.5)]]);
    let r = extraire(&segments, &contacts_de(&[(2, 0)]), H, plaques(5)).expect("il s'extrait");
    assert_eq!((r.noeuds.len(), r.poutres.len(), r.ponts()), (5, 4, 0));
    assert_eq!(bouts(&r), [(0, 4), (4, 1), (2, 3), (3, 4)]);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn une_poutre_plus_courte_que_court_est_fondue_et_aucune_ne_le_reste() {
    assert_eq!(COURT, 0.01);
    // La pointe d'un pont : le pont de F est fondu, la pointe rejoint le point de coupe (1 ; 1 ; 2,5), l'hyphe visée reste
    // droite : trois poutres touchent ce nœud (ses deux morceaux et la poutre de la pointe).
    let segments =
        hyphes(&[&[(1.0, 1.0, 0.5), (1.0, 1.0, 4.5)], &[(3.0, 1.0, 0.5), (3.0, 1.0, 2.5), (1.0 + F, 1.0, 2.5)]]);
    let r = extraire(&segments, &contacts_de(&[(2, 0)]), H, plaques(5)).expect("il s'extrait");
    assert_eq!(r.ponts(), 0);
    let coupe = r.noeuds.iter().position(|n| (n.x, n.z) == (1.0, 2.5)).expect("le point de coupe est un nœud");
    assert!(!r.noeuds.iter().any(|n| n.x == 1.0 + F));
    assert_eq!(r.poutres.iter().filter(|p| p.a == coupe || p.b == coupe).count(), 3);

    // La cascade : la distance se mesure au nœud qui reste. À F, tout ce qui touche 2 fond ; à 2F, 2 + 2F et 2 + 4F fondent
    // (2F, puis 4F de 2), 2 + 6F reste (6F > COURT).
    let cascade = |d: f64| {
        let segments = hyphes(&[&[
            (1.0, 1.0, 0.5),
            (1.0, 1.0, 2.0),
            (1.0, 1.0, 2.0 + d),
            (1.0, 1.0, 2.0 + 2.0 * d),
            (1.0, 1.0, 2.0 + 3.0 * d),
            (1.0, 1.0, 4.5),
        ]]);
        cotes(&extraire(&segments, &[], H, plaques(5)).expect("il s'extrait"))
    };
    assert_eq!(cascade(F), [0.5, 2.0, 4.5]);
    assert_eq!(cascade(2.0 * F), [0.5, 2.0, 2.0 + 6.0 * F, 4.5]);

    // Deux passages : la poutre de 6F reste au premier, celle de 2F fond (le nœud le plus récent dans le plus ancien) ; au
    // second, la première, devenue de 4F, fond à son tour.
    let segments = hyphes(&[
        &[(1.0, 1.0, 2.0), (1.0, 1.0, 3.0)],
        &[(1.0, 1.0, 2.0 - 4.0 * F), (1.0, 1.0, 2.0 + 2.0 * F), (1.0, 1.0, 2.0)],
    ]);
    let r = extraire(&segments, &[], H, plaques(5)).expect("il s'extrait");
    assert_eq!(cotes(&r), [2.0, 3.0]);
    assert_eq!(r.poutres.len(), 1);

    // Deux colonies simulées : aucune poutre du réseau n'est plus courte que COURT.
    for (graine, pas) in [(1, 80), (2, 100)] {
        let r = reseau_de(&piece(graine, pas), true, COURT);
        assert!(!r.poutres.is_empty(), "graine {graine} : aucune poutre");
        for (i, p) in r.poutres.iter().enumerate() {
            let (a, b) = (r.noeuds[p.a], r.noeuds[p.b]);
            let (dx, dy, dz) = (b.x - a.x, b.y - a.y, b.z - a.z);
            let longueur = ((dx * dx + dy * dy) + dz * dz).sqrt();
            assert!(longueur >= COURT, "graine {graine} : la poutre {i} est longue de {longueur}");
        }
    }

    // Le seuil : une poutre de la longueur du seuil reste, une poutre plus courte fond.
    let cinq = |d: f64, court: f64| {
        let segments = hyphes(&[&[(1.0, 1.0, 0.5), (1.0, 1.0, 2.0), (1.0, 1.0, 2.0 + d), (1.0, 1.0, 4.5)]]);
        extraire_avec(&segments, &[], H, plaques(5), court).expect("il s'extrait").noeuds.len()
    };
    assert_eq!(cinq(1.0 / 128.0, 1.0 / 128.0), 4);
    assert_eq!(cinq(1.0 / 256.0, 1.0 / 128.0), 3);
    // Sans seuil, aucune fonte.
    let segments = hyphes(&[&[(1.0, 1.0, 0.5), (1.0, 1.0, 0.5 + F)]]);
    assert_eq!(extraire_avec(&segments, &[], H, plaques(5), 0.0).expect("il s'extrait").noeuds.len(), 2);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn une_plaque_est_une_couche_de_cases_du_plancher_ou_du_plafond() {
    let cas = [
        (0.0, Plaque::Bas),
        (0.999_999_999_999, Plaque::Bas),
        (1.0, Plaque::Aucune),
        (3.999_999_999_999, Plaque::Aucune),
        (4.0, Plaque::Haut),
        (4.999_999_999_999, Plaque::Haut),
        (5.0, Plaque::Aucune),
        (-1e-300, Plaque::Aucune),
        (f64::NAN, Plaque::Aucune),
    ];
    assert_eq!(cas.len(), 9);
    for (z, attendue) in cas {
        assert_eq!(plaques(5).plaque(z), attendue, "z = {z}");
    }
    // Des plaques de deux couches.
    let epaisses = Plaques { profondeur: 5, epaisseur: 2 };
    let lues: Vec<Plaque> = [0.5, 1.5, 2.5, 3.5, 4.5].iter().map(|&z| epaisses.plaque(z)).collect();
    assert_eq!(lues, [Plaque::Bas, Plaque::Bas, Plaque::Aucune, Plaque::Haut, Plaque::Haut]);
    // La vérification : pas de chevauchement, au moins une couche chacune.
    assert_eq!(Plaques { profondeur: 4, epaisseur: 2 }.verifier(), Ok(()));
    for (profondeur, epaisseur) in [(3, 2), (5, 0)] {
        let verifiee = Plaques { profondeur, epaisseur }.verifier();
        assert!(
            matches!(verifiee, Err(ErreurReseau3d::DonneeInvalide(_))),
            "({profondeur}, {epaisseur}) : {verifiee:?}"
        );
    }
    // La verticale en quatre segments sous des plaques de deux couches : K = 5 / 2,5.
    let segments = hyphes(COLONIES[0].hyphes);
    let r = extraire(&segments, &[], H, epaisses).expect("il s'extrait");
    assert_eq!(r.plaques, [Plaque::Bas, Plaque::Bas, Plaque::Aucune, Plaque::Haut, Plaque::Haut]);
    let poussee = pousser(&r, 1.0).expect("le réseau se pousse");
    let ecart = ecart_relatif(poussee.raideur, 5.0 / 2.5);
    assert!(ecart < TOLERANCE, "K = {} (écart {ecart})", poussee.raideur);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn deux_plaques_pour_un_meme_noeud_fondu_sont_refusees() {
    // Le nœud à 1 − F est dans la couche 0 (le bas), celui à 1 + F dans la couche 1 (le haut) : la fonte les réunirait.
    let segments = hyphes(&[&[(1.0, 1.0, 0.5), (1.0, 1.0, 1.0 - F), (1.0, 1.0, 1.0 + F)]]);
    let fondu = extraire(&segments, &[], H, plaques(2));
    assert!(invalide(&fondu), "{fondu:?}");
    // Sans fonte, rien ne les réunit.
    let sans = extraire_avec(&segments, &[], H, plaques(2), 0.0).expect("sans fonte, il s'extrait");
    assert_eq!(sans.noeuds.len(), 3);
    assert_eq!(sans.plaques, [Plaque::Bas, Plaque::Bas, Plaque::Haut]);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn l_hyphe_du_banc_et_les_unites() {
    assert_eq!(COURT, 0.01);
    assert_eq!(CASE_EN_MICROMETRES, 7.0);
    assert_eq!(HYPHE.ea.to_bits(), 22.9f64.to_bits());
    assert_eq!(HYPHE.ei.to_bits(), (18.3f64 / 49.0).to_bits());
    assert_eq!(HYPHE.gj.to_bits(), (18.3f64 / 49.0 / 1.3).to_bits());
    assert_eq!(en_newtons_par_metre(7.0), 1.0);
    assert_eq!(en_newtons_par_metre(8.75), 1.25);
}
