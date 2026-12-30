//! Étape 38 : les bords du pont de l'objet déposé (`vitrine_objet3d`), ce que le juge de la marche 6 a vu passer entre les
//! autres tests.
//!
//! 1. `un_fichier_annonce_fait_oublier_les_octets_du_precedent` : un fichier donné à moitié, puis un autre annoncé ;
//! 2. `rien_a_decouper_efface_le_detail_du_refus_d_avant` : le code 0 a toujours le détail 0 ;
//! 3. `le_bit_x_d_une_rangee_est_la_case_x` : des rangées qui ne se lisent pas pareil dans les deux sens ;
//! 4. `la_page_garde_ses_lignes_que_le_faux_navigateur_ne_joue_pas` : cinq lignes de `docs/colonie.js`, tenues par leur texte.
//!
//! Les deux vitrines ont un état global : ces tests passent l'un après l'autre.

#[path = "etape_37/solides.rs"]
mod solides;

use std::sync::{Mutex, MutexGuard};

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::objet3d::{COTE, Cases, REGLAGES, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::*;
use mycelium_lab::vitrine_objet3d::*;
use solides::{binaire, en_f32, pave};

static UN_A_LA_FOIS: Mutex<()> = Mutex::new(());

fn seul() -> MutexGuard<'static, ()> {
    UN_A_LA_FOIS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Donne des octets au pont, quatre par quatre.
fn donner(octets: &[u8]) {
    for quatre in octets.chunks(4) {
        let mut mot = [0; 4];
        mot[..quatre.len()].copy_from_slice(quatre);
        mycelium_objet_mot(u32::from_le_bytes(mot));
    }
}

/// Les cases de l'objet posé, lues rangée par rangée.
fn cases_posees() -> Cases {
    let [largeur, hauteur, profondeur] = [0, 1, 2].map(|k| mycelium_objet_dimension(k) as usize);
    let mut libres = Vec::new();
    for z in 0..profondeur {
        for y in 0..hauteur {
            let mot = mycelium_objet_rangee(y as u32, z as u32);
            libres.extend((0..largeur).map(|x| mot >> x & 1 == 1));
        }
    }
    Cases { largeur, hauteur, profondeur, libres }
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn un_fichier_annonce_fait_oublier_les_octets_du_precedent() {
    let _seul = seul();
    let premier = binaire(b"un", &en_f32(&pave([0; 3], [32, 16, 8])));
    let second = binaire(b"deux", &en_f32(&pave([0; 3], [5, 32, 9])));
    // Le premier fichier s'arrête en chemin : ses 300 premiers octets sont donnés, et il n'ira pas plus loin.
    assert_eq!(mycelium_objet_recevoir(premier.len() as u32), 1);
    donner(&premier[..300]);
    assert_eq!(mycelium_objet_decouper(), 0, "il en manque");
    // Le second est annoncé : il se découpe comme s'il était seul.
    assert_eq!(mycelium_objet_recevoir(second.len() as u32), 1);
    donner(&second);
    assert_eq!(mycelium_objet_decouper(), 1, "les octets du premier ne sont plus là");
    let attendu = lire_stl(&second).and_then(|triangles| decouper(&triangles, COTE)).expect("le second se découpe");
    assert_eq!(cases_posees(), attendu.cases);
    assert_eq!((cases_posees().largeur, cases_posees().hauteur, cases_posees().profondeur), (5, 32, 9));
    // Un fichier trop gros est refusé, et fait oublier lui aussi ce qui précède.
    assert_eq!(mycelium_objet_recevoir(premier.len() as u32), 1);
    donner(&premier[..300]);
    assert_eq!(mycelium_objet_recevoir(u32::MAX), 0);
    assert_eq!(mycelium_objet_recevoir(second.len() as u32), 1);
    donner(&second);
    assert_eq!(mycelium_objet_decouper(), 1);
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn rien_a_decouper_efface_le_detail_du_refus_d_avant() {
    let _seul = seul();
    // Un texte coupé : le code 4, et la ligne 3.
    let coupe = b"solid a\nfacet\n";
    assert_eq!(mycelium_objet_recevoir(coupe.len() as u32), 1);
    donner(coupe);
    assert_eq!((mycelium_objet_decouper(), mycelium_objet_detail()), (4, 3));
    // Plus rien n'est annoncé : le code 0, et son détail est 0, pas celui du refus d'avant.
    assert_eq!((mycelium_objet_decouper(), mycelium_objet_detail()), (0, 0), "rien à découper");
    // Un fichier dont il manque des octets : le code 0 aussi.
    assert_eq!(mycelium_objet_recevoir(coupe.len() as u32), 1);
    donner(coupe);
    assert_eq!((mycelium_objet_decouper(), mycelium_objet_detail()), (4, 3));
    assert_eq!(mycelium_objet_recevoir(coupe.len() as u32), 1);
    donner(&coupe[..4]);
    assert_eq!((mycelium_objet_decouper(), mycelium_objet_detail()), (0, 0), "il en manque");
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn le_bit_x_d_une_rangee_est_la_case_x() {
    let _seul = seul();
    // Un escalier de 8 × 6 × 5 cases : la rangée (y, z) a ses 2 + y + z premières cases, huit au plus. Aucune rangée courte
    // n'est la même lue dans l'autre sens. La case x est prise si le bit x du mot vaut 1.
    let (largeur, hauteur, profondeur) = (8usize, 6usize, 5usize);
    let mot = |y: usize, z: usize| (1u32 << (2 + y + z).min(8)) - 1;
    let libres = (0..hauteur * profondeur)
        .flat_map(|i| (0..largeur).map(move |x| mot(i % hauteur, i / hauteur) >> x & 1 == 1))
        .collect();
    let cases = Cases { largeur, hauteur, profondeur, libres };
    assert_eq!(mycelium_objet_poser(8, 6, 5), 1);
    for i in 0..hauteur * profondeur {
        mycelium_objet_poser_rangee((i % hauteur) as u32, (i / hauteur) as u32, mot(i % hauteur, i / hauteur));
    }
    assert_eq!(cases_posees(), cases, "les rangées relues");
    assert_eq!(mycelium_objet_cases() as usize, cases.nombre());
    assert_eq!(mycelium_objet_rangee(0, 0), 0b11, "la rangée (0, 0) : les cases 0 et 1");
    // La colonie de la vitrine pousse dans ces cases-là, pas dans leur reflet : la même que celle du moteur.
    assert_eq!(mycelium_colonie_choisir(SCENE_OBJET), 1);
    mycelium_colonie_demarrer(4);
    mycelium_colonie_avancer(40);
    let de_la_vitrine: String = (0..8).map(|i| format!("{:08x}", mycelium_colonie_empreinte_mot(i))).collect();
    let scenario = lire_scenario_colonie3d(&cases.scenario(REGLAGES).expect("des cases")).expect("il se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, 4).expect("la colonie naît");
    colonie.avancer_n(40);
    assert_eq!(de_la_vitrine, colonie.empreinte());
    assert!(colonie.segments().len() > 100, "la colonie pousse : {} filaments", colonie.segments().len());
    // L'escalier retourné en x est un autre objet, et sa colonie une autre colonie.
    let reflet: Vec<bool> = cases.libres.chunks(largeur).flat_map(|rangee| rangee.iter().rev().copied()).collect();
    let reflet = Cases { libres: reflet, ..cases.clone() };
    let scenario = lire_scenario_colonie3d(&reflet.scenario(REGLAGES).expect("des cases")).expect("il se lit");
    let mut autre = Colonie3d::nouvelle(&scenario, 4).expect("la colonie naît");
    autre.avancer_n(40);
    assert_ne!(autre.empreinte(), colonie.empreinte());
}

/// Ce que la page jouée sans navigateur (`etape_38_page.rs`) ne voit pas : un faux fil n'a pas d'erreur à lui, un faux
/// dessin n'a pas de faces, et ses fichiers n'ont ni sommet infini ni colonie à demi morte. Ces lignes du code de la page
/// sont donc tenues par leur texte.
#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn la_page_garde_ses_lignes_que_le_faux_navigateur_ne_joue_pas() {
    let chemin = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/colonie.js");
    let code = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
    let code = code.split_whitespace().collect::<Vec<&str>>().join(" ");
    for (ligne, fois) in [
        // Le rang du triangle et le numéro de la ligne sont ceux du moteur, tels quels.
        ("5: `son triangle ${entier(detail)} a un sommet qui n'est pas un nombre`,", 1),
        ("4: `il commence comme un STL en texte, et ne se lit plus à la ligne ${entier(detail)}`,", 1),
        // Une colonie morte près de sa spore : plus de pointe, et moins d'un dixième des cases.
        ("const morte = fini && m.mycelium_colonie_pointes() === 0 && m.mycelium_colonie_part_remplie() < 0.1;", 1),
        // Les faces d'un objet se dessinent aussi au bord de sa boîte.
        ("const dehors = e.scene === SCENE_OBJET;", 1),
        // Un fil remplacé ne dit plus rien, qu'il réponde ou qu'il échoue ; une erreur du fil est un refus, dit au visiteur.
        ("if (vue.decoupe !== fil) return;", 2),
        ("refuser(\"sa lecture s'est arrêtée ; la mémoire a peut-être manqué\");", 1),
        (
            "fil.onerror = (evenement) => { evenement.preventDefault(); if (vue.decoupe !== fil) return; arreterDecoupe();",
            1,
        ),
    ] {
        assert_eq!(code.matches(ligne).count(), fois, "colonie.js a {fois} fois « {ligne} »");
    }
}
