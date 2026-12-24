//! Étape 34 : `face_touchee_3d`, la première face que touche un segment quand le dehors du cube compte comme bloqué.
//!
//! 1. `chaque_face_du_cube_se_touche_dans_les_deux_sens` : les six faces, une arrivée posée exactement sur chacune (la
//!    face haute est dehors, la face basse dedans), un pas de plusieurs cases ;
//! 2. `la_premiere_face_franchie_l_emporte_et_l_egalite_suit_x_y_z` : une arrivée qui sort par deux ou trois faces ;
//! 3. `un_obstacle_d_avant_le_bord_l_emporte` : un obstacle touché avant la sortie donne sa face, un obstacle que le
//!    segment ne touche pas ne compte pas ;
//! 4. `dans_le_cube_c_est_l_axe_de_traverser_3d` et
//! 5. `au_bord_c_est_l_axe_de_traverser_3d_dans_un_cube_entoure_de_cases_bloquees` : l'oracle, `traverser_3d` tel qu'il
//!    est depuis l'étape 23, sur des segments au hasard dont les coordonnées sont des seizièmes de case : les décalages et
//!    les différences s'y calculent sans arrondi, les passages exacts par une arête ou un coin y sont fréquents, et décaler
//!    le cube ne change rien ;
//! 6. `dans_un_cube_vide_c_est_la_face_du_plus_petit_parametre` : un second témoin, en entiers, qui n'emploie pas le parcours
//!    des cases : la face la plus tôt franchie le long du segment ;
//! 7. `avec_des_obstacles_c_est_la_face_d_un_calcul_en_entiers` : un troisième témoin, en entiers lui aussi, obstacles
//!    compris : les instants où le segment franchit les plans entiers, triés comme des fractions. Le témoin 5 partage le
//!    parcours des cases avec `face_touchee_3d`, et une faute commune lui échapperait ; pas à celui-ci.
//!
//! Aucune fonction de `f64` interdite.

use mycelium_lab::alea::Alea;
use mycelium_lab::contact3d::{Axe3d, Contact3d, Traversee3d, face_touchee_3d, traverser_3d};
use mycelium_lab::substrat3d::Substrat3d;

/// Un point, ou un vecteur, de l'espace.
type Point = (f64, f64, f64);

/// Un substrat sans diffusion, où chaque case de `bloquees` est bloquée.
fn substrat(cotes: (usize, usize, usize), bloquees: &[(usize, usize, usize)]) -> Substrat3d {
    let mut substrat = Substrat3d::nouveau(cotes.0, cotes.1, cotes.2, 0.0, 1.0, 1.0).expect("un substrat se construit");
    for &(x, y, z) in bloquees {
        substrat.bloquer(x, y, z, x, y, z);
    }
    substrat
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn chaque_face_du_cube_se_touche_dans_les_deux_sens() {
    let cube = substrat((4, 5, 6), &[]);
    let centre = (1.5, 2.5, 3.5);
    let cas: [(&str, Point, Option<Axe3d>); 17] = [
        ("x en montant", (4.25, 2.5, 3.5), Some(Axe3d::X)),
        ("x en descendant", (-0.25, 2.5, 3.5), Some(Axe3d::X)),
        ("y en montant", (1.5, 5.25, 3.5), Some(Axe3d::Y)),
        ("y en descendant", (1.5, -0.25, 3.5), Some(Axe3d::Y)),
        ("z en montant", (1.5, 2.5, 6.25), Some(Axe3d::Z)),
        ("z en descendant", (1.5, 2.5, -0.25), Some(Axe3d::Z)),
        ("posée sur la face haute de x : dehors", (4.0, 2.5, 3.5), Some(Axe3d::X)),
        ("posée sur la face haute de y : dehors", (1.5, 5.0, 3.5), Some(Axe3d::Y)),
        ("posée sur la face haute de z : dehors", (1.5, 2.5, 6.0), Some(Axe3d::Z)),
        ("posée sur la face basse de x : dedans", (0.0, 2.5, 3.5), None),
        ("posée sur la face basse de y : dedans", (1.5, 0.0, 3.5), None),
        ("posée sur la face basse de z : dedans", (1.5, 2.5, 0.0), None),
        ("juste sous la face haute de x : dedans", (3.9375, 2.5, 3.5), None),
        ("très loin en x", (1e6, 2.5, 3.5), Some(Axe3d::X)),
        ("très loin en y, vers le haut", (1.5, 1e300, 3.5), Some(Axe3d::Y)),
        ("très loin en z, vers le bas", (1.5, 2.5, -1e300), Some(Axe3d::Z)),
        ("sur place", centre, None),
    ];
    for (nom, arrivee, attendu) in cas {
        assert_eq!(face_touchee_3d(&cube, centre, arrivee), attendu, "{nom}");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_premiere_face_franchie_l_emporte_et_l_egalite_suit_x_y_z() {
    let cube = substrat((4, 4, 4), &[]);
    let cas: [(&str, Point, Point, Axe3d); 11] = [
        ("x puis z", (3.75, 1.5, 3.25), (4.5, 1.5, 4.25), Axe3d::X),
        ("z puis x", (3.25, 1.5, 3.75), (4.25, 1.5, 4.5), Axe3d::Z),
        ("y puis x", (0.75, 0.25, 1.5), (-0.25, -0.5, 1.5), Axe3d::Y),
        ("les trois, z d'abord", (3.25, 3.5, 3.875), (4.25, 4.5, 4.875), Axe3d::Z),
        ("les trois, y d'abord", (3.25, 0.125, 3.5), (4.25, -0.875, 4.5), Axe3d::Y),
        ("égalité de x et y : x", (3.5, 3.5, 1.5), (4.5, 4.5, 1.5), Axe3d::X),
        ("égalité de y et z : y", (1.5, 3.5, 3.5), (1.5, 4.5, 4.5), Axe3d::Y),
        ("égalité de x et z, vers le bas : x", (0.5, 1.5, 0.5), (-0.5, 1.5, -0.5), Axe3d::X),
        ("égalité des trois : x", (3.5, 3.5, 3.5), (4.5, 4.5, 4.5), Axe3d::X),
        ("égalité de x vers le bas et z vers le haut : z", (0.5, 1.5, 3.5), (-0.5, 1.5, 4.5), Axe3d::Z),
        ("égalité de x et y vers le bas, z vers le haut : z", (0.5, 0.5, 3.5), (-0.5, -0.5, 4.5), Axe3d::Z),
    ];
    for (nom, depart, arrivee, attendu) in cas {
        assert_eq!(face_touchee_3d(&cube, depart, arrivee), Some(attendu), "{nom}");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn un_obstacle_d_avant_le_bord_l_emporte() {
    // Une case bloquée contre la face haute de z : le segment entre dans elle par x, puis sortirait par z.
    let cube = substrat((4, 4, 4), &[(2, 1, 3)]);
    let axe = |depart, arrivee| face_touchee_3d(&cube, depart, arrivee);
    assert_eq!(axe((1.75, 1.5, 3.25), (2.75, 1.5, 4.25)), Some(Axe3d::X), "l'obstacle, puis le bord : l'obstacle");
    assert_eq!(axe((1.25, 1.5, 3.75), (2.25, 1.5, 4.75)), Some(Axe3d::Z), "le bord d'abord : le bord");
    assert_eq!(axe((1.5, 2.5, 3.5), (1.5, 2.5, 4.5)), Some(Axe3d::Z), "l'obstacle à côté ne compte pas");
    assert_eq!(axe((1.5, 1.5, 3.5), (2.5, 1.5, 3.5)), Some(Axe3d::X), "l'obstacle seul, sans sortir");
    assert_eq!(axe((1.5, 1.5, 2.5), (2.5, 1.5, 2.5)), None, "ni l'un ni l'autre");
}

/// Une coordonnée au hasard, en seizièmes de case, de `de` à `a` compris.
fn seizieme(alea: &mut Alea, de: i64, a: i64) -> f64 {
    let n = (a - de) * 16;
    (de * 16 + (alea.suivant() % (n as u64 + 1)) as i64) as f64 / 16.0
}

/// Les cases bloquées au hasard d'un petit cube : une sur six.
fn cases_au_hasard(alea: &mut Alea, cotes: (usize, usize, usize)) -> Vec<(usize, usize, usize)> {
    let mut cases = Vec::new();
    for z in 0..cotes.2 {
        for y in 0..cotes.1 {
            for x in 0..cotes.0 {
                if alea.suivant().is_multiple_of(6) {
                    cases.push((x, y, z));
                }
            }
        }
    }
    cases
}

/// L'axe du contact, s'il y en a un.
fn axe_du_contact(traversee: Traversee3d) -> Option<Axe3d> {
    match traversee {
        Traversee3d::Contact(Contact3d { axe, .. }) => Some(axe),
        Traversee3d::Libre => None,
        autre => panic!("un départ libre et deux points du cube : {autre:?}"),
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn dans_le_cube_c_est_l_axe_de_traverser_3d() {
    let mut alea = Alea::new(34);
    let (mut libres, mut contacts) = (0u32, 0u32);
    for _ in 0..60 {
        let bloquees = cases_au_hasard(&mut alea, (4, 5, 3));
        let cube = substrat((4, 5, 3), &bloquees);
        for _ in 0..500 {
            // Une coordonnée sur seize fois son côté tomberait sur la face haute, hors du cube : on l'écarte.
            let point = |alea: &mut Alea| (seizieme(alea, 0, 4), seizieme(alea, 0, 5), seizieme(alea, 0, 3));
            let (depart, arrivee) = (point(&mut alea), point(&mut alea));
            let dedans = |p: Point| p.0 < 4.0 && p.1 < 5.0 && p.2 < 3.0;
            if !dedans(depart) || !dedans(arrivee) {
                continue;
            }
            if cube.est_bloquee(depart.0 as usize, depart.1 as usize, depart.2 as usize) {
                continue;
            }
            let attendu = axe_du_contact(traverser_3d(&cube, depart, arrivee));
            assert_eq!(face_touchee_3d(&cube, depart, arrivee), attendu, "{depart:?} → {arrivee:?}, {bloquees:?}");
            match attendu {
                Some(_) => contacts += 1,
                None => libres += 1,
            }
        }
    }
    assert!(libres > 3000 && contacts > 3000, "des deux sortes de segments : {libres} libres, {contacts} contacts");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn au_bord_c_est_l_axe_de_traverser_3d_dans_un_cube_entoure_de_cases_bloquees() {
    let mut alea = Alea::new(35);
    let cotes = (4usize, 5usize, 3usize);
    let (mut par_le_bord, mut par_un_obstacle) = ([0u32; 3], 0u32);
    for _ in 0..80 {
        let bloquees = cases_au_hasard(&mut alea, cotes);
        let cube = substrat(cotes, &bloquees);
        // Le même cube au milieu d'un plus grand, entouré de deux couches de cases bloquées.
        let mut entoure = substrat((cotes.0 + 4, cotes.1 + 4, cotes.2 + 4), &[]);
        for z in 0..cotes.2 + 4 {
            for y in 0..cotes.1 + 4 {
                for x in 0..cotes.0 + 4 {
                    let dedans =
                        (2..cotes.0 + 2).contains(&x) && (2..cotes.1 + 2).contains(&y) && (2..cotes.2 + 2).contains(&z);
                    if !dedans || bloquees.contains(&(x - 2, y - 2, z - 2)) {
                        entoure.bloquer(x, y, z, x, y, z);
                    }
                }
            }
        }
        for _ in 0..2000 {
            let depart = (seizieme(&mut alea, 0, 4), seizieme(&mut alea, 0, 5), seizieme(&mut alea, 0, 3));
            if depart.0 >= 4.0 || depart.1 >= 5.0 || depart.2 >= 3.0 {
                continue;
            }
            if cube.est_bloquee(depart.0 as usize, depart.1 as usize, depart.2 as usize) {
                continue;
            }
            let arrivee = (seizieme(&mut alea, -2, 6), seizieme(&mut alea, -2, 7), seizieme(&mut alea, -2, 5));
            let deux = |p: Point| (p.0 + 2.0, p.1 + 2.0, p.2 + 2.0);
            let attendu = traverser_3d(&entoure, deux(depart), deux(arrivee));
            assert_eq!(
                face_touchee_3d(&cube, depart, arrivee),
                axe_du_contact(attendu),
                "{depart:?} → {arrivee:?}, {bloquees:?}"
            );
            if let Traversee3d::Contact(Contact3d { case: (x, y, z), axe, .. }) = attendu {
                let dedans =
                    (2..cotes.0 + 2).contains(&x) && (2..cotes.1 + 2).contains(&y) && (2..cotes.2 + 2).contains(&z);
                if dedans { par_un_obstacle += 1 } else { par_le_bord[axe.rang()] += 1 }
            }
        }
    }
    assert!(par_le_bord.iter().all(|&n| n > 5000), "des sorties par chaque axe : {par_le_bord:?}");
    assert!(par_un_obstacle > 5000, "des obstacles touchés avant la sortie : {par_un_obstacle}");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn dans_un_cube_vide_c_est_la_face_du_plus_petit_parametre() {
    // Tout en seizièmes de case, en entiers. Une coordonnée qui va de `a` à `b` quitte `[0, cote)` par la face basse après
    // la part a / (a − b) du chemin (le bord 0 est dedans), par la face haute dès la part (cote − a) / (b − a) (le bord
    // `cote` est dehors). La plus petite part l'emporte ; à égalité, une face haute, puis le premier axe.
    let mut alea = Alea::new(36);
    let cotes = [4 * 16i64, 5 * 16, 3 * 16];
    let cube = substrat((4, 5, 3), &[]);
    let (mut sorties, mut egalites) = ([0u32; 4], 0u32);
    for _ in 0..200_000 {
        let depart = cotes.map(|cote| (alea.suivant() % cote as u64) as i64);
        let arrivee = cotes.map(|cote| (alea.suivant() % (cote + 65) as u64) as i64 - 32);
        // (numérateur, dénominateur, 0 pour une face haute et 1 pour une basse, axe) de chaque sortie.
        let mut parts: Vec<(i64, i64, u8, usize)> = Vec::new();
        for axe in 0..3 {
            let (a, b) = (depart[axe], arrivee[axe]);
            if b < 0 {
                parts.push((a, a - b, 1, axe));
            } else if b >= cotes[axe] {
                parts.push((cotes[axe] - a, b - a, 0, axe));
            }
        }
        let premiere = parts.iter().copied().reduce(|p, q| {
            let (pq, qp) = (p.0 * q.1, q.0 * p.1);
            egalites += u32::from(pq == qp);
            if (qp, q.2, q.3) < (pq, p.2, p.3) { q } else { p }
        });
        let point = |p: [i64; 3]| (p[0] as f64 / 16.0, p[1] as f64 / 16.0, p[2] as f64 / 16.0);
        let attendu = premiere.map(|(_, _, _, axe)| Axe3d::TOUS[axe]);
        assert_eq!(
            face_touchee_3d(&cube, point(depart), point(arrivee)),
            attendu,
            "{depart:?} → {arrivee:?} (seizièmes)"
        );
        sorties[parts.len()] += 1;
    }
    assert!(sorties.iter().all(|&n| n > 1000), "aucune, une, deux et trois faces franchies : {sorties:?}");
    assert!(egalites > 200, "des égalités exactes : {egalites}");
}

/// La face que touche un segment, refaite en entiers, sans le parcours des cases du dépôt. Les points sont en seizièmes de
/// case ; `bloquee` dit si une case est bloquée. Une coordonnée qui monte entre dans la case `k` à l'instant où elle vaut
/// `k` ; une coordonnée qui descend quitte la case `k` juste après cet instant. À un même instant, les montées d'abord. La
/// face est le premier axe dont le franchissement seul mène à une case bloquée, à défaut le premier axe franchi.
fn face_en_entiers(bloquee: impl Fn([i64; 3]) -> bool, depart: [i64; 3], arrivee: [i64; 3]) -> Option<usize> {
    // (numérateur, dénominateur, 0 en montant et 1 en descendant, axe) de chaque franchissement, dans l'ordre du segment.
    let mut passages: Vec<(i64, i64, u8, usize)> = Vec::new();
    for axe in 0..3 {
        let (a, b) = (depart[axe], arrivee[axe]);
        for k in (a.div_euclid(16) + 1)..=b.div_euclid(16) {
            passages.push((16 * k - a, b - a, 0, axe));
        }
        for k in (b.div_euclid(16)..=a.div_euclid(16)).rev().filter(|k| 16 * k > b) {
            passages.push((a - 16 * k, a - b, 1, axe));
        }
    }
    let instant = |p: &(i64, i64, u8, usize), q: &(i64, i64, u8, usize)| (p.0 * q.1).cmp(&(q.0 * p.1));
    passages.sort_by(|p, q| instant(p, q).then(p.2.cmp(&q.2)));
    let mut case = depart.map(|v| v.div_euclid(16));
    for ensemble in passages.chunk_by(|p, q| instant(p, q).is_eq()) {
        let avant = case;
        for sens in ensemble.chunk_by(|p, q| p.2 == q.2) {
            for &(_, _, descente, axe) in sens {
                case[axe] += if descente == 0 { 1 } else { -1 };
            }
            if bloquee(case) {
                let franchis = || (0..3).filter(|&axe| case[axe] != avant[axe]);
                let seul = |axe: &usize| {
                    let mut voisine = avant;
                    voisine[*axe] = case[*axe];
                    bloquee(voisine)
                };
                return franchis().find(seul).or_else(|| franchis().next());
            }
        }
    }
    None
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn avec_des_obstacles_c_est_la_face_d_un_calcul_en_entiers() {
    let mut alea = Alea::new(37);
    let cotes = [4i64, 5, 3];
    let (mut par_le_bord, mut par_un_obstacle, mut libres, mut dedans_juges) = (0u32, 0u32, 0u32, 0u32);
    for _ in 0..80 {
        let bloquees = cases_au_hasard(&mut alea, (4, 5, 3));
        let cube = substrat((4, 5, 3), &bloquees);
        let hors = |c: [i64; 3]| (0..3).any(|axe| !(0..cotes[axe]).contains(&c[axe]));
        let obstacle = |c: [i64; 3]| !hors(c) && bloquees.contains(&(c[0] as usize, c[1] as usize, c[2] as usize));
        for _ in 0..2000 {
            let depart = cotes.map(|cote| (alea.suivant() % (16 * cote) as u64) as i64);
            let arrivee = cotes.map(|cote| (alea.suivant() % (16 * cote + 65) as u64) as i64 - 32);
            if obstacle(depart.map(|v| v.div_euclid(16))) {
                continue;
            }
            let point = |p: [i64; 3]| (p[0] as f64 / 16.0, p[1] as f64 / 16.0, p[2] as f64 / 16.0);
            let attendu = face_en_entiers(|c| hors(c) || obstacle(c), depart, arrivee);
            assert_eq!(
                face_touchee_3d(&cube, point(depart), point(arrivee)),
                attendu.map(|axe| Axe3d::TOUS[axe]),
                "{depart:?} → {arrivee:?} (seizièmes), {bloquees:?}"
            );
            let sans_le_bord = face_en_entiers(obstacle, depart, arrivee);
            match (attendu, sans_le_bord) {
                (None, _) => libres += 1,
                (Some(_), None) => par_le_bord += 1,
                (Some(_), Some(_)) => par_un_obstacle += 1,
            }
            // Dans le cube fermé, où le bord ne compte pas, `traverser_3d` garde la même face.
            if (0..3).all(|axe| (0..=16 * cotes[axe]).contains(&arrivee[axe])) {
                let axe = axe_du_contact(traverser_3d(&cube, point(depart), point(arrivee)));
                assert_eq!(axe, sans_le_bord.map(|axe| Axe3d::TOUS[axe]), "{depart:?} → {arrivee:?}, {bloquees:?}");
                dedans_juges += 1;
            }
        }
    }
    let comptes = [par_le_bord, par_un_obstacle, libres, dedans_juges];
    assert!(comptes.iter().all(|&n| n > 5000), "par le bord, un obstacle, libres, dans le cube : {comptes:?}");
}
