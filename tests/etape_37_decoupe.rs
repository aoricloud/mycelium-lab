//! Étape 37 : la découpe d'un objet en cases (`objet3d::decouper`), contre une règle refaite ici autrement.
//!
//! 1. `un_pave_donne_ses_cases` : un pavé aligné sur les cases, plein, à trois échelles et à trois places, et ses dimensions ;
//! 2. `une_reunion_de_tetraedres_est_celle_qu_on_recompte` : des tétraèdres au hasard qui se recouvrent ; chaque point
//!    d'essai est jugé ici par des volumes signés, sans droite ni traversée ;
//!    puis `le_plus_grand_morceau_se_decoupe_seul_a_la_taille_de_la_boite` : une planche de plusieurs pièces ;
//! 3. `tourner_l_objet_tourne_ses_cases` : les trois axes jouent le même rôle ;
//! 4. `une_surface_interieure_creuse_l_objet` ;
//! 5. `une_paroi_d_un_cinquieme_de_case_reste_entiere` : droite, à toute place dans la case, puis penchée de douze façons ;
//!    une plus mince peut se perdre ;
//! 6. `une_surface_fermee_ne_laisse_aucun_doute` : même quand des droites passent par des arêtes et des sommets ;
//! 7. `un_trou_ou_un_triangle_retourne_se_voit_et_se_rattrape` ;
//! 8. `une_surface_trop_ouverte_est_refusee`, et un objet plat aussi ;
//! 9. `le_champignon_garde_ses_cases` : les nombres et l'empreinte de l'exemple de la page.

#[path = "etape_13/outils.rs"]
mod outils;
#[path = "etape_37/solides.rs"]
mod solides;

use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::objet3d::{COTE, Cases, DOUTE_MAX, ErreurObjet, Objet, decouper, lire_stl};
use outils::Hasard;
use solides::{COTE_GRILLE, P, T, cases_de, dans_le_tetraedre, en_f32, pave, retourner, tetraedre};

fn decoupe(triangles: &[T]) -> Objet {
    decouper(&en_f32(triangles), COTE).unwrap_or_else(|e| panic!("l'objet se découpe : {e:?}"))
}

fn dimensions(cases: &Cases) -> [usize; 3] {
    [cases.largeur, cases.hauteur, cases.profondeur]
}

/// Des tétraèdres au hasard dans la boîte, le premier la touchant sur ses six faces ; aucun n'est trop plat.
fn tetraedres(h: &mut Hasard, nombre: usize) -> Vec<[P; 4]> {
    let m = COTE_GRILLE;
    let mut liste = vec![[[0, 0, 0], [m, m, 0], [m, 0, m], [0, m, m]]];
    while liste.len() < nombre {
        let t: [P; 4] = std::array::from_fn(|_| std::array::from_fn(|_| h.jusqu_a(m as usize + 1) as i64));
        if volume_en_cases(t) > 200 {
            liste.push(t);
        }
    }
    liste
}

fn volume_en_cases(t: [P; 4]) -> i64 {
    solides::volume(t).abs() / 6 / (1024 * 1024 * 1024)
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_pave_donne_ses_cases() {
    for (taille, boite) in [([32, 16, 8], [32, 16, 8]), ([5, 32, 32], [5, 32, 32]), ([1, 1, 32], [1, 1, 32])] {
        for (echelle, place) in [(1.0f32, [0.0f32; 3]), (0.0625, [-3.0, 100.0, 0.5]), (4096.0, [1e6, -1e6, 8192.0])] {
            let triangles: Vec<_> = en_f32(&pave([0; 3], taille))
                .into_iter()
                .map(|t| t.map(|p| std::array::from_fn(|k| p[k] * echelle + place[k])))
                .collect();
            let objet = decouper(&triangles, COTE).expect("le pavé se découpe");
            assert_eq!(dimensions(&objet.cases), boite, "échelle {echelle}");
            assert!(objet.cases.libres.iter().all(|&libre| libre), "le pavé est plein");
            assert_eq!(objet.cote_de_case, f64::from(echelle), "une case vaut une unité, à l'échelle");
            assert_eq!((objet.triangles, objet.aretes_ouvertes, objet.points_douteux), (12, 0, 0));
            assert_eq!(objet.points_dedans, 512 * boite.iter().product::<usize>());
            assert_eq!(objet.morceaux, 1);
        }
    }
    // Un côté qui ne tombe pas juste prend une case de plus, et l'objet y est centré : ses deux bouts sont pris.
    let objet = decoupe(&pave([0; 3], [COTE_GRILLE, 10 * 1024 + 600, 1024]));
    assert_eq!(dimensions(&objet.cases), [32, 11, 1]);
    assert_eq!(objet.cases.nombre(), 32 * 11);
    // Un côté demandé plus petit : l'objet a moins de cases.
    let objet = decouper(&en_f32(&pave([0; 3], [32, 16, 8])), 16).expect("en 16 cases");
    assert_eq!((dimensions(&objet.cases), objet.cote_de_case), ([16, 8, 4], 2.0));
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn une_reunion_de_tetraedres_est_celle_qu_on_recompte() {
    let mut h = Hasard(3702);
    let (mut recouvertes, mut entiers) = (0, 0);
    for essai in 0..12 {
        let liste = tetraedres(&mut h, 1 + essai % 4);
        let triangles: Vec<T> = liste.iter().flat_map(|&t| tetraedre(t)).collect();
        // Le premier tétraèdre a ses sommets sur des coins : un point d'essai n'est sur aucune de ses faces, ni, par
        // chance, sur celles des autres (vérifié ici).
        let dedans = |q: P| {
            let n = liste.iter().filter(|&&t| dans_le_tetraedre(t, q).expect("aucun point n'est sur une face")).count();
            n > 0
        };
        let attendues = Cases { largeur: 32, hauteur: 32, profondeur: 32, libres: cases_de([32; 3], dedans) };
        let (attendues, morceaux) = attendues.plus_grand_morceau().expect("des cases");
        let objet = decoupe(&triangles);
        assert_eq!((objet.aretes_ouvertes, objet.points_douteux), (0, 0), "essai {essai} : la surface est fermée");
        assert_eq!(objet.morceaux, morceaux, "essai {essai}");
        // S'il y a plusieurs morceaux, le plus grand se redécoupe, plus gros : c'est un autre test.
        if morceaux == 1 {
            assert_eq!(objet.cases, attendues, "essai {essai} : les cases");
            entiers += 1;
        }
        recouvertes += usize::from(liste.len() > 1);
    }
    assert!(
        recouvertes >= 8 && entiers >= 8,
        "des solides se recouvrent ({recouvertes}), d'un seul tenant ({entiers})"
    );
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn le_plus_grand_morceau_se_decoupe_seul_a_la_taille_de_la_boite() {
    let mut h = Hasard(3708);
    // Une planche : un petit pavé, un moyen, et un solide fait de deux tétraèdres qui se recouvrent, chacun à part.
    let c = 100;
    let grand: Vec<T> = [
        [[0, 0, 0], [9 * c, 0, 0], [0, 9 * c, 0], [0, 0, 9 * c]],
        [[c, c, c], [8 * c, 2 * c, 0], [2 * c, 8 * c, 0], [2 * c, 2 * c, 12 * c]],
    ]
    .iter()
    .flat_map(|&t| tetraedre(t))
    .collect();
    let seul = decoupe(&grand);
    assert_eq!(seul.morceaux, 1);
    let mut planche = pave([100 * c, 0, 0], [103 * c, 3 * c, 3 * c]);
    planche.extend(grand.iter().copied());
    planche.extend(pave([0, 60 * c, 0], [4 * c, 64 * c, 4 * c]));
    // L'ordre des triangles n'y change rien.
    for _ in 0..3 {
        let objet = decoupe(&planche);
        assert_eq!((objet.triangles, objet.morceaux, objet.aretes_ouvertes), (32, 3, 0));
        assert!(objet.cases == seul.cases, "les cases du grand morceau, découpé seul");
        assert_eq!(objet.cote_de_case, seul.cote_de_case);
        for i in (1..planche.len()).rev() {
            planche.swap(i, h.jusqu_a(i + 1));
        }
    }
    // Un trou au plancher du grand morceau, et une arête ouverte ailleurs : les arêtes sont celles du fichier entier.
    let rang = planche.iter().position(|t| *t == grand[0]).expect("un triangle du plancher");
    planche.remove(rang);
    let petit = planche.iter().position(|t| t.iter().all(|p| p[0] >= 100 * c)).expect("un triangle du petit");
    planche.remove(petit);
    let troue = decoupe(&planche);
    assert_eq!((troue.aretes_ouvertes, troue.morceaux), (6, 3));
    assert!(troue.cases == seul.cases, "les mêmes cases, malgré le trou");
    // Deux blocs reliés par un fil trop mince pour une case. Le fil a un bout dans le bloc gardé : il reste avec lui, et le bloc
    // ne grossit que de ce que l'autre bloc prenait de place. L'objet redécoupé est celui du bloc et du fil seuls.
    let mut haltere = pave([0; 3], [4096; 3]);
    haltere.extend(pave([4000, 2000, 2000], [28_800, 2020, 2020]));
    let sans_l_autre = decoupe(&haltere);
    haltere.extend(pave([28_672, 0, 0], [COTE_GRILLE, 4096, 4096]));
    let objet = decoupe(&haltere);
    assert_eq!((objet.morceaux, objet.cases.nombre(), objet.cote_de_case), (2, 5 * 5 * 5, 900.0));
    assert!(objet.cases == sans_l_autre.cases, "le bloc et son fil");
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn tourner_l_objet_tourne_ses_cases() {
    let mut h = Hasard(3703);
    let liste = tetraedres(&mut h, 3);
    let triangles: Vec<T> = liste.iter().flat_map(|&t| tetraedre(t)).collect();
    let droit = decoupe(&triangles);
    // x prend la place de y, y celle de z, z celle de x : le sens des triangles reste le même.
    let tournes: Vec<T> = triangles.iter().map(|t| t.map(|[x, y, z]| [z, x, y])).collect();
    let tourne = decoupe(&tournes);
    let [l, p, n] = dimensions(&droit.cases);
    assert_eq!(dimensions(&tourne.cases), [n, l, p]);
    for z in 0..n {
        for y in 0..p {
            for x in 0..l {
                let (avant, apres) = ((z * p + y) * l + x, (y * l + x) * n + z);
                assert_eq!(droit.cases.libres[avant], tourne.cases.libres[apres], "la case ({x}, {y}, {z})");
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn une_surface_interieure_creuse_l_objet() {
    let c = 1024;
    let mut triangles = pave([0; 3], [32 * c, 20 * c, 12 * c]);
    let plein = decoupe(&triangles).cases.nombre();
    // Un vide de 10 × 6 × 4 cases, dont la surface regarde le vide.
    triangles.extend(retourner(&pave([8 * c, 7 * c, 4 * c], [18 * c, 13 * c, 8 * c])));
    let creux = decoupe(&triangles);
    assert_eq!((creux.points_douteux, creux.cases.nombre()), (0, plein - 10 * 6 * 4));
    // La même surface tournée vers le dehors est un second solide dans le premier : rien ne se creuse.
    let mut deux = pave([0; 3], [32 * c, 20 * c, 12 * c]);
    deux.extend(pave([8 * c, 7 * c, 4 * c], [18 * c, 13 * c, 8 * c]));
    assert_eq!(decoupe(&deux).cases.nombre(), plein);
    // Un objet entièrement retourné est le même objet.
    assert_eq!(decoupe(&retourner(&pave([0; 3], [32 * c, 20 * c, 12 * c]))).cases.nombre(), plein);
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn une_paroi_d_un_cinquieme_de_case_reste_entiere() {
    let c = 1024;
    // Un cadre épais au plancher, et une paroi mince debout dessus, à toutes les places dans la case.
    for place in [0, 1, 63, 64, 65, 100, 300, 511, 700] {
        let objet = |epaisseur: i64| {
            let mut triangles = pave([0; 3], [32 * c, 8 * c, 2 * c]);
            triangles.extend(pave([0, 3 * c + place, c], [32 * c, 3 * c + place + epaisseur, 20 * c]));
            decoupe(&triangles)
        };
        let mince = objet(c / 5);
        assert_eq!((mince.morceaux, mince.points_douteux), (1, 0), "à {place}");
        assert_eq!(dimensions(&mince.cases), [32, 8, 20], "à {place} : la paroi monte jusqu'en haut");
        for z in 2..20 {
            let couche = &mince.cases.libres[z * 8 * 32..(z + 1) * 8 * 32];
            assert_eq!(
                couche.iter().filter(|&&libre| libre).count(),
                32,
                "à {place}, couche {z} : une case d'épaisseur"
            );
        }
    }
    // Un vingtième de case, entre deux rangées de points : elle se perd, et le plancher reste.
    let mut triangles = pave([0; 3], [32 * c, 8 * c, 2 * c]);
    triangles.extend(pave([0, 3 * c + 70, c], [32 * c, 3 * c + 120, 20 * c]));
    assert_eq!(dimensions(&decoupe(&triangles).cases), [32, 8, 2]);

    // Des plaques penchées, d'un cinquième de case d'épaisseur : deux côtés `u` et `v`, et l'épaisseur le long de leur normale.
    let plaques: [[[f64; 3]; 2]; 12] = [
        [[1.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
        [[1.0, 0.0, 0.1], [0.0, 1.0, 0.0]],
        [[1.0, 0.0, 0.2], [0.0, 1.0, 0.0]],
        [[1.0, 0.0, 0.4], [0.0, 1.0, 0.0]],
        [[1.0, 0.0, 0.6], [0.0, 1.0, 0.0]],
        [[1.0, 0.0, 2.0], [0.0, 1.0, 0.0]],
        [[1.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[0.0, 1.0, 1.0], [1.0, 0.0, 0.0]],
        [[1.0, -1.0, 0.0], [1.0, 1.0, -2.0]],
        [[1.0, 0.0, 1.0], [-0.5, 1.0, 0.5]],
        [[1.0, 0.3, 0.2], [-0.3, 1.0, 0.1]],
        [[1.0, 0.0, 0.05], [0.0, 1.0, 0.12]],
    ];
    for [u, v] in plaques {
        let n: [f64; 3] = std::array::from_fn(|k| u[(k + 1) % 3] * v[(k + 2) % 3] - u[(k + 2) % 3] * v[(k + 1) % 3]);
        let norme = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let etendue = (0..3).map(|k| u[k].abs() + v[k].abs()).fold(0.0, f64::max);
        let w: [f64; 3] = std::array::from_fn(|k| n[k] / norme * etendue / 32.0 / 5.0);
        let coin = |i: usize| -> [f32; 3] {
            let part = |bit: usize| (i >> bit & 1) as f64;
            std::array::from_fn(|k| (part(0) * u[k] + part(1) * v[k] + part(2) * w[k]) as f32)
        };
        let triangles: Vec<[[f32; 3]; 3]> =
            pave([0; 3], [1; 3]).iter().map(|t| t.map(|p| coin((p[0] | p[1] << 1 | p[2] << 2) as usize))).collect();
        let objet = decouper(&triangles, COTE).unwrap_or_else(|e| panic!("la plaque {u:?}, {v:?} : {e:?}"));
        assert_eq!((objet.morceaux, objet.points_douteux), (1, 0), "la plaque {u:?}, {v:?} est entière");
        assert!(dimensions(&objet.cases).contains(&32), "la plaque {u:?}, {v:?} : {:?}", dimensions(&objet.cases));
    }
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn une_surface_fermee_ne_laisse_aucun_doute() {
    // Des sommets posés exactement sur des points d'essai (64 plus un multiple de 128) : des droites passent par des
    // sommets et des arêtes, des points sont sur des faces.
    let mut h = Hasard(3704);
    let mut coins = 0;
    for essai in 0..24 {
        let mut triangles = pave([0; 3], [COTE_GRILLE, COTE_GRILLE, 1024]);
        for _ in 0..3 {
            let sommet = |h: &mut Hasard| std::array::from_fn(|_| h.jusqu_a(255) as i64 * 128 + 64);
            let t: [P; 4] = std::array::from_fn(|_| sommet(&mut h));
            if volume_en_cases(t) > 50 {
                triangles.extend(tetraedre(t));
                coins += 1;
            }
        }
        let objet = decoupe(&triangles);
        assert_eq!((objet.aretes_ouvertes, objet.points_douteux), (0, 0), "essai {essai}");
    }
    assert!(coins > 40, "des tétraèdres posés sur les points : {coins}");
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_trou_ou_un_triangle_retourne_se_voit_et_se_rattrape() {
    let mut h = Hasard(3705);
    let liste = tetraedres(&mut h, 3);
    let entiers: Vec<T> = liste.iter().flat_map(|&t| tetraedre(t)).chain(pave([0; 3], [COTE_GRILLE; 3])).collect();
    let bon = decoupe(&entiers);
    let sans =
        |rang: usize| entiers.iter().enumerate().filter(|(i, _)| *i != rang).map(|(_, t)| *t).collect::<Vec<T>>();
    // Un des douze triangles du cube manque : les droites d'une direction s'y perdent, les deux autres suffisent.
    for rang in 12..24 {
        let troue = decoupe(&sans(rang));
        assert_eq!(troue.aretes_ouvertes, 3, "le triangle {rang} ôté");
        assert_eq!(troue.points_douteux, 0, "le triangle {rang} ôté : deux directions restent, et s'accordent");
        assert_eq!(troue.cases, bon.cases, "le triangle {rang} ôté : les mêmes cases");
        let mut retourne = entiers.clone();
        retourne[rang].swap(1, 2);
        let retourne = decoupe(&retourne);
        assert_eq!((retourne.aretes_ouvertes, &retourne.cases), (3, &bon.cases), "le triangle {rang} retourné");
        assert_eq!(retourne.points_douteux, 0, "un triangle retourné vaut un trou, pour les droites");
    }
    // Deux triangles manquent, sur deux faces qui se touchent : les points où y > x perdent une direction, ceux où z < x une
    // autre ; où les deux se perdent, il n'en reste qu'une et le point est douteux. C'est un sixième du cube, et le vote ne
    // s'y trompe pas.
    let cube = pave([0; 3], [COTE_GRILLE; 3]);
    let deux = decoupe(&[&cube[1..4], &cube[5..]].concat());
    let au_moins: usize = (0..256).map(|x| (255 - x) * x).sum();
    let au_plus: usize = (0..256).map(|x| (256 - x) * (x + 1)).sum();
    assert!((au_moins..=au_plus).contains(&deux.points_douteux), "{} points douteux", deux.points_douteux);
    assert_eq!(deux.cases.nombre(), 32 * 32 * 32);
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn une_surface_trop_ouverte_est_refusee() {
    let cube = pave([0; 3], [COTE_GRILLE; 3]);
    // Une boîte sans couvercle : une direction se perd partout, les deux autres suffisent.
    let boite = decoupe(&[&cube[..2], &cube[4..]].concat());
    assert_eq!((boite.cases.nombre(), boite.points_douteux, boite.aretes_ouvertes), (32 * 32 * 32, 0, 4));
    // Un tube : deux faces opposées manquent, et les droites de leur direction ne voient rien. Elles disent « dehors », les
    // deux autres « dedans » : chaque point est douteux.
    let tube = &cube[..8];
    assert_eq!(decouper(&en_f32(tube), COTE), Err(ErreurObjet::TropOuvert(256 * 256 * 256)));
    // Un coin de trois faces : aucune direction n'est bonne.
    let coin = [&cube[..2], &cube[4..6], &cube[8..10]].concat();
    assert_eq!(decouper(&en_f32(&coin), COTE), Err(ErreurObjet::TropOuvert(256 * 256 * 256)));
    // Un triangle seul, un objet sans épaisseur, un point.
    let seul = [[[0, 0, 0], [COTE_GRILLE, 0, 0], [0, COTE_GRILLE, 500]]];
    assert!(matches!(decouper(&en_f32(&seul), COTE), Err(ErreurObjet::TropOuvert(_))));
    let plat = pave([0; 3], [COTE_GRILLE, COTE_GRILLE, 0]);
    assert_eq!(decouper(&en_f32(&plat), COTE), Err(ErreurObjet::TropMince));
    assert_eq!(decouper(&[[[3.0; 3]; 3]], COTE), Err(ErreurObjet::TropMince));
    assert_eq!(decouper(&[], COTE), Err(ErreurObjet::SansTriangle));
    assert_eq!(decouper(&[[[0.0; 3]; 3], [[f32::NAN; 3]; 3]], COTE), Err(ErreurObjet::NombreInvalide(2)));
    assert_eq!(DOUTE_MAX, 5, "un point douteux pour cinq points dans l'objet");
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn le_champignon_garde_ses_cases() {
    let chemin = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios/objets/champignon.stl");
    let octets = std::fs::read(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
    assert_eq!(octets.len(), 31_284);
    let objet = lire_stl(&octets).and_then(|triangles| decouper(&triangles, COTE)).expect("le champignon se découpe");
    assert_eq!((objet.triangles, objet.aretes_ouvertes, objet.points_douteux), (624, 0, 0));
    assert_eq!((dimensions(&objet.cases), objet.cases.nombre()), ([31, 31, 32], 10_340));
    assert_eq!((objet.morceaux, objet.cote_de_case), (1, 46.0 / 32.0));
    let cases: Vec<u8> = objet.cases.libres.iter().map(|&libre| u8::from(libre)).collect();
    assert_eq!(sha256_hex(&cases), "e5018b7e519e26212244f9b46d9d61094add1766e382122a9000f3462ef505b1");
}
