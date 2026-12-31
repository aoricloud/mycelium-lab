//! Étape 40 : ce que le juge a ajouté (`src/fichier3d.rs`, `src/vitrine_fichier3d.rs`, la page).
//!
//! 1. `un_anneau_est_un_hexagone_regulier_dans_le_plan_du_coude` : sa forme, son plan, son sens, sans torsion ;
//! 2. `loin_ou_minuscule_le_fichier_reste_ferme` : là où un nombre de 32 bits ne garde plus la forme d'un tube, aucune arête
//!    ouverte, aucun nombre qui n'en est pas un ;
//! 3. `les_tubes_du_champignon_se_coupent_vraiment` : d'un seul tenant, par un essai plus strict que celui de
//!    `etape_40_fichier.rs` (un point d'un tube strictement dans un tronçon d'un autre) ;
//! 4. `le_pont_oublie_tout_apres_le_dernier_morceau` ;
//! 5. `la_page_et_le_modele_disent_ce_qui_n_est_pas_promis` ;
//! 6. `la_borne_compte_aussi_les_tours_suivants` : le travail du premier tour et celui des suivants, ensemble ;
//! 7. `la_page_dit_les_tailles_du_modele` ;
//! 8. `l_exemple_ecrit_la_reference_et_pose_le_fichier_sur_l_objet`.

#[path = "etape_13/outils.rs"]
mod outils;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, ecraser};
use mycelium_lab::fichier3d::{COTES, Place, Point3d, RAYON, Trait3d, enchainer, entete, fiches, tubes};
use mycelium_lab::objet3d::{COTE, REGLAGES, REGLAGES_A_ECRASER, Triangle, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::{DELTA, EPAISSEUR};
use mycelium_lab::vitrine_fichier3d::{
    mycelium_fichier_commencer, mycelium_fichier_finir, mycelium_fichier_mot, mycelium_fichier_suite,
    mycelium_fichier_trait,
};
use outils::Hasard;

const ICI: Place = Place { cote: 1.0, origine: [0.0; 3] };

fn moins(a: Point3d, b: Point3d) -> Point3d {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn plus(a: Point3d, b: Point3d) -> Point3d {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn fois(a: Point3d, f: f64) -> Point3d {
    a.map(|v| v * f)
}

fn scalaire(a: Point3d, b: Point3d) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn vectoriel(a: Point3d, b: Point3d) -> Point3d {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norme(a: Point3d) -> f64 {
    scalaire(a, a).sqrt()
}

fn unite(a: Point3d) -> Point3d {
    fois(a, 1.0 / norme(a))
}

fn en_f64(s: [f32; 3]) -> Point3d {
    s.map(f64::from)
}

/// Une direction au hasard.
fn vecteur(h: &mut Hasard) -> Point3d {
    loop {
        let v: Point3d = std::array::from_fn(|_| h.pm());
        if (0.01..1.0).contains(&scalaire(v, v)) {
            return unite(v);
        }
    }
}

/// Une marche de `n` pas, de longueurs `court` à `long`, dont le cap tourne de `raide` au plus.
fn marche(h: &mut Hasard, n: usize, court: f64, long: f64, raide: f64) -> Vec<Point3d> {
    let mut chaine = vec![[16.0; 3]];
    let mut cap = vecteur(h);
    for _ in 0..n {
        cap = unite(plus(cap, fois(vecteur(h), raide)));
        let depart = chaine[chaine.len() - 1];
        chaine.push(plus(depart, fois(cap, court + (long - court) * h.pm().abs())));
    }
    chaine
}

/// Les anneaux d'un tube seul : le premier sommet de chaque paire de triangles d'un côté, puis le dernier anneau.
fn anneaux(triangles: &[Triangle], points: usize) -> Vec<[Point3d; COTES]> {
    assert_eq!(triangles.len(), 2 * (COTES - 2) + 2 * COTES * (points - 1), "un seul tube, sans coupe");
    let cotes = &triangles[COTES - 2..triangles.len() - (COTES - 2)];
    let mut anneaux: Vec<[Point3d; COTES]> =
        cotes.chunks(2 * COTES).map(|c| std::array::from_fn(|i| en_f64(c[2 * i][0]))).collect();
    let dernier = &cotes[cotes.len() - 2 * COTES..];
    anneaux.push(std::array::from_fn(|i| en_f64(dernier[2 * i + 1][2])));
    anneaux
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn un_anneau_est_un_hexagone_regulier_dans_le_plan_du_coude() {
    let mut h = Hasard(4001);
    let pres = 2e-5;
    for tour in 0..300 {
        // Des pas assez longs et des coudes assez doux pour qu'aucun tube ne soit coupé.
        let pas = 2 + h.jusqu_a(10);
        let chaine = marche(&mut h, pas, 0.5, 1.5, [0.0, 0.2, 0.5][tour % 3]);
        let anneaux = anneaux(&tubes(&chaine, RAYON, ICI), chaine.len());
        let caps: Vec<Point3d> = chaine.windows(2).map(|p| unite(moins(p[1], p[0]))).collect();
        let mut avant: Option<Point3d> = None;
        for (i, anneau) in anneaux.iter().enumerate() {
            let (entre, sort) = (caps[i.max(1) - 1], caps[i.min(caps.len() - 1)]);
            let normale = unite(plus(entre, sort));
            let rayons = anneau.map(|s| moins(s, chaine[i]));
            for (j, r) in rayons.iter().enumerate() {
                assert!((norme(*r) - RAYON).abs() < pres, "la marche {tour}, l'anneau {i} : un sommet à {}", norme(*r));
                assert!(scalaire(*r, normale).abs() < pres, "la marche {tour}, l'anneau {i} : hors du plan du coude");
                // Un hexagone régulier : son côté vaut son rayon, et il tourne dans le sens direct autour du cap.
                let suivant = rayons[(j + 1) % COTES];
                assert!(
                    (norme(moins(suivant, *r)) - RAYON).abs() < pres,
                    "la marche {tour}, l'anneau {i} : un côté inégal"
                );
                assert!(scalaire(vectoriel(*r, suivant), normale) > 0.0, "la marche {tour}, l'anneau {i} : à l'envers");
            }
            // Sans torsion : le premier sommet est celui de l'anneau d'avant, ramené dans ce plan.
            if let Some(avant) = avant {
                let ramene = unite(moins(avant, fois(normale, scalaire(avant, normale))));
                assert!(norme(moins(unite(rayons[0]), ramene)) < 2e-4, "la marche {tour}, l'anneau {i} : tordu");
            }
            avant = Some(rayons[0]);
        }
    }
}

/// Le nombre d'arêtes qui ne sont pas parcourues autant de fois dans un sens que dans l'autre.
fn aretes_ouvertes(triangles: &[Triangle]) -> usize {
    let mut comptes: BTreeMap<[[u32; 3]; 2], i32> = BTreeMap::new();
    for t in triangles {
        let s = t.map(|s| s.map(f32::to_bits));
        for i in 0..3 {
            let (a, b) = (s[i], s[(i + 1) % 3]);
            if a != b {
                *comptes.entry([a.min(b), a.max(b)]).or_default() += if a < b { 1 } else { -1 };
            }
        }
    }
    comptes.values().filter(|&&n| n != 0).count()
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn loin_ou_minuscule_le_fichier_reste_ferme() {
    let mut h = Hasard(4002);
    let chaines: Vec<Vec<Point3d>> = (0..200)
        .map(|tour| {
            let pas = 2 + h.jusqu_a(12);
            marche(&mut h, pas, 0.06, 0.6, [0.1, 0.4, 1.0, 3.0][tour % 4])
        })
        .collect();
    // Un objet d'une unité posé à un million ; des cases de 1e-44, plus petites que le plus petit nombre normal de 32 bits ;
    // un objet posé à dix millions de cases ; des cases immenses.
    let places = [
        Place { cote: 1.0 / 32.0, origine: [1e6, -1e6, 1e6] },
        Place { cote: 1e-44, origine: [0.0; 3] },
        Place { cote: 1.0, origine: [1e7; 3] },
        Place { cote: 1e30, origine: [0.0; 3] },
    ];
    for (rang, place) in places.into_iter().enumerate() {
        let triangles: Vec<Triangle> = chaines.iter().flat_map(|c| tubes(c, RAYON, place)).collect();
        assert!(triangles.iter().flatten().flatten().all(|v| v.is_finite()), "la place {rang} : un sommet infini");
        assert_eq!(aretes_ouvertes(&triangles), 0, "la place {rang} : une arête ouverte");
        let octets = fiches(&triangles);
        let mut plats = 0;
        for fiche in octets.chunks(50) {
            let n: Point3d =
                std::array::from_fn(|k| f64::from(f32::from_le_bytes(fiche[4 * k..4 * k + 4].try_into().expect("4"))));
            let longueur = norme(n);
            assert!(longueur == 0.0 || (longueur - 1.0).abs() < 1e-6, "la place {rang} : une normale de {longueur}");
            plats += usize::from(longueur == 0.0);
        }
        // Les trois premières places écrasent des tubes : des triangles sans aire, de normale nulle. La dernière les garde.
        assert_eq!(plats > 0, rang < 3, "la place {rang} : {plats} triangles plats");
        let fichier = [entete(triangles.len() as u32).as_slice(), &octets].concat();
        assert_eq!(lire_stl(&fichier).map(|t| t.len()), Ok(triangles.len()), "la place {rang} : le fichier se relit");
    }
    // À mille cases de zéro, pour des cases d'une unité, aucun triangle n'est plat.
    let triangles: Vec<Triangle> =
        chaines.iter().flat_map(|c| tubes(c, RAYON, Place { cote: 1.0, origine: [1000.0; 3] })).collect();
    let aire = |t: &Triangle| norme(vectoriel(moins(en_f64(t[1]), en_f64(t[0])), moins(en_f64(t[2]), en_f64(t[0]))));
    assert!(triangles.iter().all(|t| aire(t) > 0.0));
}

/// Un tronçon de tube, entre deux anneaux, et la chaîne dont il vient.
struct Troncon {
    chaine: usize,
    cotes: Vec<[Point3d; 3]>,
    bouts: [Point3d; 2],
}

/// Vrai si `p` est strictement dans le tronçon : derrière chacun de ses douze côtés, et entre ses deux anneaux.
fn dedans(t: &Troncon, p: Point3d) -> bool {
    let axe = moins(t.bouts[1], t.bouts[0]);
    let anneau = |i: usize| -> Point3d {
        // La normale du plan d'un anneau, tournée dans le sens de l'axe : trois de ses sommets.
        let s: [Point3d; 3] = std::array::from_fn(|j| if i == 0 { t.cotes[4 * j][0] } else { t.cotes[4 * j + 1][2] });
        let n = vectoriel(moins(s[1], s[0]), moins(s[2], s[0]));
        if scalaire(n, axe) < 0.0 { fois(n, -1.0) } else { n }
    };
    let marge = 1e-9;
    scalaire(moins(p, t.bouts[0]), unite(anneau(0))) > marge
        && scalaire(moins(p, t.bouts[1]), unite(anneau(1))) < -marge
        && t.cotes.iter().all(|&[a, b, c]| scalaire(unite(vectoriel(moins(b, a), moins(c, a))), moins(p, a)) < -marge)
}

/// Le nombre de morceaux de la réunion des tubes, au plus : deux chaînes sont liées si un point de l'une (sur son axe, ou
/// un sommet) est strictement dans un tronçon de l'autre. Deux tubes posés bout à bout sans se couper ne sont pas liés.
fn morceaux_au_plus(chaines: &[Vec<Point3d>]) -> usize {
    let case = |p: Point3d| p.map(|v| v.floor() as i64);
    let mut troncons: Vec<Troncon> = Vec::new();
    for (c, chaine) in chaines.iter().enumerate() {
        let triangles = tubes(chaine, RAYON, ICI);
        // Les côtés, sans les plats : un plat est un éventail de `COTES - 2` triangles de même premier sommet.
        let eventail = |t: &[Triangle]| t.len() >= COTES - 2 && t[..COTES - 2].iter().all(|u| u[0] == t[0][0]);
        let (mut reste, mut trait_) = (triangles.as_slice(), 0);
        while !reste.is_empty() {
            assert!(eventail(reste), "un tube commence par un plat");
            reste = &reste[COTES - 2..];
            loop {
                let (cote, suite) = reste.split_at(2 * COTES);
                troncons.push(Troncon {
                    chaine: c,
                    cotes: cote.iter().map(|t| t.map(en_f64)).collect(),
                    bouts: [chaine[trait_], chaine[trait_ + 1]],
                });
                (reste, trait_) = (suite, trait_ + 1);
                if eventail(reste) {
                    break;
                }
            }
            reste = &reste[COTES - 2..];
        }
        assert_eq!(trait_, chaine.len() - 1);
    }
    let mut pres: BTreeMap<[i64; 3], Vec<usize>> = BTreeMap::new();
    for (i, t) in troncons.iter().enumerate() {
        let sommets = || t.cotes.iter().flatten();
        let bas = case(sommets().fold([f64::INFINITY; 3], |m, p| std::array::from_fn(|k| m[k].min(p[k]))));
        let haut = case(sommets().fold([f64::NEG_INFINITY; 3], |m, p| std::array::from_fn(|k| m[k].max(p[k]))));
        for x in bas[0]..=haut[0] {
            for y in bas[1]..=haut[1] {
                for z in bas[2]..=haut[2] {
                    pres.entry([x, y, z]).or_default().push(i);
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
    for t in &troncons {
        let axe = moins(t.bouts[1], t.bouts[0]);
        let pas = (0.02 / norme(axe)).min(0.5);
        let sur_l_axe = [pas, 0.25, 0.5, 0.75, 1.0 - pas].map(|part| plus(t.bouts[0], fois(axe, part)));
        for p in sur_l_axe.iter().chain(t.cotes.iter().flatten()) {
            for &i in pres.get(&case(*p)).into_iter().flatten() {
                if troncons[i].chaine != t.chaine && dedans(&troncons[i], *p) {
                    let (un, deux) = (chef(&mut chefs, t.chaine), chef(&mut chefs, troncons[i].chaine));
                    chefs[un.max(deux)] = un.min(deux);
                }
            }
        }
    }
    (0..chefs.len()).filter(|&i| chefs[i] == i).count()
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn les_tubes_du_champignon_se_coupent_vraiment() {
    // L'essai lui-même : deux tubes bout à bout, à un dixième de case l'un de l'autre, ne se coupent pas ; deux tubes en
    // croix se coupent.
    let bout_a_bout = [vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], vec![[1.1, 0.0, 0.0], [2.0, 0.0, 0.0]]];
    assert_eq!(morceaux_au_plus(&bout_a_bout), 2);
    let en_croix = [vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], vec![[0.5, -0.5, 0.05], [0.5, 0.5, 0.05]]];
    assert_eq!(morceaux_au_plus(&en_croix), 1);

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
    for (nom, traits) in [("colonie", colonie), ("ecrase", ecrase)] {
        assert_eq!(morceaux_au_plus(&enchainer(&traits, RAYON)), 1, "{nom} : des tubes qui ne se coupent pas");
    }
}

/// Un seul test à la fois se sert du pont, qui est global.
static UN_SEUL: Mutex<()> = Mutex::new(());

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn le_pont_oublie_tout_apres_le_dernier_morceau() {
    let _garde = UN_SEUL.lock().unwrap_or_else(|e| e.into_inner());
    mycelium_fichier_commencer(1.0, 0.0, 0.0, 0.0);
    mycelium_fichier_trait(1.0, 2.0, 3.0, 2.0, 2.5, 3.5);
    mycelium_fichier_trait(2.0, 2.5, 3.5, 3.0, 2.5, 4.5);
    assert!(mycelium_fichier_finir() > 0);
    let mut morceaux = 0;
    while mycelium_fichier_suite() > 0 {
        assert_ne!(mycelium_fichier_mot(0), 0, "un morceau a des mots");
        morceaux += 1;
    }
    assert_eq!(morceaux, 2, "l'en-tête, puis une chaîne");
    // Plus rien : ni mot du dernier morceau, ni morceau, ni trait, ni place.
    assert_eq!(mycelium_fichier_mot(0), 0, "le dernier morceau est oublié");
    assert_eq!(mycelium_fichier_suite(), 84 / 4, "un fichier neuf, vide : son en-tête");
    assert_eq!(mycelium_fichier_mot(20), 0, "aucun triangle");
    assert_eq!(mycelium_fichier_suite(), 0);
    // Sans `finir`, rien n'est rendu que l'en-tête d'un fichier vide.
    mycelium_fichier_commencer(1.0, 0.0, 0.0, 0.0);
    mycelium_fichier_trait(1.0, 2.0, 3.0, 2.0, 2.5, 3.5);
    assert_eq!(mycelium_fichier_suite(), 84 / 4);
    assert_eq!(mycelium_fichier_mot(20), 0);
    assert_eq!(mycelium_fichier_suite(), 0);
}

fn lire(chemin: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin))
        .unwrap_or_else(|e| panic!("{chemin} : {e}"))
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn la_page_et_le_modele_disent_ce_qui_n_est_pas_promis() {
    let html = lire("docs/colonie.html");
    let debut = html.find("id=\"bloc-fichier\" hidden>").expect("le bloc, caché au départ");
    let bloc = &html[debut..debut + html[debut..].find("</section>").expect("sa fin")];
    let bloc = bloc.split_whitespace().collect::<Vec<_>>().join(" ");
    for morceau in
        ["essayé dans Blender, pas à l'impression", "Les tubes se recouvrent : ce n'est pas une seule surface."]
    {
        assert!(bloc.contains(morceau), "le bloc ne dit pas « {morceau} »");
    }
    // La phrase du fichier est annoncée à qui ne voit pas l'écran, et le bouton n'envoie aucun formulaire.
    assert!(bloc.contains("<p class=\"etat\" id=\"etat-fichier\" role=\"status\"></p>"));
    assert!(bloc.contains("<button class=\"principal\" id=\"telecharger\" type=\"button\">"));
    // Rien n'y promet plus : ni l'exactitude, ni l'impression.
    for interdit in ["exact", "imprimable", "prêt à imprimer", "s'imprime"] {
        assert!(!bloc.contains(interdit), "le bloc dit « {interdit} »");
    }
    let modele = lire("MODELE.md");
    let debut = modele.find("\n# La colonie dans un fichier (étape 40, marche 6 de la 3D)\n").expect("la section");
    let section = modele[debut..].split_whitespace().collect::<Vec<_>>().join(" ");
    for phrase in [
        "**L'épaisseur est un choix.**",
        "et non le diamètre d'une hyphe",
        "**Loin de zéro, ou minuscule**",
        "**La borne n'est pas un délai**",
        "le délai de garde de 20 secondes reste la seule borne en temps",
    ] {
        assert!(section.contains(phrase), "la section de l'étape 40 ne dit pas « {phrase} »");
    }
    let code = lire("docs/colonie.js");
    assert!(code.contains("const GARDE_DECOUPE = 20;"), "le délai de garde que la section cite");
}

/// Un pavé fermé, tourné vers le dehors.
fn pave(bas: [f32; 3], haut: [f32; 3]) -> Vec<Triangle> {
    let s = |i: usize| -> [f32; 3] { std::array::from_fn(|k| if i >> k & 1 == 0 { bas[k] } else { haut[k] }) };
    let faces = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
    faces.iter().flat_map(|f| [[s(f[0]), s(f[1]), s(f[2])], [s(f[0]), s(f[2]), s(f[3])]]).collect()
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn la_borne_compte_aussi_les_tours_suivants() {
    // Un grand cube et un petit, loin : deux morceaux. Le grand porte des triangles sans aire, d'un coin à l'autre : ils ne
    // coûtent rien à découper, mais comptent dans le travail, peu au premier tour (le cube n'occupe qu'un quart de la boîte),
    // beaucoup au second (il l'occupe toute).
    let fichier = |plats: usize| {
        let mut triangles = [pave([0.0; 3], [8.0; 3]), pave([24.0, 0.0, 0.0], [26.0, 2.0, 2.0])].concat();
        triangles.extend(std::iter::repeat_n([[0.0; 3], [0.0; 3], [8.0; 3]], plats));
        triangles
    };
    // Sans ces triangles, ou avec 3 000, le grand cube se redécoupe seul : ses cases sont 32 fois plus petites que lui.
    for plats in [0, 3000] {
        let objet = decouper(&fichier(plats), COTE).expect("deux cubes");
        assert_eq!(
            (objet.morceaux, objet.cote_de_case, objet.origine),
            (2, 8.0 / 32.0, [0.0; 3]),
            "{plats} triangles plats"
        );
        assert_eq!(objet.cases.nombre(), 32 * 32 * 32);
    }
    // Avec 4 506, le premier tour et le second dépassent ensemble le milliard, chacun restant dessous : le cube garde sa
    // découpe d'avant, dans la boîte des deux.
    let lourd = fichier(4506);
    assert!(!mycelium_lab::objet3d::trop_long(&lourd, COTE), "le premier tour passe");
    let objet = decouper(&lourd, COTE).expect("deux cubes");
    assert_eq!((objet.morceaux, objet.cote_de_case, objet.origine[0]), (2, 26.0 / 32.0, 0.0));
    assert!(objet.cases.nombre() < 1100, "dix cases de côté, à peu près : {}", objet.cases.nombre());
    // Et 25 000 triangles sans aire de plus, d'un bout à l'autre de la boîte : le premier tour seul est trop long.
    let mut trop = lourd;
    trop.extend(std::iter::repeat_n([[0.0; 3], [0.0; 3], [26.0, 8.0, 8.0]], 25_000));
    assert!(mycelium_lab::objet3d::trop_long(&trop, COTE));
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn la_page_dit_les_tailles_du_modele() {
    // Les six lignes du tableau de `MODELE.md` : la plus petite et la plus grande taille, arrondies, sont celles de la page.
    let modele = lire("MODELE.md");
    let debut = modele.find("\n# La colonie dans un fichier (étape 40, marche 6 de la 3D)\n").expect("la section");
    let tailles: Vec<[f64; 2]> = modele[debut..]
        .lines()
        .filter(|l| {
            ["vase", "anneau", "table", "champignon", "boule", "cube plein"]
                .iter()
                .any(|f| l.starts_with(&format!("| {f} |")))
        })
        .map(|l| {
            let colonnes: Vec<&str> = l.split('|').collect();
            [1, 2].map(|i| {
                let mo = colonnes[i + 1].trim().split(" Mo").next().expect("une taille");
                mo.replace(',', ".").parse::<f64>().unwrap_or_else(|_| panic!("« {mo} » dans « {l} »"))
            })
        })
        .collect();
    assert_eq!(tailles.len(), 6, "six formes");
    let bornes = |i: usize| {
        let (bas, haut) = tailles.iter().fold((f64::INFINITY, 0.0f64), |(b, h), t| (b.min(t[i]), h.max(t[i])));
        format!("de {} à {} Mo", bas.round(), haut.round())
    };
    let phrase = format!(
        "le fichier fait {} pour la colonie qui remplit l'objet, {} pour le réseau écrasé",
        bornes(0),
        bornes(1)
    );
    let html = lire("docs/colonie.html").split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(html.contains(&phrase), "la page ne dit pas « {phrase} »");
}

/// Le binaire de l'exemple `colonie_en_stl`, reconstruit s'il n'est plus celui du code : `cargo test --test …` ne le refait pas.
fn exemple() -> std::path::PathBuf {
    let test = std::env::current_exe().expect("le chemin du binaire de test");
    let profil = test.parent().and_then(Path::parent).expect("target/<profil>/deps/…").to_path_buf();
    let binaire = profil.join("examples").join(format!("colonie_en_stl{}", std::env::consts::EXE_SUFFIX));
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let mut commande = std::process::Command::new(cargo);
    commande.args(["build", "--quiet", "--example", "colonie_en_stl"]).current_dir(env!("CARGO_MANIFEST_DIR"));
    if profil.file_name().is_some_and(|n| n == "release") {
        commande.arg("--release");
    }
    assert!(commande.status().expect("cargo se lance").success(), "cargo build --example colonie_en_stl a échoué");
    binaire
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn l_exemple_ecrit_la_reference_et_pose_le_fichier_sur_l_objet() {
    let lancer = |args: &[&str]| {
        let sortie = std::process::Command::new(exemple())
            .args(args)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("l'exemple se lance");
        assert!(sortie.status.success(), "{}", String::from_utf8_lossy(&sortie.stderr));
        String::from_utf8(sortie.stdout).expect("du texte").replace("\r\n", "\n")
    };
    // Sans argument : le fichier de référence, tel quel.
    assert_eq!(lancer(&[]), lire("references/colonie-en-stl.txt").replace("\r\n", "\n"));
    // Avec un objet : le réseau écrasé du champignon, posé sur le champignon de son fichier, et non à l'origine.
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join("etape_40_tenue");
    std::fs::create_dir_all(&dossier).expect("le dossier de test se crée");
    let fichier = dossier.join("ecrase.stl");
    let dit = lancer(&["scenarios/objets/champignon.stl", "1", "ecrase", fichier.to_str().expect("un chemin")]);
    let reference = lire("references/colonie-en-stl.txt");
    let attendus = reference.lines().find_map(|l| l.strip_prefix("ecrase ")).expect("la ligne du réseau écrasé");
    let attendus: usize = attendus.split(' ').nth(1).expect("ses triangles").parse().expect("un nombre");
    assert_eq!(dit.trim(), format!("{attendus} triangles"));
    let tubes = lire_stl(&std::fs::read(&fichier).expect("le fichier est écrit")).expect("un STL");
    assert_eq!(tubes.len(), attendus);
    let stl = include_bytes!("../scenarios/objets/champignon.stl");
    let surface = lire_stl(stl).expect("le champignon");
    let cote = decouper(&surface, COTE).expect("il se découpe").cote_de_case;
    let boite = |t: &[Triangle]| {
        t.iter().flatten().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(b, h), s| {
            (std::array::from_fn(|k| b[k].min(f64::from(s[k]))), std::array::from_fn(|k| h[k].max(f64::from(s[k]))))
        })
    };
    let ((bas, haut), (bas_o, haut_o)) = (boite(&tubes), boite(&surface));
    assert!(bas_o[0] < -20.0 && haut_o[0] > 20.0, "le champignon de ce fichier est autour de zéro");
    for k in 0..3 {
        assert!((bas[k] - bas_o[k]).abs() < 1.5 * cote && (haut[k] - haut_o[k]).abs() < 1.5 * cote, "l'axe {k}");
    }
}
