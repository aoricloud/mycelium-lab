//! Étape 37 : les bords de la découpe (`objet3d`), ce que le juge de la marche 6 a vu passer entre les autres tests.
//!
//! 1. `un_fichier_de_la_taille_du_plafond_est_lu` : 32 Mo tout juste ne sont pas « trop gros » ;
//! 2. `un_sommet_s_arrondit_au_plus_proche` : ni tronqué, ni arrondi au pair ;
//! 3. `une_egalite_des_droites_met_le_point_dehors` : une droite dit dedans, une dehors, la troisième se perd ; et la boîte
//!    de l'objet gardé est resserrée sur ses cases ;
//! 4. `un_doute_sur_cinq_et_pas_plus` : le fichier passe à un point douteux pour cinq, et est refusé juste au-dessus ;
//! 5. `une_nappe_voisine_du_morceau_reste_avec_lui` : par un sommet dans une case qui touche le morceau, sans y être ;
//! 6. `le_plus_grand_morceau_se_redecoupe_tant_qu_il_n_est_pas_seul` : deux tours, pas un ;
//! 7. `un_point_sur_une_arete_de_biais_ne_laisse_aucun_doute` : le départage est le même pour le côté d'une arête et pour la
//!    hauteur d'une traversée ;
//! 8. `un_sommet_au_bout_de_la_boite_n_est_pas_pris_pour_un_autre` : les places des sommets tiennent sur 16 bits, pas 15 ;
//! 9. `le_modele_dit_la_paroi_d_un_cinquieme_de_case` : le texte et le test disent la même épaisseur.
//!
//! Les sommets sont entiers (ou des demis), et la boîte va de 0 à 32 768 sur son plus grand côté : l'échelle de la pose vaut
//! 1, et les points d'essai sont à 64 plus un multiple de 128.

#[path = "etape_37/solides.rs"]
mod solides;

use mycelium_lab::objet3d::{
    COTE, Cases, DOUTE_MAX, ErreurObjet, OCTETS_MAX, Objet, SEUIL, SOUS, Triangle, decouper, lire_stl,
};
use solides::{COTE_GRILLE, P, T, dans_le_tetraedre, en_f32, pave, tetraedre};

/// Le nombre de points d'essai d'une case.
const POINTS: usize = SOUS * SOUS * SOUS;

fn decoupe(triangles: &[T]) -> Objet {
    decouper(&en_f32(triangles), COTE).unwrap_or_else(|e| panic!("l'objet se découpe : {e:?}"))
}

fn dimensions(cases: &Cases) -> [usize; 3] {
    [cases.largeur, cases.hauteur, cases.profondeur]
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_fichier_de_la_taille_du_plafond_est_lu() {
    // 32 Mo de zéros ne sont pas un STL ; un octet de plus, et le fichier n'est même pas regardé.
    assert_eq!(lire_stl(&vec![0; OCTETS_MAX]), Err(ErreurObjet::PasUnStl));
    assert_eq!(lire_stl(&vec![0; OCTETS_MAX + 1]), Err(ErreurObjet::TropGros));
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_sommet_s_arrondit_au_plus_proche() {
    assert_eq!((SOUS, SEUIL), (8, 8), "les points d'essai sont à 64 plus un multiple de 128");
    // Un socle de 32 × 2 × 1 cases, et dessus un mur dont les deux faces tombent entre deux pas de la grille.
    let socle = en_f32(&pave([0; 3], [COTE_GRILLE, 2048, 1024]));
    let mur = |debut: f32, fin: f32| -> Vec<Triangle> {
        let mut triangles = socle.clone();
        let bloc = en_f32(&pave([0, 0, 1024], [1, 2048, 2048]));
        triangles.extend(bloc.iter().map(|t| t.map(|[x, y, z]| [if x == 0.0 { debut } else { fin }, y, z])));
        triangles
    };
    let points = |debut: f32, fin: f32| {
        let objet = decouper(&mur(debut, fin), COTE).expect("le mur se découpe");
        assert_eq!((objet.aretes_ouvertes, objet.points_douteux, objet.morceaux), (0, 0, 1));
        objet.points_dedans - 32 * 2 * POINTS
    };
    // Les plans de points d'essai sont en x = 2112, 2240, …, 2880, 3008. Chaque plan du mur a 16 × 8 points.
    let plan = 16 * 8;
    // 2112,5 s'arrondit à 2113 (un demi s'éloigne de zéro) : le plan 2112 est dehors. Tronqué ou arrondi au pair, il serait
    // dedans. 3000,25 s'arrondit à 3000.
    assert_eq!(points(2112.5, 3000.25), 6 * plan, "de 2113 à 3000 : six plans, de 2240 à 2880");
    assert_eq!(points(2111.5, 3000.25), 7 * plan, "2111,5 s'arrondit à 2112 : le plan 2112 est dedans");
    // 3007,5 s'arrondit à 3008, et un point posé sur la face du haut est dehors ; 3008,5 s'arrondit à 3009.
    assert_eq!(points(2112.5, 3007.5), 6 * plan, "jusqu'à 3008 : le plan 3008 est sur la face, dehors");
    assert_eq!(points(2112.5, 3008.5), 7 * plan, "jusqu'à 3009 : le plan 3008 est dedans");
    // Tronqué, 3008,75 donnerait 3008 et perdrait ce plan.
    assert_eq!(points(2112.5, 3008.75), 7 * plan);
}

/// Un grand pavé fermé, de 32 × 8 × `epaisseur` cases, et plus haut deux plaques qui se font face, de `couches` rangées de
/// points de haut, jusqu'au plafond d'une boîte de 20 cases : entre elles, les droites en `x` disent « dedans », celles en
/// `y` et en `z` ne voient rien.
fn pave_et_plaques(epaisseur: i64, couches: i64) -> Vec<T> {
    let mut triangles = pave([0; 3], [COTE_GRILLE, 8192, 1024 * epaisseur]);
    let cube = pave([8192, 0, 20_480 - 128 * couches], [12_288, 4096, 20_480]);
    // Les faces de `pave` vont par deux triangles : z bas, z haut, y bas, y haut, x bas, x haut.
    triangles.extend(&cube[8..12]);
    triangles
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn une_egalite_des_droites_met_le_point_dehors() {
    let mut triangles = pave_et_plaques(8, 32);
    // La moitié du plancher entre les plaques : au-dessus et au-dessous d'elle, les droites en `z` entrent sans sortir.
    let plancher = pave([8192, 0, 16_384], [12_288, 4096, 20_480])[0];
    triangles.push(plancher);
    let objet = decoupe(&triangles);
    // Entre les plaques, 32 × 32 × 32 points. Au-dessus du demi-plancher : une droite pour, une contre, une perdue. Ailleurs :
    // une pour, deux contre. Tous sont douteux, aucun n'est dedans, et le pavé reste seul.
    assert_eq!(objet.points_douteux, 32 * 32 * 32);
    assert_eq!(objet.points_dedans, 32 * 8 * 8 * POINTS, "une égalité ne met aucun point dedans");
    // Les arêtes ouvertes : quatre par plaque, moins celle que le demi-plancher ferme, plus ses deux autres côtés.
    assert_eq!((objet.morceaux, objet.aretes_ouvertes), (1, 9));
    // La boîte de la pose montait jusqu'aux plaques, 20 cases : celle de l'objet est resserrée sur le pavé.
    assert_eq!((dimensions(&objet.cases), objet.cases.nombre()), ([32, 8, 8], 32 * 8 * 8));
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_doute_sur_cinq_et_pas_plus() {
    assert_eq!(DOUTE_MAX, 5);
    // Un pavé de 32 × 8 × 1 cases : 131 072 points dedans, donc 26 214 points douteux au plus. Entre les plaques, chaque
    // rangée de points en a 1 024.
    let dedans = 32 * 8 * POINTS;
    assert_eq!(dedans / DOUTE_MAX, 26_214);
    let passe = decoupe(&pave_et_plaques(1, 25));
    assert_eq!((passe.points_douteux, passe.points_dedans, passe.cases.nombre()), (25 * 1024, dedans, 32 * 8));
    let refuse = decouper(&en_f32(&pave_et_plaques(1, 26)), COTE);
    assert_eq!(refuse, Err(ErreurObjet::TropOuvert(26 * 1024)), "26 624 points douteux pour 131 072 dedans");
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn une_nappe_voisine_du_morceau_reste_avec_lui() {
    // Un bloc de 4 cases de côté, un bloc plus petit au bout de la boîte, et contre le premier une lame trop mince pour
    // avoir une case, glissée entre deux plans de points : tous ses sommets sont dans la rangée de cases qui touche le bloc.
    let bloc = pave([0; 3], [4096; 3]);
    let lame = pave([4096 + 200, 0, 0], [4096 + 240, 4096, 4096]);
    let loin = pave([28_672, 0, 0], [COTE_GRILLE, 2048, 2048]);
    let objet = decoupe(&[bloc.clone(), lame.clone(), loin.clone()].concat());
    // Le petit bloc s'en va, la lame reste : la boîte du redécoupage va jusqu'à elle, de 0 à 4 336.
    assert_eq!((objet.morceaux, objet.cote_de_case), (2, 4336.0 / 32.0));
    assert!(
        objet == Objet { triangles: 36, morceaux: 2, ..decoupe(&[bloc.clone(), lame].concat()) },
        "le bloc et sa lame"
    );
    // Une lame une case plus loin ne touche plus le bloc : elle s'en va avec le petit bloc.
    let lame_ecartee = pave([5120 + 200, 0, 0], [5120 + 240, 4096, 4096]);
    let objet = decoupe(&[bloc.clone(), lame_ecartee, loin].concat());
    assert_eq!((objet.morceaux, objet.cote_de_case, objet.cases.nombre()), (2, 128.0, 32 * 32 * 32));
    assert_eq!(objet.cases, decoupe(&bloc).cases, "le bloc seul");
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn le_plus_grand_morceau_se_redecoupe_tant_qu_il_n_est_pas_seul() {
    // Un bloc de 4 cases de côté ; un voisin d'une case, de biais, qui ne le touche que par une arête ; un troisième au
    // bout de la boîte. Au premier tour, le voisin est dans une case qui touche le bloc : il reste, le troisième s'en va.
    // Redécoupés plus gros, le bloc et son voisin sont écartés de trois cases : au second tour le voisin s'en va aussi.
    let bloc = pave([0; 3], [4096; 3]);
    let voisin = pave([4096 + 512, 4096 + 512, 0], [4096 + 1536, 4096 + 1536, 1024]);
    let loin = pave([28_672, 6144, 0], [COTE_GRILLE, 8192, 2048]);
    let avec_le_voisin = decoupe(&[bloc.clone(), voisin.clone()].concat());
    assert_eq!((avec_le_voisin.morceaux, avec_le_voisin.cote_de_case), (2, 128.0), "seul, le voisin s'en va déjà");
    let objet = decoupe(&[bloc.clone(), voisin, loin].concat());
    assert_eq!((objet.morceaux, objet.triangles), (3, 36));
    assert_eq!(objet.cote_de_case, 128.0, "le bloc seul, à la taille de la boîte : 4 096 pour 32 cases");
    assert_eq!(objet.cases, decoupe(&bloc).cases);
    assert_eq!(objet.cases.nombre(), 32 * 32 * 32);
}

/// Le toit, avant qu'on le tourne : un tétraèdre dont l'arête du haut, le faîte, est horizontale et de biais, de
/// (8 256, 8 256, 4 160) à (12 352, 12 352, 4 160) : 33 points d'essai sont dessus. Ses deux versants penchent l'un vers
/// `x`, l'autre vers `y`, et ses deux sommets du bas sont dans le socle.
const TOIT: [P; 4] = [[8256, 8256, 4160], [12_352, 12_352, 4160], [12_352, 8256, 512], [8256, 12_352, 512]];

/// Le toit sur son socle, avec une colonne : la boîte fait 32 × 32 × 8 cases, et l'échelle vaut 1. `tourne` fait tourner
/// les axes, `miroir` retourne ceux de son choix : un point d'essai reste un point d'essai.
fn toit(tourne: usize, miroir: [bool; 3]) -> Vec<T> {
    let boite: P = std::array::from_fn(|k| if (k + tourne) % 3 == 2 { 8192 } else { COTE_GRILLE });
    let place = |p: P| -> P {
        let p: P = std::array::from_fn(|k| p[(k + tourne) % 3]);
        std::array::from_fn(|k| if miroir[k] { boite[k] - p[k] } else { p[k] })
    };
    let pave_place = |bas: P, haut: P| {
        let (a, b) = (place(bas), place(haut));
        pave(std::array::from_fn(|k| a[k].min(b[k])), std::array::from_fn(|k| a[k].max(b[k])))
    };
    let mut triangles = pave_place([0; 3], [COTE_GRILLE, COTE_GRILLE, 1024]);
    triangles.extend(pave_place([0; 3], [1024, 1024, 8192]));
    triangles.extend(tetraedre(TOIT.map(place)));
    triangles
}

/// Un point d'essai posé sur une arête : le départage du côté de l'arête et celui de la hauteur sont le même déplacement.
/// Avec deux déplacements différents, une droite croit traverser un versant et juge le point contre l'autre : sur un faîte
/// de biais, elle le dit dedans, et les deux autres droites dehors.
#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_point_sur_une_arete_de_biais_ne_laisse_aucun_doute() {
    // Les points d'essai du toit au-dessus du socle, comptés par des volumes signés : ceux qui sont strictement dedans, et
    // ceux qui sont sur une face, que le départage met dedans ou dehors.
    let (mut dedans, mut au_bord) = (0, 0);
    for z in (1088..=4160).step_by(128) {
        for y in (8256..=12_352).step_by(128) {
            for x in (8256..=12_352).step_by(128) {
                match dans_le_tetraedre(TOIT, [x, y, z]) {
                    Some(true) => dedans += 1,
                    None => au_bord += 1,
                    Some(false) => {}
                }
            }
        }
    }
    assert_eq!((dedans, au_bord), (9240, 33), "les points dans le toit, et sur ses faces : ceux du faîte");
    // Le socle a 32 × 32 cases pleines, et la colonne 7 au-dessus de lui.
    let fixes = (32 * 32 + 7) * POINTS;
    for tourne in 0..3 {
        for miroir in [[false; 3], [true, false, false], [false, true, false], [false, false, true], [true; 3]] {
            let objet = decoupe(&toit(tourne, miroir));
            assert_eq!(
                (objet.aretes_ouvertes, objet.points_douteux, objet.morceaux),
                (0, 0, 1),
                "le toit tourné de {tourne}, retourné en {miroir:?}"
            );
            let du_toit = objet.points_dedans - fixes;
            assert!(
                (dedans..=dedans + au_bord).contains(&du_toit),
                "le toit tourné de {tourne}, retourné en {miroir:?} : {du_toit} points, de {dedans} à {} attendus",
                dedans + au_bord
            );
        }
    }
}

/// Un sommet au bout de la boîte, à 32 768, n'est pas pris pour un autre : rangées sur 15 bits au lieu de 16, les places
/// (32 768, 0, 0) et (0, 1, 0) se confondraient, et le petit bloc de l'autre bout resterait avec le grand.
#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_sommet_au_bout_de_la_boite_n_est_pas_pris_pour_un_autre() {
    // En x : le grand bloc a un sommet en (32 768, 0, 0), le petit en (0, 1, 0).
    let grand = pave([16_384, 0, 0], [COTE_GRILLE, 4096, 4096]);
    let petit = pave([0, 1, 0], [2048, 2048, 2048]);
    let objet = decoupe(&[grand.clone(), petit].concat());
    assert_eq!((objet.morceaux, objet.cote_de_case, objet.cases.nombre()), (2, 512.0, 32 * 8 * 8));
    assert_eq!(objet.cases, decoupe(&grand).cases, "le grand bloc seul");
    // En y : le grand bloc a un sommet en (0, 32 768, 0), le petit en (0, 0, 1).
    let grand = pave([0, 16_384, 0], [4096, COTE_GRILLE, 4096]);
    let petit = pave([0, 0, 1], [2048, 2048, 2048]);
    let objet = decoupe(&[grand.clone(), petit].concat());
    assert_eq!((objet.morceaux, objet.cote_de_case, objet.cases.nombre()), (2, 512.0, 32 * 8 * 8));
    assert_eq!(objet.cases, decoupe(&grand).cases, "le grand bloc seul");
}

/// `MODELE.md` dit la paroi que `etape_37_decoupe.rs` tient debout : un cinquième de case, pas moins.
#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn le_modele_dit_la_paroi_d_un_cinquieme_de_case() {
    let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lire = |chemin: &str| {
        let texte = std::fs::read_to_string(racine.join(chemin)).unwrap_or_else(|e| panic!("{chemin} : {e}"));
        // Sans les marques de documentation, ni les fins de ligne.
        texte.replace("//!", " ").split_whitespace().collect::<Vec<&str>>().join(" ")
    };
    let modele = lire("MODELE.md");
    assert_eq!(
        modele.matches("Une paroi d'un cinquième de case reste donc d'un seul tenant, même penchée").count(),
        1,
        "MODELE.md dit l'épaisseur que les tests tiennent"
    );
    assert!(lire("tests/etape_37_decoupe.rs").contains("fn une_paroi_d_un_cinquieme_de_case_reste_entiere()"));
    assert!(lire("src/objet3d.rs").contains("(mesuré : à partir d'un cinquième de case)"));
}
