//! Étape 40 : la place de l'objet dans son fichier (`Objet::origine`), la borne du travail de la découpe, et le pont du fichier.
//!
//! 1. `les_cases_sont_a_la_place_de_l_objet` : des pavés posés loin de zéro, à quatre échelles ;
//! 2. `le_morceau_garde_est_a_sa_place` : un fichier de plusieurs morceaux, et un objet qui ne touche pas le bord de sa boîte ;
//! 3. `une_decoupe_trop_longue_est_refusee` ;
//! 4. `le_pont_rend_le_fichier_du_moteur` : les octets lus mot par mot, et les cas où rien n'est donné.

#[path = "etape_13/outils.rs"]
mod outils;
#[path = "etape_37/solides.rs"]
mod solides;

use std::sync::Mutex;

use mycelium_lab::fichier3d::{Place, RAYON, Trait3d, enchainer, entete, fiches, tubes};
use mycelium_lab::objet3d::{COTE, TRAVAIL_MAX, Triangle, decouper, lire_stl, trop_long};
use mycelium_lab::vitrine_fichier3d::{
    mycelium_fichier_commencer, mycelium_fichier_finir, mycelium_fichier_mot, mycelium_fichier_suite,
    mycelium_fichier_trait,
};
use mycelium_lab::vitrine_objet3d::{
    mycelium_objet_cote_de_case, mycelium_objet_decouper, mycelium_objet_detail, mycelium_objet_exemple,
    mycelium_objet_mot, mycelium_objet_origine, mycelium_objet_poser, mycelium_objet_recevoir,
};
use outils::Hasard;
use solides::{binaire, en_f32, pave};

/// Le pont a un seul état : les tests qui l'emploient passent l'un après l'autre.
static UN_SEUL: Mutex<()> = Mutex::new(());

/// Les triangles déplacés et agrandis : `echelle · p + decalage`.
fn poses(triangles: &[Triangle], echelle: f32, decalage: [f32; 3]) -> Vec<Triangle> {
    triangles.iter().map(|t| t.map(|s| std::array::from_fn(|k| echelle * s[k] + decalage[k]))).collect()
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn les_cases_sont_a_la_place_de_l_objet() {
    // Un cube de 32 unités, son coin en (10, −20, 30) : une case par unité, au bit près.
    let objet = decouper(&poses(&en_f32(&pave([0; 3], [32; 3])), 1.0, [10.0, -20.0, 30.0]), COTE).expect("un cube");
    assert_eq!((objet.cote_de_case, objet.origine), (1.0, [10.0, -20.0, 30.0]));
    let mut h = Hasard(43);
    for tour in 0..60 {
        let cotes: [i64; 3] = std::array::from_fn(|_| 4 + h.jusqu_a(29) as i64);
        let echelle = [0.001, 0.37, 1.0, 25.0][h.jusqu_a(4)];
        let decalage: [f32; 3] = std::array::from_fn(|_| echelle * 100.0 * h.pm() as f32);
        let triangles = poses(&en_f32(&pave([0; 3], cotes)), echelle, decalage);
        let objet = decouper(&triangles, COTE).expect("un pavé");
        let boite = [objet.cases.largeur, objet.cases.hauteur, objet.cases.profondeur];
        for k in 0..3 {
            // Les cases couvrent le pavé, centré, et n'en dépassent que d'une demi-case de chaque côté.
            let (bas, haut) = (f64::from(triangles[0][0][k]), f64::from(decalage[k] + echelle * cotes[k] as f32));
            let (coin, bout) = (objet.origine[k], objet.origine[k] + objet.cote_de_case * boite[k] as f64);
            let marge = objet.cote_de_case * 1e-3;
            assert!(coin <= bas + marge && bas - coin <= 0.5 * objet.cote_de_case + marge, "{tour}, axe {k}, le bas");
            assert!(
                bout >= haut - marge && bout - haut <= 0.5 * objet.cote_de_case + marge,
                "{tour}, axe {k}, le haut"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn le_morceau_garde_est_a_sa_place() {
    // Un petit pavé près de zéro, un grand loin de lui : le grand est gardé, redécoupé seul, et reste où il est.
    let deux = [pave([0; 3], [40, 40, 40]), pave([1000, 2000, 500], [1320, 2160, 580])].concat();
    let objet = decouper(&en_f32(&deux), COTE).expect("deux pavés");
    assert_eq!((objet.morceaux, objet.cote_de_case, objet.origine), (2, 10.0, [1000.0, 2000.0, 500.0]));
    assert_eq!((objet.cases.largeur, objet.cases.hauteur, objet.cases.profondeur), (32, 16, 8));
    // Une lame trop mince pour une case agrandit la boîte, puis se perd : le coin suit les cases gardées, pas la boîte.
    let lame = [pave([0, 0, 0], [32_000, 8_000, 1]), pave([8_000, 0, 1], [16_000, 8_000, 8_001])].concat();
    let objet = decouper(&en_f32(&lame), COTE).expect("une lame sous un pavé");
    assert_eq!((objet.cote_de_case, objet.cases.largeur, objet.origine[0]), (1000.0, 8, 8000.0));
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn une_decoupe_trop_longue_est_refusee() {
    // De grands triangles, tous sur toute la boîte : trois fois 256 × 256 droites chacun, à peu près.
    let c = 1024;
    let grand =
        [[[0, 0, 0], [32 * c, 0, 32 * c], [0, 32 * c, 32 * c]], [[0, 0, 0], [0, 32 * c, 32 * c], [32 * c, 0, 32 * c]]];
    let tient = (TRAVAIL_MAX / (3 * 256 * 256) / 2) as usize + 10;
    let trop: Vec<Triangle> = en_f32(&grand.repeat(tient));
    assert!(trop_long(&trop, COTE));
    // Le champignon de la page en est loin : cent fois ses triangles passent encore.
    let champignon = lire_stl(include_bytes!("../scenarios/objets/champignon.stl")).expect("il se lit");
    assert!(!trop_long(&champignon.repeat(100), COTE));
    assert!(!trop_long(&[], COTE), "ce que la découpe refuse avant de commencer");

    let _garde = UN_SEUL.lock().unwrap_or_else(|e| e.into_inner());
    mycelium_objet_exemple();
    let octets = binaire(b"trop long", &trop);
    assert_eq!(mycelium_objet_recevoir(octets.len() as u32), 1);
    for mot in octets.chunks(4) {
        mycelium_objet_mot(mot.iter().rev().fold(0, |m, &o| m << 8 | u32::from(o)));
    }
    assert_eq!((mycelium_objet_decouper(), mycelium_objet_detail()), (9, 0));
    assert!(mycelium_objet_cote_de_case() > 0.0, "l'objet d'avant reste");
}

/// Le fichier que le pont rend, mot par mot.
fn lire_le_pont() -> Vec<u8> {
    let mut octets = Vec::new();
    loop {
        let n = mycelium_fichier_suite();
        if n == 0 {
            return octets;
        }
        octets.extend((0..n).flat_map(|i| mycelium_fichier_mot(i).to_le_bytes()));
        assert_eq!(mycelium_fichier_mot(n), 0, "passé la fin");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn le_pont_rend_le_fichier_du_moteur() {
    let _garde = UN_SEUL.lock().unwrap_or_else(|e| e.into_inner());
    let mut h = Hasard(44);
    for tour in 0..20 {
        let mut lieu = [16.0; 3];
        let traits: Vec<Trait3d> = (0..1 + h.jusqu_a(40))
            .map(|_| {
                let depart = lieu;
                lieu = std::array::from_fn(|k| depart[k] + h.pm());
                [depart, lieu]
            })
            .collect();
        let place = Place { cote: 2.5, origine: [1.0, -2.0, 300.0] };
        // Des traits d'un fichier commencé puis abandonné ne se retrouvent pas dans le suivant.
        mycelium_fichier_commencer(9.0, 9.0, 9.0, 9.0);
        mycelium_fichier_trait(0.0, 0.0, 0.0, 9.0, 9.0, 9.0);
        mycelium_fichier_commencer(place.cote, place.origine[0], place.origine[1], place.origine[2]);
        for [a, b] in &traits {
            mycelium_fichier_trait(a[0], a[1], a[2], b[0], b[1], b[2]);
        }
        let triangles: Vec<Triangle> = enchainer(&traits, RAYON).iter().flat_map(|c| tubes(c, RAYON, place)).collect();
        assert_eq!(mycelium_fichier_finir() as usize, triangles.len());
        let attendu = [entete(triangles.len() as u32).as_slice(), &fiches(&triangles)].concat();
        assert!(lire_le_pont() == attendu, "le fichier {tour}");
        // Une fois rendu, tout est oublié : le fichier suivant est vide, sauf son en-tête.
        assert_eq!((mycelium_fichier_finir(), lire_le_pont().len()), (0, 84));
    }
    // La place : `NaN` hors d'une découpe, l'origine pour l'exemple.
    mycelium_objet_exemple();
    assert_eq!([0, 1, 2].map(|k| mycelium_objet_origine(k)), [0.0; 3]);
    assert!(mycelium_objet_origine(3).is_nan());
    mycelium_objet_poser(4, 4, 4);
    assert!(mycelium_objet_origine(0).is_nan());
    let octets = binaire(b"", &poses(&en_f32(&pave([0; 3], [32; 3])), 1.0, [10.0, -20.0, 30.0]));
    mycelium_objet_recevoir(octets.len() as u32);
    for mot in octets.chunks(4) {
        mycelium_objet_mot(mot.iter().rev().fold(0, |m, &o| m << 8 | u32::from(o)));
    }
    assert_eq!(mycelium_objet_decouper(), 1);
    assert_eq!([0, 1, 2].map(|k| mycelium_objet_origine(k)), [10.0, -20.0, 30.0]);
}
