//! Étape 30 (M4) : les invariants de l'essai entre deux plaques, sur deux dessins à la main (une manivelle, un pont qui
//! porte) et sur trois colonies simulées de la pièce (`scenarios/colonie-piece.txt`) : les réactions s'équilibrent (les
//! forces et les moments), l'énergie est `½ K δ²` et la somme de celle des poutres, `K` ne dépend pas de `δ`, `EA`, `EI` et
//! `GJ` fois 3 donnent `K` fois 3 ; l'élagage ne change ni la raideur ni les plaques et se fait d'un coup ; un pont
//! n'abaisse pas `K` et retirer une poutre ne l'élève jamais ; deux exécutions sont égales au bit près ; une donnée
//! impossible est refusée, jamais un nombre ; le noyau ne connaît ni l'écrasement ni le nuage en volume.
//!
//! Les tolérances viennent de la mesure (voir les constantes) : une colonie simulée est mal conditionnée, calculée dans un
//! autre ordre sa raideur change au sixième chiffre, pas au quinzième.

use mycelium_lab::colonie3d::{Colonie3d, Segment3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{
    COURT, Contact, ErreurReseau3d, HYPHE, Hyphe3d, Plaque, Plaques, Poussee3d, Reseau3d, contacts, ecraser, elaguer,
    extraire, extraire_avec, pousser,
};
use mycelium_lab::nuage3d::Raison3d;

/// Les raideurs des dessins à la main.
const H: Hyphe3d = Hyphe3d { ea: 5.0, ei: 3.0, gj: 2.0 };

/// Les trois colonies simulées de la pièce : `(graine, pas)`.
const COLONIES: [(u64, u32); 3] = [(1, 80), (2, 70), (3, 80)];

/// Les dessins à la main : le plus grand écart relatif mesuré est de 1,3e-14 (une marge de 70). Une règle fausse (un
/// moment oublié, une plaque perdue) fait plus de 1e-3.
const TOLERANCE: f64 = 1e-12;
/// Les colonies simulées : le plus grand écart mesuré est 4,8e-9 (relu dans la sortie du test : 4,75e-9), une marge de 20.
/// C'est le conditionnement de la colonie, pas une formule.
const TOLERANCE_COLONIE: f64 = 1e-7;

type Point = (f64, f64, f64);

/// Les segments d'une liste d'hyphes, chacune une suite de points : le segment va d'un point au suivant, `apex` est le
/// rang de l'hyphe, `temps` vaut 1.
fn hyphes(liste: &[&[Point]]) -> Vec<Segment3d> {
    let mut segments = Vec::new();
    for (apex, points) in liste.iter().enumerate() {
        for paire in points.windows(2) {
            let (p, q) = (paire[0], paire[1]);
            let (x0, y0, z0, x1, y1, z1) = (p.0, p.1, p.2, q.0, q.1, q.2);
            segments.push(Segment3d { apex: apex as u32, temps: 1, x0, y0, z0, x1, y1, z1 });
        }
    }
    segments
}

/// Les deux plaques d'une couche chacune.
fn plaques(profondeur: u32) -> Plaques {
    Plaques { profondeur, epaisseur: 1 }
}

/// Des contacts `(pointe, cible)`, les rangs des segments dans la liste de `hyphes`.
fn liste(contacts: &[(usize, usize)]) -> Vec<Contact> {
    contacts.iter().map(|&(pointe, cible)| Contact { pointe, cible }).collect()
}

/// Le réseau entier, l'élagué et la poussée de 1 d'une liste de segments dessinés à la main.
fn essai(
    segments: &[Segment3d],
    contacts: &[(usize, usize)],
    profondeur: u32,
    h: Hyphe3d,
) -> (Reseau3d, Reseau3d, Result<Poussee3d, ErreurReseau3d>) {
    let entier = extraire(segments, &liste(contacts), h, plaques(profondeur)).expect("le dessin s'extrait");
    let elague = elaguer(&entier).expect("le réseau s'élague");
    let poussee = pousser(&elague, 1.0);
    (entier, elague, poussee)
}

/// `|calcule / exact − 1|`, ou `|calcule|` si `exact` est nul.
fn ecart_relatif(calcule: f64, exact: f64) -> f64 {
    if exact == 0.0 { calcule.abs() } else { (calcule / exact - 1.0).abs() }
}

/// La plus grande valeur absolue.
fn plus_grand(valeurs: &[f64]) -> f64 {
    valeurs.iter().fold(0.0, |m, x| m.max(x.abs()))
}

/// Vrai si le résultat est un refus `DonneeInvalide`.
fn invalide<T>(resultat: &Result<T, ErreurReseau3d>) -> bool {
    matches!(resultat, Err(ErreurReseau3d::DonneeInvalide(_)))
}

/// La colonie de `scenarios/colonie-piece.txt` à cette graine, avancée de `pas`.
fn piece(graine: u64, pas: u32) -> Colonie3d {
    let chemin = format!("{}/scenarios/colonie-piece.txt", env!("CARGO_MANIFEST_DIR"));
    let texte = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{chemin} : {e}"));
    let scenario = lire_scenario_colonie3d(&texte).unwrap_or_else(|e| panic!("{chemin} : {e:?}"));
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).unwrap_or_else(|e| panic!("graine {graine} : {e:?}"));
    colonie.avancer_n(pas);
    colonie
}

/// Le réseau d'une colonie : ses segments, ses ponts si `ponts`, les plaques d'une couche dans la profondeur du scénario,
/// la fonte de `court`.
fn reseau_de(c: &Colonie3d, ponts: bool, court: f64) -> Reseau3d {
    let liste_des_contacts = if ponts { contacts(c) } else { Vec::new() };
    let plaques = plaques(c.scenario().profondeur);
    extraire_avec(c.segments(), &liste_des_contacts, HYPHE, plaques, court)
        .unwrap_or_else(|e| panic!("le réseau de la colonie s'extrait : {e:?}"))
}

/// Le réseau élagué d'une colonie de la pièce, avec ses ponts et la fonte de `COURT`.
fn elaguee(graine: u64, pas: u32) -> Reseau3d {
    elaguer(&reseau_de(&piece(graine, pas), true, COURT)).unwrap_or_else(|e| panic!("graine {graine} : {e:?}"))
}

/// La raideur d'un réseau poussé de 1.
fn raideur(r: &Reseau3d) -> f64 {
    pousser(r, 1.0).unwrap_or_else(|e| panic!("la poussée de 1 : {e:?}")).raideur
}

/// Les invariants de la solution d'un réseau élagué, à cette tolérance (voir le test).
fn verifier(nom: &str, r: &Reseau3d, tolerance: f64) {
    let p = pousser(r, 1.0).unwrap_or_else(|e| panic!("{nom} : {e:?}"));
    let k = p.raideur;
    assert!(k > 0.0 && k.is_finite(), "{nom} : K = {k}");
    let s = p.solution.as_ref().unwrap_or_else(|| panic!("{nom} : le réseau traverse, la solution est rendue"));
    assert_eq!(s.reactions.len(), 6 * r.noeuds.len(), "{nom} : six réactions par nœud");
    assert_eq!(r.plaques.len(), r.noeuds.len(), "{nom} : une plaque par nœud");

    // L'équilibre : la somme des forces de réaction sur les trois axes, et celle des moments autour du point (8, 8, 8) (le
    // moment de réaction plus `x × f`), ce dernier divisé par 8 : le plus grand, devant `K`.
    let (mut forces, mut moments) = ([0.0; 3], [0.0; 3]);
    for (i, n) in r.noeuds.iter().enumerate() {
        let (f, m) = (&s.reactions[6 * i..6 * i + 3], &s.reactions[6 * i + 3..6 * i + 6]);
        let (x, y, z) = (n.x - 8.0, n.y - 8.0, n.z - 8.0);
        for axe in 0..3 {
            forces[axe] += f[axe];
        }
        moments[0] += m[0] + (y * f[2] - z * f[1]);
        moments[1] += m[1] + (z * f[0] - x * f[2]);
        moments[2] += m[2] + (x * f[1] - y * f[0]);
    }
    let (mx, my, mz) = (moments[0] / 8.0, moments[1] / 8.0, moments[2] / 8.0);
    let desequilibre = plus_grand(&[forces[0], forces[1], forces[2], mx, my, mz]) / k;
    assert!(desequilibre < tolerance, "{nom} : forces {forces:?}, moments {moments:?}, écart {desequilibre:e}");

    // Un nœud libre n'a aucune réaction : six zéros exacts.
    let mut libres = 0;
    for (i, plaque) in r.plaques.iter().enumerate() {
        if *plaque == Plaque::Aucune {
            libres += 1;
            assert!(s.reactions[6 * i..6 * i + 6].iter().all(|&x| x == 0.0), "{nom} : le nœud libre {i} réagit");
        }
    }
    assert!(libres > 0 && libres < r.noeuds.len(), "{nom} : {libres} nœuds libres sur {}", r.noeuds.len());

    // L'énergie est `½ K` pour `δ = 1`, et la somme de celle des poutres.
    let somme = s.efforts.iter().fold(0.0, |total, e| total + e.energie);
    assert_eq!(s.efforts.len(), r.poutres.len(), "{nom} : des efforts par poutre");
    assert!(ecart_relatif(p.energie, 0.5 * k) < tolerance, "{nom} : énergie {} et K = {k}", p.energie);
    assert!(ecart_relatif(somme, p.energie) < tolerance, "{nom} : Σ énergies {somme}, énergie {}", p.energie);

    // `K` ne dépend pas de `δ` (une traction comprise), l'énergie suit `δ²`.
    for delta in [-2.5, 1e-3, 1e3] {
        let q = pousser(r, delta).unwrap_or_else(|e| panic!("{nom} δ = {delta:e} : {e:?}"));
        assert!(ecart_relatif(q.raideur, k) < tolerance, "{nom} δ = {delta:e} : K = {}", q.raideur);
        assert!(ecart_relatif(q.energie, p.energie * (delta * delta)) < tolerance, "{nom} δ = {delta:e} : énergie");
    }

    // `EA`, `EI` et `GJ` fois 3 : `K` fois 3.
    let mut triple = r.clone();
    for poutre in &mut triple.poutres {
        (poutre.ea, poutre.ei, poutre.gj) = (3.0 * poutre.ea, 3.0 * poutre.ei, 3.0 * poutre.gj);
    }
    let k3 = raideur(&triple);
    assert!(ecart_relatif(k3, 3.0 * k) < tolerance, "{nom} : 3 EA, 3 EI, 3 GJ donnent K = {k3} et non {}", 3.0 * k);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_solution_tient_l_equilibre_et_l_energie() {
    // La manivelle : de la plaque du bas, un coude en `x`, un en `y`, puis jusqu'à la plaque du haut (flexion et torsion).
    let manivelle = hyphes(&[&[(0.5, 0.5, 0.5), (0.5, 0.5, 1.5), (2.5, 0.5, 1.5), (2.5, 2.5, 1.5), (2.5, 2.5, 2.5)]]);
    let (entier, elague, poussee) = essai(&manivelle, &[], 3, H);
    assert_eq!((entier.noeuds.len(), entier.poutres.len(), entier.ponts()), (5, 4, 0));
    assert_eq!(elague, entier, "la manivelle n'a aucune branche pendante");
    assert_eq!(poussee.map(|p| (p.tenus, p.pousses)), Ok((1, 1)));
    let mut reseaux = vec![("la manivelle".to_string(), elague, TOLERANCE)];

    // Le pont qui porte : une hyphe monte du bas et s'arrête à 1,5 (une branche pendante, sauf son morceau jusqu'au point
    // de coupe) ; une autre descend du haut jusqu'à 1 et vise la première à mi-hauteur : le seul chemin du bas au haut passe
    // par le pont.
    let pont = hyphes(&[&[(0.5, 0.5, 0.5), (0.5, 0.5, 1.5)], &[(2.5, 0.5, 2.5), (2.5, 0.5, 1.0)]]);
    let (entier, elague, poussee) = essai(&pont, &[(1, 0)], 3, H);
    assert_eq!((entier.noeuds.len(), entier.poutres.len(), entier.ponts()), (5, 4, 1));
    assert_eq!((elague.noeuds.len(), elague.poutres.len(), elague.ponts()), (4, 3, 1));
    assert_eq!(poussee.map(|p| (p.tenus, p.pousses)), Ok((1, 1)));
    reseaux.push(("le pont qui porte".to_string(), elague, TOLERANCE));

    // Les trois colonies, avec leurs ponts et la fonte de `COURT`, élaguées.
    for (graine, pas) in COLONIES {
        reseaux.push((format!("la colonie {graine} à {pas} pas"), elaguee(graine, pas), TOLERANCE_COLONIE));
    }
    assert_eq!(reseaux.len(), 5, "les cinq réseaux sont vérifiés");
    for (nom, r, tolerance) in &reseaux {
        verifier(nom, r, *tolerance);
    }
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn elaguer_ne_change_ni_la_raideur_ni_les_plaques_et_se_fait_d_un_coup() {
    let compte = |r: &Reseau3d, plaque: Plaque| r.plaques.iter().filter(|&&p| p == plaque).count();
    for (graine, pas) in COLONIES {
        let nom = format!("la colonie {graine} à {pas} pas");
        let entier = reseau_de(&piece(graine, pas), true, COURT);
        let elague = elaguer(&entier).unwrap_or_else(|e| panic!("{nom} : {e:?}"));
        // D'un coup : élaguer un réseau élagué ne retire plus rien.
        assert_eq!(elaguer(&elague), Ok(elague.clone()), "{nom} : un seul passage");
        // Les plaques et les ponts sont intacts ; il y a bien des nœuds de chaque plaque.
        let (bas, haut) = (compte(&entier, Plaque::Bas), compte(&entier, Plaque::Haut));
        assert!(bas > 0 && haut > 0, "{nom} : {bas} nœuds en bas, {haut} en haut");
        assert_eq!((compte(&elague, Plaque::Bas), compte(&elague, Plaque::Haut)), (bas, haut), "{nom} : les plaques");
        assert_eq!(elague.ponts(), entier.ponts(), "{nom} : les ponts");
        assert!(elague.noeuds.len() <= entier.noeuds.len() && elague.poutres.len() <= entier.poutres.len(), "{nom}");
        // Chaque nœud libre de l'élagué a deux poutres au moins.
        let mut degres = vec![0_usize; elague.noeuds.len()];
        for poutre in &elague.poutres {
            degres[poutre.a] += 1;
            degres[poutre.b] += 1;
        }
        let libres = elague.plaques.iter().filter(|&&p| p == Plaque::Aucune).count();
        assert!(libres > 0, "{nom} : des nœuds libres restent");
        for (i, plaque) in elague.plaques.iter().enumerate() {
            assert!(*plaque != Plaque::Aucune || degres[i] >= 2, "{nom} : le nœud libre {i} a {} poutre(s)", degres[i]);
        }
        // La raideur ne change pas : si le réseau entier se calcule, à 1e-6 de celle de l'élagué.
        let k = raideur(&elague);
        assert!(k > 0.0, "{nom} : K = {k}");
        if let Ok(p) = pousser(&entier, 1.0) {
            assert!(ecart_relatif(p.raideur, k) < 1e-6, "{nom} : K entier {} et K élagué {k}", p.raideur);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn un_pont_n_abaisse_pas_la_raideur_et_retirer_une_poutre_ne_l_eleve_jamais() {
    // Les contacts ajoutés par paquets, dans l'ordre : la raideur ne baisse pas.
    let mut tous_les_ponts = 0;
    for (graine, pas) in COLONIES {
        let nom = format!("la colonie {graine} à {pas} pas");
        let c = piece(graine, pas);
        let ponts = contacts(&c);
        tous_les_ponts += ponts.len();
        let paquet = ponts.len().div_ceil(12).max(1);
        let mut nombres: Vec<usize> = (0..ponts.len()).step_by(paquet).collect();
        nombres.push(ponts.len());
        let mut precedente = 0.0;
        for n in nombres {
            let r = extraire_avec(c.segments(), &ponts[..n], HYPHE, plaques(c.scenario().profondeur), COURT)
                .unwrap_or_else(|e| panic!("{nom}, {n} contacts : {e:?}"));
            let k = raideur(&elaguer(&r).unwrap_or_else(|e| panic!("{nom}, {n} contacts : {e:?}")));
            assert!(
                k >= precedente * (1.0 - 1e-9),
                "{nom} : {n} contacts sur {}, K baisse de {precedente} à {k}",
                ponts.len()
            );
            precedente = k;
        }
        assert!(precedente > 0.0, "{nom} : K = {precedente}");
    }
    assert!(tous_les_ponts > 0, "les trois colonies ont des contacts");

    // Une poutre retirée (avec son origine) tous les `poutres.len() / 20`, le reste élagué : un théorème, `K` ne monte pas,
    // ou le reste est un mécanisme.
    let elague = elaguee(1, 80);
    let k_entier = raideur(&elague);
    let tous_les = (elague.poutres.len() / 20).max(1);
    let reste = |rang: &usize| !(rang + 1).is_multiple_of(tous_les);
    let mut mince = elague.clone();
    mince.poutres = (0..elague.poutres.len()).filter(reste).map(|i| elague.poutres[i]).collect();
    mince.origines = (0..elague.poutres.len()).filter(reste).map(|i| elague.origines[i]).collect();
    let retirees = elague.poutres.len() - mince.poutres.len();
    assert!(retirees > 0 && mince.origines.len() == mince.poutres.len(), "{retirees} poutres retirées");
    let mince = elaguer(&mince).expect("le reste s'élague");
    match pousser(&mince, 1.0) {
        Ok(p) => assert!(p.raideur <= k_entier * (1.0 + 1e-9), "K monte de {k_entier} à {}", p.raideur),
        Err(ErreurReseau3d::Mecanisme) => {}
        Err(e) => panic!("le reste n'est ni un réseau ni un mécanisme : {e:?}"),
    }
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn deux_executions_rendent_les_memes_bits() {
    let colonie = piece(3, 80);
    let a = ecraser(&colonie, HYPHE, 1, 1.0).expect("la colonie s'écrase");
    let b = ecraser(&colonie, HYPHE, 1, 1.0).expect("la colonie s'écrase une seconde fois");
    assert!(a.poussee.raideur > 0.0, "K = {}", a.poussee.raideur);
    assert_eq!(a.graphe, b.graphe, "les mêmes réseaux");
    assert_eq!(a, b, "les mêmes résultats");
    assert_eq!((a.contacts, a.noeuds_entiers, a.poutres_entieres), (b.contacts, b.noeuds_entiers, b.poutres_entieres));
    assert_eq!(a.poussee.raideur.to_bits(), b.poussee.raideur.to_bits(), "K");
    assert_eq!(a.poussee.energie.to_bits(), b.poussee.energie.to_bits(), "l'énergie");
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let (sa, sb) = (a.poussee.solution.as_ref(), b.poussee.solution.as_ref());
    let (sa, sb) = (sa.expect("la solution de la première"), sb.expect("la solution de la seconde"));
    assert!(!sa.deplacements.is_empty() && !sa.reactions.is_empty());
    assert_eq!(bits(&sa.deplacements), bits(&sb.deplacements), "les déplacements");
    assert_eq!(bits(&sa.reactions), bits(&sb.reactions), "les réactions");
    // Les positions des nœuds, au bit près (`==` ne distingue pas `-0.0` de `0.0`).
    let positions =
        |r: &Reseau3d| r.noeuds.iter().flat_map(|n| [n.x, n.y, n.z]).map(f64::to_bits).collect::<Vec<u64>>();
    assert!(!a.graphe.noeuds.is_empty());
    assert_eq!(positions(&a.graphe), positions(&b.graphe), "les nœuds");
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn les_donnees_invalides_sont_refusees_jamais_un_nombre() {
    let bonne_hyphe: [Point; 2] = [(2.0, 2.0, 0.5), (2.0, 2.0, 4.5)];
    let bonne = hyphes(&[&bonne_hyphe]);
    // La bonne donnée passe, et elle pousse : K = EA / L = 5 / 4. Sans cela, un refus ne prouverait rien.
    let (entier, elague, poussee) = essai(&bonne, &[], 5, H);
    assert_eq!((entier.noeuds.len(), entier.poutres.len()), (2, 1));
    let poussee = poussee.expect("la bonne donnée se pousse");
    assert!(ecart_relatif(poussee.raideur, 1.25) < TOLERANCE, "K = {}", poussee.raideur);
    assert_eq!((poussee.tenus, poussee.pousses), (1, 1));

    // L'extraction.
    let refus = |nom: &str, segments: &[Segment3d], contacts: &[(usize, usize)], h: Hyphe3d, p: Plaques, court: f64| {
        let r = extraire_avec(segments, &liste(contacts), h, p, court);
        assert!(invalide(&r), "{nom} : {r:?}");
    };
    let (p5, rien): (Plaques, [(usize, usize); 0]) = (plaques(5), []);
    for (nom, h) in [
        ("ea nul", Hyphe3d { ea: 0.0, ..H }),
        ("ei négatif", Hyphe3d { ei: -1.0, ..H }),
        ("gj NaN", Hyphe3d { gj: f64::NAN, ..H }),
        ("gj infini", Hyphe3d { gj: f64::INFINITY, ..H }),
        ("ea sous-normal", Hyphe3d { ea: 1e-310, ..H }),
    ] {
        refus(nom, &bonne, &rien, h, p5, COURT);
    }
    refus("court négatif", &bonne, &rien, H, p5, -1.0);
    refus("court NaN", &bonne, &rien, H, p5, f64::NAN);
    refus("des plaques qui se chevauchent", &bonne, &rien, H, Plaques { profondeur: 1, epaisseur: 1 }, COURT);
    for (nom, x0) in [("x0 NaN", f64::NAN), ("x0 infini", f64::INFINITY), ("x0 de 2e50", 2e50)] {
        let mut segments = bonne.clone();
        segments[0].x0 = x0;
        refus(nom, &segments, &rien, H, p5, COURT);
    }
    let nul = hyphes(&[&[(2.0, 2.0, 0.5), (2.0, 2.0, 0.5)]]);
    refus("segment nul", &nul, &rien, H, p5, COURT);
    let minuscule = hyphes(&[&[(2.0, 2.0, 0.5), (2.0, 2.0, 0.5 + 1e-170)]]);
    refus("segment de 1e-170", &minuscule, &rien, H, p5, COURT);
    let efface = hyphes(&[&[(2.0, 2.0, 0.0), (2.0, 2.0, 1e-170)]]);
    refus("segment dont le carré s'efface", &efface, &rien, H, p5, COURT);
    refus("contact hors de la liste", &bonne, &[(0, 1)], H, p5, COURT);
    refus("pointe qui est la cible", &bonne, &[(0, 0)], H, p5, COURT);

    // La poussée.
    for delta in [0.0, f64::NAN, f64::INFINITY, 1e-310] {
        let r = pousser(&elague, delta);
        assert!(invalide(&r), "δ = {delta:e} : {r:?}");
    }
    let mut sans_plaque = elague.clone();
    sans_plaque.plaques.pop();
    assert!(invalide(&pousser(&sans_plaque, 1.0)), "une plaque de moins : pousser");
    assert!(invalide(&elaguer(&sans_plaque)), "une plaque de moins : elaguer");
    let mut hors_liste = elague.clone();
    hors_liste.poutres[0].b = 7;
    assert!(invalide(&pousser(&hors_liste, 1.0)), "un indice hors liste : pousser");
    assert!(invalide(&elaguer(&hors_liste)), "un indice hors liste : elaguer");
    let mut trop_raide = elague.clone();
    trop_raide.poutres[0].ea = 1e300;
    let r = pousser(&trop_raide, 1e300);
    assert!(invalide(&r), "EA = 1e300 poussé de 1e300 : {r:?}");

    // Une boucle flottante : un mécanisme, pas un nombre.
    let boucle: [Point; 4] = [(5.0, 5.0, 2.0), (6.0, 5.0, 2.0), (6.0, 6.0, 2.0), (5.0, 5.0, 2.0)];
    let mut avec_boucle = bonne.clone();
    avec_boucle.extend(hyphes(&[&boucle]));
    let (_, _, poussee) = essai(&avec_boucle, &[], 5, H);
    assert_eq!(poussee.err(), Some(ErreurReseau3d::Mecanisme), "la boucle flottante");

    // Deux morceaux, un par plaque, que rien ne relie : la colonie ne traverse pas, `K = 0`, ce n'est pas une erreur.
    let en_bas: [Point; 4] = [(2.0, 2.0, 0.5), (2.0, 2.0, 1.5), (3.0, 2.0, 1.5), (2.0, 2.0, 0.5)];
    let en_haut: [Point; 4] = [(2.0, 2.0, 4.5), (2.0, 2.0, 3.5), (3.0, 2.0, 3.5), (2.0, 2.0, 4.5)];
    let (_, _, poussee) = essai(&hyphes(&[&en_bas, &en_haut]), &[], 5, H);
    let p = poussee.expect("deux morceaux ne sont pas une erreur");
    assert_eq!((p.raideur, p.energie, p.tenus, p.pousses, p.solution.is_none()), (0.0, 0.0, 1, 1, true));

    // Les raisons d'écarter une colonie du nuage.
    assert_eq!(Raison3d::from(ErreurReseau3d::Mecanisme), Raison3d::Mecanisme);
    assert_eq!(Raison3d::from(ErreurReseau3d::TropGrand { termes_de_l: 7 }), Raison3d::TropGrande { termes_de_l: 7 });
    assert_eq!(Raison3d::from(ErreurReseau3d::DonneeInvalide("x")), Raison3d::Refus("x".to_string()));
}

/// Le texte d'un fichier du dépôt, lu : un fichier vidé ou introuvable fait échouer le test, il ne le laisse pas passer.
fn lire(chemin: &str) -> String {
    let complet = format!("{}/{chemin}", env!("CARGO_MANIFEST_DIR"));
    let texte = std::fs::read_to_string(&complet).unwrap_or_else(|e| panic!("{chemin} : {e}"));
    assert!(texte.lines().next().is_some(), "{chemin} est lu, il n'est pas vide");
    assert!(texte.contains("pub "), "{chemin} est un fichier du dépôt qui a des exportations");
    texte
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn le_noyau_ne_connait_ni_le_reseau_ni_le_nuage_en_volume() {
    // Aucun fichier du noyau ne nomme l'écrasement ni le nuage en volume.
    let noyau = [
        "colonie3d.rs",
        "anastomose3d.rs",
        "contact3d.rs",
        "substrat3d.rs",
        "creux.rs",
        "poutres3d.rs",
        "nuage.rs",
        "reseau.rs",
    ];
    let mut lus = 0;
    for fichier in noyau {
        let texte = lire(&format!("src/{fichier}"));
        lus += 1;
        for nom in ["ecrasement", "nuage3d"] {
            assert!(!texte.contains(nom), "src/{fichier} nomme « {nom} »");
        }
    }
    assert_eq!(lus, 8, "les huit fichiers du noyau sont lus");

    // La bibliothèque les expose.
    let lib = lire("src/lib.rs");
    assert!(lib.contains("\npub mod ecrasement;\n"), "src/lib.rs expose `ecrasement`");
    assert!(lib.contains("\npub mod nuage3d;\n"), "src/lib.rs expose `nuage3d`");

    // Les deux modules : ni `unsafe`, ni table de hachage, ni fil, ni horloge, ni le mot « reseau » (sans accent).
    let interdits =
        ["unsafe {", "unsafe fn", concat!("Hash", "Map<"), concat!("Hash", "Set<"), "thread::", "Instant", "reseau"];
    for fichier in ["src/ecrasement.rs", "src/nuage3d.rs"] {
        let texte = lire(fichier);
        for interdit in interdits {
            assert!(!texte.contains(interdit), "{fichier} contient « {interdit} »");
        }
    }
    let nuage = lire("src/nuage3d.rs");
    assert!(!nuage.contains("Reseau3d"), "src/nuage3d.rs ne connaît pas `Reseau3d`");
    assert!(nuage.contains("pub struct Nuage3d"), "src/nuage3d.rs est bien le nuage en volume");
    assert!(lire("src/ecrasement.rs").contains("pub fn pousser"), "src/ecrasement.rs est bien l'écrasement");
}
