//! Étape 40 : des filaments en tubes, dans un fichier STL (`src/fichier3d.rs`).
//!
//! 1. `les_traits_s_enchainent` : les chaînes de quelques traits faits à la main ;
//! 2. `chaque_trait_est_dans_une_chaine` : sur des arbres au hasard, rien ne manque et rien n'est écrit deux fois ;
//! 3. `les_points_serres_sont_sautes_sauf_les_raccords` ;
//! 4. `un_tube_droit_a_le_volume_de_son_prisme` ;
//! 5. `chaque_tube_est_ferme_et_tourne_vers_le_dehors` : sur des marches au hasard, coudes serrés compris ;
//! 6. `le_fichier_se_relit` : l'en-tête, la taille, les normales, et les mêmes triangles par `lire_stl` ;
//! 7. `les_fichiers_du_champignon_sont_ceux_de_la_reference` : au bit près, et d'un seul tenant.

#[path = "etape_13/outils.rs"]
mod outils;

use std::collections::BTreeMap;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, ecraser};
use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::fichier3d::{
    COTES, ESPACE, ESPACE_DU_RACCORD, OCTETS_DE_L_ENTETE, OCTETS_PAR_TRIANGLE, Place, Point3d, RAYON, Trait3d,
    enchainer, entete, fiches, tubes,
};
use mycelium_lab::objet3d::{COTE, REGLAGES, REGLAGES_A_ECRASER, Triangle, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::{DELTA, EPAISSEUR};
use outils::Hasard;

/// Une place où un nombre à virgule flottante de 32 bits garde toute la forme d'un tube.
const ICI: Place = Place { cote: 1.0, origine: [0.0; 3] };

fn moins(a: Point3d, b: Point3d) -> Point3d {
    std::array::from_fn(|k| a[k] - b[k])
}

fn scalaire(a: Point3d, b: Point3d) -> f64 {
    (0..3).map(|k| a[k] * b[k]).sum()
}

fn vectoriel(a: Point3d, b: Point3d) -> Point3d {
    std::array::from_fn(|k| a[(k + 1) % 3] * b[(k + 2) % 3] - a[(k + 2) % 3] * b[(k + 1) % 3])
}

fn longueur(chaine: &[Point3d]) -> f64 {
    chaine.windows(2).map(|p| scalaire(moins(p[1], p[0]), moins(p[1], p[0])).sqrt()).sum()
}

/// Une direction au hasard, dans la boule d'unité, pas trop courte.
fn vecteur(h: &mut Hasard) -> Point3d {
    loop {
        let v: Point3d = std::array::from_fn(|_| h.pm());
        if (0.01..1.0).contains(&scalaire(v, v)) {
            return v;
        }
    }
}

/// Le volume enfermé par des triangles tournés vers le dehors.
fn volume(triangles: &[Triangle]) -> f64 {
    let v = |t: &Triangle| t.map(|s| s.map(f64::from));
    triangles.iter().map(v).map(|[a, b, c]| scalaire(a, vectoriel(b, c)) / 6.0).sum()
}

/// Vrai si chaque arête est parcourue autant de fois dans un sens que dans l'autre, au bit près.
fn ferme(triangles: &[Triangle]) -> bool {
    let mut aretes: BTreeMap<([u32; 3], [u32; 3]), i32> = BTreeMap::new();
    for t in triangles {
        let s = t.map(|s| s.map(f32::to_bits));
        for (a, b) in [(s[0], s[1]), (s[1], s[2]), (s[2], s[0])] {
            *aretes.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
        }
    }
    !aretes.is_empty() && aretes.values().all(|&n| n == 0)
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn les_traits_s_enchainent() {
    let (o, a, b, c) = ([1.0, 1.0, 1.0], [2.0, 1.0, 1.0], [3.0, 1.5, 1.0], [4.0, 2.0, 1.5]);
    // Dans le désordre, et à l'envers : une seule chaîne, dans le sens de son premier trait.
    assert_eq!(enchainer(&[[a, b], [c, b], [o, a]], RAYON), [vec![o, a, b, c]]);
    assert_eq!(enchainer(&[[b, a], [c, b], [o, a]], RAYON), [vec![c, b, a, o]]);
    // Un coude de 90 degrés coupe ; un de moins de 60 passe ; à une fourche, la chaîne suit celui qui tourne le moins.
    let cote = [2.0, 2.0, 1.0];
    assert_eq!(enchainer(&[[o, a], [a, cote]], RAYON), [vec![o, a], vec![a, cote]]);
    let penche = [3.0, 2.0, 1.0];
    assert_eq!(enchainer(&[[o, a], [a, penche], [a, b]], RAYON), [vec![o, a, b], vec![a, penche]]);
    // À égalité, le premier donné.
    let [haut, bas] = [[3.0, 1.0, 1.5], [3.0, 1.0, 0.5]];
    assert_eq!(enchainer(&[[o, a], [a, haut], [a, bas]], RAYON), [vec![o, a, haut], vec![a, bas]]);
    assert_eq!(enchainer(&[[o, a], [a, bas], [a, haut]], RAYON), [vec![o, a, bas], vec![a, haut]]);
    // Un trait nul, un trait trop court pour un tube, aucun trait.
    assert_eq!(enchainer(&[[o, o], [o, a]], RAYON), [vec![o, a]]);
    assert!(enchainer(&[[o, [1.0 + 0.3 * RAYON, 1.0, 1.0]]], RAYON).is_empty());
    assert!(enchainer(&[], RAYON).is_empty());
    // Une boucle : chaque côté une fois, et le tour finit.
    let rond: Vec<Point3d> = [(1.0, 0.0), (0.5, 0.875), (-0.5, 0.875), (-1.0, 0.0), (-0.5, -0.875), (0.5, -0.875)]
        .map(|(x, y)| [5.0 + 4.0 * x, 5.0 + 4.0 * y, 2.0])
        .to_vec();
    let boucle: Vec<Trait3d> = (0..6).map(|i| [rond[i], rond[(i + 1) % 6]]).collect();
    let chaines = enchainer(&boucle, RAYON);
    let ecart = chaines.iter().map(|c| longueur(c)).sum::<f64>() - boucle.iter().map(|t| longueur(t)).sum::<f64>();
    assert!(ecart.abs() < 1e-12, "la boucle : {chaines:?}");
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn chaque_trait_est_dans_une_chaine() {
    let mut h = Hasard(40);
    for tour in 0..200 {
        // Un arbre de traits d'une case au moins : aucun point n'est sauté, donc les longueurs se comparent.
        let mut noeuds = vec![[16.0; 3]];
        let mut traits: Vec<Trait3d> = Vec::new();
        for _ in 0..1 + h.jusqu_a(60) {
            let depart = noeuds[h.jusqu_a(noeuds.len())];
            let v = vecteur(&mut h);
            let l = scalaire(v, v).sqrt() / (1.0 + h.pm().abs());
            let arrivee = std::array::from_fn(|k| depart[k] + v[k] / l);
            noeuds.push(arrivee);
            traits.push(if h.jusqu_a(2) == 0 { [depart, arrivee] } else { [arrivee, depart] });
        }
        let chaines = enchainer(&traits, RAYON);
        let cle = |p: Point3d, q: Point3d| {
            let (p, q) = (p.map(f64::to_bits), q.map(f64::to_bits));
            (p.min(q), p.max(q))
        };
        let mut donnes: Vec<_> = traits.iter().map(|t| cle(t[0], t[1])).collect();
        let mut ecrits: Vec<_> = chaines.iter().flat_map(|c| c.windows(2)).map(|p| cle(p[0], p[1])).collect();
        donnes.sort_unstable();
        ecrits.sort_unstable();
        assert_eq!(donnes, ecrits, "l'arbre {tour}");
        for chaine in &chaines {
            for p in chaine.windows(3) {
                let (a, b) = (moins(p[1], p[0]), moins(p[2], p[1]));
                let cosinus = scalaire(a, b) / (scalaire(a, a) * scalaire(b, b)).sqrt();
                assert!(cosinus > 0.5 - 1e-9, "l'arbre {tour} : un coude de plus de 60 degrés");
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn les_points_serres_sont_sautes_sauf_les_raccords() {
    let p = |x: f64| [x, 5.0, 5.0];
    let suite = |xs: &[f64]| xs.windows(2).map(|w| [p(w[0]), p(w[1])]).collect::<Vec<Trait3d>>();
    // Des pas d'un dixième de case : un point tous les 0,3 au moins, et le bout.
    let xs: Vec<f64> = (0..=10).map(|i| f64::from(i) / 8.0).collect();
    assert_eq!(enchainer(&suite(&xs), RAYON), [[0.0, 0.375, 0.75, 1.125, 1.25].map(p).to_vec()]);
    assert_eq!((ESPACE, ESPACE_DU_RACCORD * RAYON), (0.3, 0.06));
    // Un raccord à 0,125 du départ est gardé ; le filament qui en part y commence.
    let mut traits = suite(&xs);
    let branche = [0.125, 7.0, 5.0];
    traits.push([p(0.125), branche]);
    assert_eq!(enchainer(&traits, RAYON), [[0.0, 0.125, 0.5, 0.875, 1.25].map(p).to_vec(), vec![p(0.125), branche]]);
    // Un raccord plus près que 0,4 rayon est sauté, et le bout prend la place d'un point trop près de lui.
    let mut traits = suite(&[0.0, 0.05, 1.0, 1.04]);
    traits.push([p(0.05), branche]);
    assert_eq!(enchainer(&traits, RAYON), [vec![p(0.0), p(1.04)], vec![p(0.05), branche]]);
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn un_tube_droit_a_le_volume_de_son_prisme() {
    let mut h = Hasard(41);
    for _ in 0..200 {
        let (depart, v) = ([8.0; 3], vecteur(&mut h));
        let chaine = [depart, std::array::from_fn(|k| depart[k] + 3.0 * v[k])];
        let triangles = tubes(&chaine, RAYON, ICI);
        assert_eq!(triangles.len(), 2 * COTES + 2 * (COTES - 2));
        // L'aire d'un hexagone régulier de rayon r : 3 √3 / 2 · r².
        let attendu = 1.5 * 3f64.sqrt() * RAYON * RAYON * longueur(&chaine);
        assert!((volume(&triangles) / attendu - 1.0).abs() < 1e-4, "{} au lieu de {attendu}", volume(&triangles));
        for sommet in triangles.iter().flatten() {
            // Chaque sommet est sur le bord du tube, dans le plan d'un des deux bouts.
            let s = moins(sommet.map(f64::from), depart);
            let le_long = scalaire(s, v) / scalaire(v, v);
            let ecart = moins(s, v.map(|c| c * le_long));
            assert!((scalaire(ecart, ecart).sqrt() - RAYON).abs() < 1e-5);
            assert!(le_long.abs() < 1e-5 || (le_long - 3.0).abs() < 1e-5);
        }
    }
    // La place : l'échelle et le coin.
    let chaine = [[1.0, 2.0, 3.0], [2.0, 2.0, 3.0]];
    let loin = tubes(&chaine, RAYON, Place { cote: 2.0, origine: [10.0, 20.0, -30.0] });
    for (ici, la) in tubes(&chaine, RAYON, ICI).iter().flatten().zip(loin.iter().flatten()) {
        for k in 0..3 {
            assert!((f64::from(la[k]) - (2.0 * f64::from(ici[k]) + [10.0, 20.0, -30.0][k])).abs() < 1e-5);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn chaque_tube_est_ferme_et_tourne_vers_le_dehors() {
    let mut h = Hasard(42);
    let mut coupes = 0;
    for tour in 0..2000 {
        // Une marche de pas de toutes longueurs, dont le cap tourne peu ou beaucoup.
        let raide = [0.1, 0.4, 1.0, 3.0][tour % 4];
        let mut chaine = vec![[16.0; 3]];
        let mut cap = vecteur(&mut h);
        for _ in 0..2 + h.jusqu_a(12) {
            let (v, l) = (vecteur(&mut h), 0.06 + 0.5 * h.pm().abs());
            cap = std::array::from_fn(|k| cap[k] + raide * v[k]);
            let norme = scalaire(cap, cap).sqrt();
            cap = cap.map(|c| c / norme);
            let depart = chaine[chaine.len() - 1];
            chaine.push(std::array::from_fn(|k| depart[k] + l * cap[k]));
        }
        let triangles = tubes(&chaine, RAYON, ICI);
        assert!(ferme(&triangles), "la marche {tour} : une arête ouverte");
        assert_eq!(triangles.len() % 2, 0);
        // Les tubes de cette chaîne, séparés : chacun finit par un plat de `COTES - 2` triangles et compte `2 · COTES` par trait.
        let (plats, cotes) = (2 * (COTES - 2), 2 * COTES);
        assert_eq!((triangles.len() - cotes * (chaine.len() - 1)) % plats, 0, "la marche {tour}");
        let nombre = (triangles.len() - cotes * (chaine.len() - 1)) / plats;
        coupes += nombre - 1;
        // Aucun côté n'est retourné : chacun regarde du côté opposé à l'axe du trait qu'il entoure.
        let mut reste = triangles.as_slice();
        let mut trait_ = 0;
        for _ in 0..nombre {
            reste = &reste[COTES - 2..];
            loop {
                let (cote, suite) = reste.split_at(cotes);
                let axe = moins(chaine[trait_ + 1], chaine[trait_]);
                for t in cote {
                    let [a, b, c] = t.map(|s| s.map(f64::from));
                    let normale = vectoriel(moins(b, a), moins(c, a));
                    let milieu: Point3d = std::array::from_fn(|k| (a[k] + b[k] + c[k]) / 3.0);
                    let depuis = moins(milieu, chaine[trait_]);
                    let part = scalaire(depuis, axe) / scalaire(axe, axe);
                    let dehors = moins(depuis, axe.map(|v| v * part));
                    assert!(
                        scalaire(normale, dehors) > -1e-7,
                        "la marche {tour}, le trait {trait_} : un côté retourné"
                    );
                }
                trait_ += 1;
                reste = suite;
                // Le plat du bout : son premier sommet est aussi le premier du dernier anneau.
                if est_un_plat(&reste[..COTES - 2], cote) {
                    break;
                }
            }
            reste = &reste[COTES - 2..];
        }
        assert!(reste.is_empty() && trait_ == chaine.len() - 1, "la marche {tour} : tous les traits, une fois");
    }
    assert!(coupes > 500, "les coudes serrés coupent : {coupes}");
}

/// Vrai si ces triangles ferment le bout du trait dont `cote` a les côtés : tous leurs sommets sont ceux de son second anneau.
fn est_un_plat(plat: &[Triangle], cote: &[Triangle]) -> bool {
    let anneau: Vec<[f32; 3]> = cote.chunks(2).map(|paire| paire[1][2]).collect();
    plat.iter().flatten().all(|sommet| anneau.contains(sommet)) && plat.iter().all(|t| t[0] == anneau[0])
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn le_fichier_se_relit() {
    let chaine = [[3.0, 4.0, 5.0], [4.0, 4.25, 5.5], [5.0, 4.0, 6.5]];
    let triangles = tubes(&chaine, RAYON, Place { cote: 0.75, origine: [-4.0, 100.0, 7.0] });
    let octets = [entete(triangles.len() as u32).as_slice(), &fiches(&triangles)].concat();
    assert_eq!(octets.len(), OCTETS_DE_L_ENTETE + OCTETS_PAR_TRIANGLE * triangles.len());
    assert!(!octets.starts_with(b"solid"), "un STL en texte commence par « solid »");
    assert_eq!(lire_stl(&octets), Ok(triangles.clone()), "les mêmes triangles, au bit près");
    for (t, fiche) in triangles.iter().zip(octets[OCTETS_DE_L_ENTETE..].chunks(OCTETS_PAR_TRIANGLE)) {
        let n: Point3d = std::array::from_fn(|k| {
            f64::from(f32::from_le_bytes(fiche[4 * k..4 * k + 4].try_into().expect("quatre octets")))
        });
        let [a, b, c] = t.map(|s| s.map(f64::from));
        let v = vectoriel(moins(b, a), moins(c, a));
        assert!((scalaire(n, n) - 1.0).abs() < 1e-6, "une normale d'unité");
        assert!((scalaire(n, v) / scalaire(v, v).sqrt() - 1.0).abs() < 1e-6, "du bon côté");
        assert_eq!(fiche[48..], [0, 0]);
    }
    // Un triangle sans aire a une normale nulle, pas un nombre qui n'en est pas un.
    assert_eq!(fiches(&[[[1.0; 3]; 3]])[..12], [0; 12]);
}

/// Le nombre de morceaux de la réunion des tubes : deux chaînes sont tenues pour liées si un point de l'une est à moins
/// de `√3/2` rayon d'un trait de l'autre.
fn morceaux(chaines: &[Vec<Point3d>]) -> usize {
    let case = |p: Point3d| p.map(|v| (v * 2.0).floor() as i64);
    let mut pres: BTreeMap<[i64; 3], Vec<(usize, usize)>> = BTreeMap::new();
    for (c, chaine) in chaines.iter().enumerate() {
        for (i, p) in chaine.windows(2).enumerate() {
            let (a, b) = (case(p[0]), case(p[1]));
            let autour = |k: usize| a[k].min(b[k]) - 1..=a[k].max(b[k]) + 1;
            for lieu in autour(0).flat_map(|x| autour(1).map(move |y| (x, y))) {
                for z in autour(2) {
                    pres.entry([lieu.0, lieu.1, z]).or_default().push((c, i));
                }
            }
        }
    }
    let mut chefs: Vec<usize> = (0..chaines.len()).collect();
    fn chef(chefs: &mut [usize], mut i: usize) -> usize {
        while chefs[i] != i {
            chefs[i] = chefs[chefs[i]];
            i = chefs[i];
        }
        i
    }
    for (c, p) in chaines.iter().enumerate().flat_map(|(c, chaine)| chaine.iter().map(move |&p| (c, p))) {
        for &(d, i) in pres.get(&case(p)).into_iter().flatten().filter(|&&(d, _)| d != c) {
            let (a, axe) = (chaines[d][i], moins(chaines[d][i + 1], chaines[d][i]));
            let part = (scalaire(moins(p, a), axe) / scalaire(axe, axe)).clamp(0.0, 1.0);
            let ecart = moins(moins(p, a), axe.map(|v| v * part));
            if scalaire(ecart, ecart) < 0.75 * RAYON * RAYON {
                let (un, deux) = (chef(&mut chefs, c), chef(&mut chefs, d));
                chefs[un.max(deux)] = un.min(deux);
            }
        }
    }
    (0..chefs.len()).filter(|&i| chefs[i] == i).count()
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn les_fichiers_du_champignon_sont_ceux_de_la_reference() {
    let reference = include_str!("../references/colonie-en-stl.txt");
    let stl = include_bytes!("../scenarios/objets/champignon.stl");
    let objet = lire_stl(stl).and_then(|t| decouper(&t, COTE)).expect("le champignon se découpe");
    let pousser = |reglages: &str| {
        let scenario = lire_scenario_colonie3d(&objet.cases.scenario(reglages).expect("des cases")).expect("il se lit");
        let mut colonie = Colonie3d::nouvelle(&scenario, 1).expect("la colonie naît");
        colonie.avancer_n(colonie.duree());
        colonie
    };
    let colonie: Vec<Trait3d> =
        pousser(REGLAGES).segments().iter().map(|s| [[s.x0, s.y0, s.z0], [s.x1, s.y1, s.z1]]).collect();
    let reseau = ecraser(&pousser(REGLAGES_A_ECRASER), HYPHE, EPAISSEUR, DELTA).expect("elle s'écrase").graphe;
    let ecrase: Vec<Trait3d> = reseau
        .poutres
        .iter()
        .map(|p| [p.a, p.b].map(|i| [reseau.noeuds[i].x, reseau.noeuds[i].y, reseau.noeuds[i].z]))
        .collect();
    let place = Place { cote: objet.cote_de_case, origine: [0.0; 3] };
    let mut lignes = reference.lines().filter(|l| !l.starts_with('#'));
    for (nom, traits) in [("colonie", colonie), ("ecrase", ecrase)] {
        let chaines = enchainer(&traits, RAYON);
        assert_eq!(morceaux(&chaines), 1, "{nom} : le fichier est d'un seul tenant");
        let triangles: Vec<Triangle> = chaines.iter().flat_map(|c| tubes(c, RAYON, place)).collect();
        assert!(ferme(&triangles), "{nom} : une arête ouverte");
        let octets = [entete(triangles.len() as u32).as_slice(), &fiches(&triangles)].concat();
        let ligne = format!("{nom} {} {} {}", octets.len(), triangles.len(), sha256_hex(&octets));
        assert_eq!(lignes.next(), Some(ligne.as_str()), "{nom}");
        // La longueur de filament est là, à un centième près : seuls des détails plus petits qu'un tube sont sautés.
        let (donnee, ecrite): (f64, f64) =
            (traits.iter().map(|t| longueur(t)).sum(), chaines.iter().map(|c| longueur(c)).sum());
        assert!((0.99..=1.0 + 1e-12).contains(&(ecrite / donnee)), "{nom} : {ecrite} sur {donnee}");
    }
    assert_eq!(lignes.next(), None);
}
