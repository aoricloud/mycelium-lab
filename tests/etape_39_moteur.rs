//! Étape 39 : la colonie qu'on écrase dans un objet, du côté du moteur.
//!
//! 1. `les_reglages_ne_changent_que_le_pas_et_les_soudures` ;
//! 2. `on_choisit_la_colonie_de_l_objet_pose` : le choix, ses refus, et ce qui le remet à zéro ;
//! 3. `la_scene_11_est_la_colonie_choisie` : la même que celle du moteur natif, avec son empreinte de référence, et son essai ;
//! 4. `le_fichier_du_champignon_ecrase_se_refait` : des lignes de `references/objet-ecrase.txt`, au bit près.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, ecraser};
use mycelium_lab::moule3d::part_remplie;
use mycelium_lab::objet3d::{COTE, COUCHES_A_ECRASER, Cases, REGLAGES, REGLAGES_A_ECRASER, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::*;
use mycelium_lab::vitrine_objet3d::*;

/// Les vitrines ont un état global : ces tests passent un à un.
static UN_A_LA_FOIS: Mutex<()> = Mutex::new(());

fn seul() -> MutexGuard<'static, ()> {
    UN_A_LA_FOIS.lock().unwrap_or_else(|e| e.into_inner())
}

fn lire(chemin: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin))
        .unwrap_or_else(|e| panic!("{chemin} : {e}"))
}

fn champignon() -> Cases {
    let octets = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios/objets/champignon.stl"));
    let triangles = lire_stl(&octets.expect("le champignon est là")).expect("il se lit");
    decouper(&triangles, COTE).expect("il se découpe").cases
}

fn colonie(cases: &Cases, reglages: &str, graine: u64) -> Colonie3d {
    let scenario = lire_scenario_colonie3d(&cases.scenario(reglages).expect("des cases")).expect("il se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie naît");
    colonie.avancer_n(scenario.duree);
    colonie
}

/// L'empreinte de la colonie de la page, en hexadécimal.
fn empreinte_de_la_page() -> String {
    (0..8).map(|i| format!("{:08x}", mycelium_colonie_empreinte_mot(i))).collect()
}

/// Pose une boîte pleine.
fn poser_pleine(l: u32, h: u32, p: u32) {
    assert_eq!(mycelium_objet_poser(l, h, p), 1);
    for z in 0..p {
        for y in 0..h {
            mycelium_objet_poser_rangee(y, z, u32::MAX);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-39"), ignore)]
fn les_reglages_ne_changent_que_le_pas_et_les_soudures() {
    let remplit: Vec<&str> = REGLAGES.lines().collect();
    let ecrase: Vec<&str> = REGLAGES_A_ECRASER.lines().collect();
    let neuves: Vec<&&str> = ecrase.iter().filter(|ligne| !remplit.contains(ligne)).collect();
    let otees: Vec<&&str> = remplit.iter().filter(|ligne| !ecrase.contains(ligne)).collect();
    assert_eq!(neuves, [&"croissance 1.0 12 35 20", &"anastomose 0.5 10"]);
    assert_eq!(otees, [&"croissance 0.6 12 35 20"]);
    let piece = lire("scenarios/colonie-piece.txt");
    assert!(piece.lines().any(|ligne| ligne == "anastomose 0.5 10"), "l'anastomose est celle de la pièce");
}

#[test]
#[cfg_attr(not(feature = "etape-39"), ignore)]
fn on_choisit_la_colonie_de_l_objet_pose() {
    let _seul = seul();
    assert_eq!(COUCHES_A_ECRASER, 3, "une couche par plaque, et une entre les deux");
    assert_eq!(EPAISSEUR as usize * 2 + 1, COUCHES_A_ECRASER);
    let texte = |reglages: &str, (l, h, p): (usize, usize, usize)| {
        Cases { largeur: l, hauteur: h, profondeur: p, libres: vec![true; l * h * p] }.scenario(reglages)
    };
    // Trop plat : refusé, sans rien changer. Revenir à celle qui remplit est toujours permis.
    for p in 1..COUCHES_A_ECRASER {
        poser_pleine(9, 7, p as u32);
        for (oui, rendu) in [(1, 0), (0, 1)] {
            assert_eq!(mycelium_objet_a_ecraser(oui), rendu);
            assert_eq!(scenario_de_l_objet_pose(), texte(REGLAGES, (9, 7, p)));
        }
    }
    // Assez haut : tout nombre non nul choisit celle qu'on écrase, 0 revient à l'autre.
    poser_pleine(9, 7, 3);
    for oui in [1, 2, u32::MAX] {
        assert_eq!(scenario_de_l_objet_pose(), texte(REGLAGES, (9, 7, 3)));
        assert_eq!(mycelium_objet_a_ecraser(oui), 1);
        assert_eq!(scenario_de_l_objet_pose(), texte(REGLAGES_A_ECRASER, (9, 7, 3)));
        assert_eq!(mycelium_objet_a_ecraser(0), 1);
    }
    // Un objet qu'on pose, par chacune des trois portes, revient à celle qui remplit.
    let stl = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios/objets/champignon.stl")).expect("lu");
    let decoupe = || {
        assert_eq!(mycelium_objet_recevoir(stl.len() as u32), 1);
        for quatre in stl.chunks(4) {
            let mut mot = [0; 4];
            mot[..quatre.len()].copy_from_slice(quatre);
            mycelium_objet_mot(u32::from_le_bytes(mot));
        }
        assert_eq!(mycelium_objet_decouper(), 1);
    };
    let attendu = champignon().scenario(REGLAGES);
    for (nom, poser) in
        [("l'exemple", &(|| assert_eq!(mycelium_objet_exemple(), 1)) as &dyn Fn()), ("la découpe", &decoupe)]
    {
        assert_eq!(mycelium_objet_a_ecraser(1), 1);
        poser();
        assert_eq!(scenario_de_l_objet_pose(), attendu, "{nom}");
    }
    assert_eq!(mycelium_objet_a_ecraser(1), 1);
    poser_pleine(9, 7, 3);
    assert_eq!(scenario_de_l_objet_pose(), texte(REGLAGES, (9, 7, 3)), "les cases reposées");
    // Un fichier refusé laisse l'objet, et le choix.
    assert_eq!(mycelium_objet_a_ecraser(1), 1);
    assert_eq!(mycelium_objet_recevoir(4), 1);
    mycelium_objet_mot(0);
    assert_eq!(mycelium_objet_decouper(), 3);
    assert_eq!(scenario_de_l_objet_pose(), texte(REGLAGES_A_ECRASER, (9, 7, 3)));
    mycelium_objet_a_ecraser(0);
}

#[test]
#[cfg_attr(not(feature = "etape-39"), ignore)]
fn la_scene_11_est_la_colonie_choisie() {
    let _seul = seul();
    assert_eq!(mycelium_objet_exemple(), 1);
    let cases = champignon();
    let references = ["references/colonie-objet.empreinte", "references/colonie-objet-a-ecraser.empreinte"];
    for (oui, reglages) in [(0, REGLAGES), (1, REGLAGES_A_ECRASER)] {
        assert_eq!((mycelium_objet_a_ecraser(oui), mycelium_colonie_choisir(SCENE_OBJET)), (1, 1));
        mycelium_colonie_demarrer(1);
        mycelium_colonie_avancer(mycelium_colonie_duree());
        let native = colonie(&cases, reglages, 1);
        assert_eq!(empreinte_de_la_page(), native.empreinte());
        assert_eq!(native.empreinte(), lire(references[oui as usize]).trim());
        assert_eq!(mycelium_colonie_anastomoses() > 0, oui == 1, "l'une se soude, l'autre non");
        let essai = ecraser(&native, HYPHE, EPAISSEUR, DELTA);
        assert_eq!(mycelium_colonie_ecraser(), code_d_issue(&essai));
        if let Ok(essai) = essai {
            assert_eq!(mycelium_colonie_raideur().to_bits(), essai.poussee.raideur.to_bits());
        }
    }
    assert_eq!(mycelium_colonie_issue(), ISSUE_TRAVERSE, "celle qu'on écrase relie les deux plaques");
    mycelium_objet_a_ecraser(0);
}

#[test]
#[cfg_attr(not(feature = "etape-39"), ignore)]
fn le_fichier_du_champignon_ecrase_se_refait() {
    let fichier = lire("references/objet-ecrase.txt");
    let lignes: Vec<Vec<&str>> =
        fichier.lines().filter(|l| !l.starts_with('#')).map(|l| l.split(' ').collect()).collect();
    let attendues = (1..=100).map(|g| ("a-ecraser", g)).chain((1..=20).map(|g| ("remplit", g)));
    assert_eq!(lignes.len(), 120);
    for (ligne, (nom, graine)) in lignes.iter().zip(attendues) {
        assert_eq!((ligne.len(), ligne[0], ligne[1]), (5, nom, graine.to_string().as_str()));
    }
    let cases = champignon();
    // La plus molle, la plus raide, les deux du milieu, les deux qui ne relient pas, la première ; et deux refus.
    let mut refaites = 0;
    for (nom, graine) in
        [81, 40, 7, 94, 25, 89, 1].map(|g| ("a-ecraser", g)).into_iter().chain([("remplit", 1), ("remplit", 20)])
    {
        let colonie = colonie(&cases, if nom == "remplit" { REGLAGES } else { REGLAGES_A_ECRASER }, graine);
        let essai = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA);
        let raideur = essai.as_ref().map_or(0.0, |e| e.poussee.raideur);
        let ligne = format!("{nom} {graine} {} {raideur:?} {:?}", code_d_issue(&essai), part_remplie(&colonie));
        assert!(fichier.lines().any(|l| l == ligne), "« {ligne} » n'est pas dans le fichier");
        refaites += 1;
    }
    assert_eq!(refaites, 9);
}
