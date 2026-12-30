//! Étape 38 : le pont de l'objet déposé (`vitrine_objet3d`), et la scène 11 de la vitrine de la colonie, en natif.
//!
//! 1. `la_scene_11_n_existe_qu_avec_un_objet_pose` ;
//! 2. `un_fichier_donne_mot_par_mot_est_celui_qu_on_a_decoupe` : l'objet posé, ses lectures, et sa colonie ;
//! 3. `les_cases_reposees_redonnent_la_meme_colonie` : ce que la page fait des rangées que le fil lui renvoie ;
//! 4. `chaque_refus_a_son_code_et_laisse_l_objet_d_avant` ;
//! 5. `un_fichier_annonce_trop_gros_est_refuse`, et ce qui manque ou déborde ;
//! 6. `l_empreinte_gardee_suit_la_colonie` : jamais celle d'une colonie d'avant.
//!
//! Les deux vitrines ont un état global : ces tests passent l'un après l'autre.

#[path = "etape_37/solides.rs"]
mod solides;

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::objet3d::{COTE, Cases, OCTETS_MAX, Objet, REGLAGES, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::*;
use mycelium_lab::vitrine_objet3d::*;
use solides::{binaire, en_f32, pave, tetraedre, texte};

static UN_A_LA_FOIS: Mutex<()> = Mutex::new(());

fn seul() -> MutexGuard<'static, ()> {
    UN_A_LA_FOIS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Donne un fichier comme le fil de la page, et rend le code de la découpe.
fn donner(octets: &[u8]) -> u32 {
    assert_eq!(mycelium_objet_recevoir(octets.len() as u32), 1);
    for quatre in octets.chunks(4) {
        let mut mot = [0; 4];
        mot[..quatre.len()].copy_from_slice(quatre);
        mycelium_objet_mot(u32::from_le_bytes(mot));
    }
    mycelium_objet_decouper()
}

/// Un objet en texte, en deux morceaux ; il manque un triangle au premier.
fn deux_morceaux() -> Vec<u8> {
    let c = 1024;
    let mut triangles = pave([0; 3], [32 * c, 6 * c, 9 * c]);
    triangles.extend(tetraedre([[0, 20 * c, 0], [8 * c, 20 * c, 0], [0, 28 * c, 0], [0, 20 * c, 8 * c]]));
    triangles.remove(3);
    texte("deux morceaux", &en_f32(&triangles)).into_bytes()
}

fn champignon() -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios/objets/champignon.stl")).expect("le champignon")
}

fn decoupe(octets: &[u8]) -> Objet {
    lire_stl(octets).and_then(|triangles| decouper(&triangles, COTE)).expect("l'objet se découpe")
}

/// Les cases de l'objet posé, lues rangée par rangée.
fn cases_posees() -> Cases {
    let [largeur, hauteur, profondeur] = [0, 1, 2].map(|k| mycelium_objet_dimension(k) as usize);
    let mut libres = Vec::new();
    for z in 0..profondeur {
        for y in 0..hauteur {
            let mot = mycelium_objet_rangee(y as u32, z as u32);
            assert_eq!(u64::from(mot) >> largeur, 0, "aucun bit au-delà de la largeur");
            libres.extend((0..largeur).map(|x| mot >> x & 1 == 1));
        }
    }
    Cases { largeur, hauteur, profondeur, libres }
}

/// L'empreinte de la colonie de la vitrine.
fn empreinte() -> String {
    (0..8).map(|i| format!("{:08x}", mycelium_colonie_empreinte_mot(i))).collect()
}

fn colonie(cases: &Cases, graine: u64, pas: u32) -> String {
    let scenario = lire_scenario_colonie3d(&cases.scenario(REGLAGES).expect("des cases")).expect("il se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie naît");
    colonie.avancer_n(pas);
    colonie.empreinte()
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn la_scene_11_n_existe_qu_avec_un_objet_pose() {
    let _seul = seul();
    // Une boîte posée, encore vide, n'est pas un objet.
    assert_eq!(mycelium_objet_poser(3, 4, 5), 1);
    assert_eq!((mycelium_colonie_choisir(SCENE_OBJET), mycelium_objet_cases()), (0, 0));
    mycelium_colonie_choisir(2);
    mycelium_colonie_demarrer(1);
    let avant = empreinte();
    assert_eq!(mycelium_colonie_choisir(SCENE_OBJET), 0);
    mycelium_colonie_demarrer(1);
    assert_eq!(empreinte(), avant, "un choix refusé laisse la scène d'avant");
    assert_eq!(mycelium_objet_exemple(), 1);
    assert_eq!(mycelium_colonie_choisir(SCENE_OBJET), 1);
    assert_eq!(empreinte(), avant, "choisir ne touche pas à la colonie en cours");
    mycelium_colonie_demarrer(1);
    assert_eq!((mycelium_colonie_duree(), mycelium_colonie_dimension(2)), (150, 32));
    // L'objet s'en va pendant que la scène 11 est choisie : le démarrage ne change rien.
    let avant = empreinte();
    mycelium_objet_poser(3, 4, 5);
    mycelium_colonie_demarrer(9);
    assert_eq!(empreinte(), avant);
    assert_eq!((mycelium_colonie_choisir(12), mycelium_colonie_choisir(10)), (0, 1));
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn un_fichier_donne_mot_par_mot_est_celui_qu_on_a_decoupe() {
    let _seul = seul();
    // Quatre longueurs qui se suivent : le dernier mot porte de un à quatre octets.
    let allonges = (0..4).map(|n| [deux_morceaux(), b"\n".repeat(n)].concat());
    for octets in allonges.chain([champignon()]) {
        let attendu = decoupe(&octets);
        assert_eq!(donner(&octets), 1);
        assert_eq!(cases_posees(), attendu.cases);
        assert_eq!(mycelium_objet_cases() as usize, attendu.cases.nombre());
        assert_eq!(mycelium_objet_triangles() as usize, attendu.triangles);
        assert_eq!(mycelium_objet_aretes_ouvertes() as usize, attendu.aretes_ouvertes);
        assert_eq!(mycelium_objet_morceaux() as usize, attendu.morceaux);
        assert_eq!(mycelium_objet_cote_de_case().to_bits(), attendu.cote_de_case.to_bits());
        assert_eq!((mycelium_objet_detail(), mycelium_objet_dimension(3)), (0, 0));
        assert_eq!(mycelium_colonie_choisir(SCENE_OBJET), 1);
        mycelium_colonie_demarrer(5);
        mycelium_colonie_avancer(40);
        assert_eq!(empreinte(), colonie(&attendu.cases, 5, 40));
    }
    let attendu = decoupe(&deux_morceaux());
    assert!(attendu.morceaux == 2 && attendu.aretes_ouvertes > 0, "les deux comptes parlent");
    // L'exemple est le même champignon.
    donner(&deux_morceaux());
    assert_eq!(mycelium_objet_exemple(), 1);
    let attendu = decoupe(&champignon());
    assert!(cases_posees() == attendu.cases, "references/objet-champignon.txt est le champignon découpé");
    assert_eq!(
        (mycelium_objet_triangles() as usize, mycelium_objet_morceaux() as usize),
        (attendu.triangles, attendu.morceaux)
    );
    assert_eq!(mycelium_objet_aretes_ouvertes() as usize, attendu.aretes_ouvertes);
    assert_eq!(mycelium_objet_cote_de_case().to_bits(), attendu.cote_de_case.to_bits());
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn les_cases_reposees_redonnent_la_meme_colonie() {
    let _seul = seul();
    donner(&deux_morceaux());
    let cases = cases_posees();
    mycelium_objet_exemple();
    let [l, h, p] = [cases.largeur, cases.hauteur, cases.profondeur].map(|n| n as u32);
    assert_eq!(mycelium_objet_poser(l, h, p), 1);
    for (i, rangee) in cases.libres.chunks(cases.largeur).enumerate() {
        let mot = rangee.iter().enumerate().fold(0, |mot, (x, &libre)| mot | u32::from(libre) << x);
        mycelium_objet_poser_rangee(i as u32 % h, i as u32 / h, mot);
    }
    assert_eq!(cases_posees(), cases);
    // Ce que la découpe a vu ne se repose pas : ces lectures ne disent rien d'un objet reposé.
    assert_eq!((mycelium_objet_triangles(), mycelium_objet_morceaux()), (0, 0));
    assert!(mycelium_objet_aretes_ouvertes() == 0 && mycelium_objet_cote_de_case().is_nan());
    mycelium_colonie_choisir(SCENE_OBJET);
    mycelium_colonie_demarrer(3);
    mycelium_colonie_avancer(30);
    assert_eq!(empreinte(), colonie(&cases, 3, 30));
    // Hors de la boîte, rien.
    mycelium_objet_poser_rangee(h, 0, u32::MAX);
    mycelium_objet_poser_rangee(0, p, u32::MAX);
    assert_eq!(cases_posees(), cases);
    assert_eq!(
        (mycelium_objet_rangee(h, 0), mycelium_objet_rangee(0, p), mycelium_objet_rangee(u32::MAX, u32::MAX)),
        (0, 0, 0)
    );
    for (l, h, p) in [(0, 1, 1), (1, 0, 1), (1, 1, 0), (33, 1, 1), (1, 33, 1), (1, 1, 33), (u32::MAX, 1, 1)] {
        assert_eq!(mycelium_objet_poser(l, h, p), 0, "une boîte de {l} × {h} × {p}");
    }
    assert_eq!(cases_posees(), cases, "une boîte refusée laisse l'objet");
    // Une rangée de 32 cases tient dans un mot entier.
    assert_eq!(mycelium_objet_poser(32, 1, 1), 1);
    mycelium_objet_poser_rangee(0, 0, u32::MAX);
    assert_eq!((mycelium_objet_cases(), mycelium_objet_rangee(0, 0)), (32, u32::MAX));
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn chaque_refus_a_son_code_et_laisse_l_objet_d_avant() {
    let _seul = seul();
    mycelium_objet_exemple();
    let (avant, triangles) = (cases_posees(), mycelium_objet_triangles());
    let c = 1024;
    let cube = en_f32(&pave([0; 3], [32 * c; 3]));
    let mut infini = cube.clone();
    infini[6][1][2] = f32::NEG_INFINITY;
    let plat = en_f32(&pave([0; 3], [32 * c, 32 * c, 0]));
    let coin = [&cube[..2], &cube[4..6], &cube[8..10]].concat();
    let cas: [(&str, Vec<u8>, u32, u32); 6] = [
        ("un autre format", b"o objet\n".to_vec(), 3, 0),
        ("un texte coupé", b"solid a\nfacet\n".to_vec(), 4, 3),
        ("un infini", binaire(b"", &infini), 5, 7),
        ("sans triangle", binaire(b"", &[]), 6, 0),
        ("plat", binaire(b"", &plat), 7, 0),
        ("trop ouvert", binaire(b"", &coin), 8, 256 * 256 * 256),
    ];
    for (nom, octets, code, detail) in cas {
        assert_eq!((donner(&octets), mycelium_objet_detail()), (code, detail), "{nom}");
        assert_eq!(
            (cases_posees(), mycelium_objet_triangles()),
            (avant.clone(), triangles),
            "{nom} : l'objet d'avant reste"
        );
    }
    assert_eq!((donner(&binaire(b"", &cube)), mycelium_objet_detail()), (1, 0), "un bon fichier efface le détail");
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn un_fichier_annonce_trop_gros_est_refuse() {
    let _seul = seul();
    assert_eq!(mycelium_objet_octets_max() as usize, OCTETS_MAX);
    assert_eq!(OCTETS_MAX, 32 * 1024 * 1024);
    for trop in [OCTETS_MAX as u32 + 1, u32::MAX] {
        assert_eq!(mycelium_objet_recevoir(trop), 0);
        mycelium_objet_mot(7);
        assert_eq!(mycelium_objet_decouper(), 0, "rien n'est annoncé");
    }
    assert_eq!(mycelium_objet_recevoir(OCTETS_MAX as u32), 1);
    // Un fichier vide, puis un fichier dont il manque des octets : rien à découper, et la suite peut encore venir.
    assert_eq!(mycelium_objet_recevoir(0), 1);
    assert_eq!(mycelium_objet_decouper(), 0);
    let octets = champignon();
    mycelium_objet_recevoir(octets.len() as u32);
    let (debut, fin) = octets.split_at(1000);
    for quatre in debut.as_chunks::<4>().0 {
        mycelium_objet_mot(u32::from_le_bytes(*quatre));
    }
    assert_eq!(mycelium_objet_decouper(), 0, "il en manque");
    for quatre in fin.as_chunks::<4>().0 {
        mycelium_objet_mot(u32::from_le_bytes(*quatre));
    }
    // Des octets de trop sont ignorés.
    mycelium_objet_mot(u32::MAX);
    assert_eq!(mycelium_objet_decouper(), 1);
    assert_eq!(mycelium_objet_decouper(), 0, "un fichier découpé est oublié");
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn l_empreinte_gardee_suit_la_colonie() {
    let _seul = seul();
    mycelium_objet_exemple();
    let cases = cases_posees();
    mycelium_colonie_choisir(SCENE_OBJET);
    mycelium_colonie_demarrer(2);
    let mut vues = vec![empreinte()];
    for pas in 1..=3 {
        mycelium_colonie_avancer(1);
        vues.push(empreinte());
        assert_eq!(empreinte(), colonie(&cases, 2, pas), "au pas {pas}, lue deux fois");
    }
    mycelium_colonie_avancer(0);
    assert_eq!(empreinte(), vues[3]);
    mycelium_colonie_demarrer(2);
    assert_eq!(empreinte(), vues[0], "un démarrage oublie l'empreinte");
    vues.sort();
    vues.dedup();
    assert_eq!(vues.len(), 4);
}
