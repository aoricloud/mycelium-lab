//! Étape 40 : « Télécharger » dans la scène de l'objet déposé, sur la page.
//!
//! 1. `la_page_dit_ce_que_le_fichier_contient` : le bloc « Repartir avec un fichier », l'épaisseur des tubes et ses réserves ;
//! 2. `la_page_jouee_sans_navigateur_donne_les_fichiers_du_moteur` : `tests/etape_40/page-wasm.mjs` joue la page ; ce qu'elle
//!    affiche est `tests/etape_40/page-attendue.txt`, dont les fichiers sont, au bit près, ceux du moteur natif.

#[path = "etape_37/solides.rs"]
mod solides;

use std::path::Path;
use std::process::Command;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, ecraser};
use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::fichier3d::{COTES, Place, RAYON, Trait3d, enchainer, entete, fiches, tubes};
use mycelium_lab::objet3d::{COTE, Objet, REGLAGES, REGLAGES_A_ECRASER, Triangle, decouper, lire_stl, trop_long};
use mycelium_lab::vitrine_colonie3d::{DELTA, EPAISSEUR};
use solides::{binaire, en_f32, pave};

fn racine() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn lire(chemin: &str) -> String {
    std::fs::read_to_string(racine().join(chemin)).unwrap_or_else(|e| panic!("{chemin} : {e}"))
}

/// Vrai si Node est là ; sur une machine de la CI, il doit l'être.
fn node_est_la() -> bool {
    let present = Command::new("node").arg("--version").output().map(|sortie| sortie.status.success()).unwrap_or(false);
    if !present {
        assert!(std::env::var_os("CI").is_none(), "Node est introuvable alors que la variable CI est définie");
        eprintln!("note : Node est absent, ce test ne vérifie rien sur ce poste");
    }
    present
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn la_page_dit_ce_que_le_fichier_contient() {
    let (html, code) = (lire("docs/colonie.html"), lire("docs/colonie.js"));
    let debut = html.find("id=\"bloc-fichier\" hidden>").expect("le bloc, caché au départ");
    let bloc = &html[debut..debut + html[debut..].find("</section>").expect("sa fin")];
    let bloc = bloc.split_whitespace().collect::<Vec<_>>().join(" ");
    let epaisseur = format!("un tube à six côtés, épais de {} case", (2.0 * RAYON).to_string().replace('.', ","));
    assert_eq!(COTES, 6);
    for morceau in [
        epaisseur.as_str(),
        "Il est fait dans votre navigateur",
        "à l'échelle et à la place de votre objet",
        "la colonie sans ses bouts qui pendent, telle qu'elle était avant que la plaque descende",
        "la colonie se pose sur l'objet (sur son plus grand morceau, s'il en a plusieurs) et le déborde par endroits",
        "Le champignon de l'exemple, lui, est posé à l'origine.",
        "un fichier STL n'en a pas",
        "un choix",
        "jusqu'à près d'une case et demie dans nos essais",
    ] {
        assert!(bloc.contains(morceau), "le bloc ne dit pas « {morceau} »");
    }
    // colonie.js n'a pas de quoi envoyer le fichier.
    for interdit in ["XMLHttpRequest", "sendBeacon", "FormData", "method:"] {
        assert!(!code.contains(interdit), "colonie.js contient « {interdit} »");
    }
    assert_eq!(code.matches("fetch(").count(), 1, "la page ne demande que son module");
    // Un refus de plus : un fichier trop long à découper.
    assert!(code.contains("9: \"ses triangles sont trop grands et trop nombreux pour être découpés ici\""));
}

/// Un pavé et une anse, à côté de zéro : une forme qui n'est pas la même selon les trois axes.
fn objet() -> Vec<u8> {
    let formes = [pave([0; 3], [12, 9, 16]), pave([12, 3, 2], [16, 6, 5]), pave([16, 3, 2], [19, 6, 14])].concat();
    let poses: Vec<Triangle> = en_f32(&formes)
        .iter()
        .map(|t| t.map(|s| [2.5 * s[0] + 1000.0, 2.5 * s[1] - 300.0, 2.5 * s[2] + 7.25]))
        .collect();
    binaire(b"un objet loin de zero", &poses)
}

/// Un fichier de grands triangles, trop long à découper.
fn fichier_trop_long() -> Vec<u8> {
    let c = 1024;
    let grand =
        [[[0, 0, 0], [32 * c, 0, 32 * c], [0, 32 * c, 32 * c]], [[0, 0, 0], [0, 32 * c, 32 * c], [32 * c, 0, 32 * c]]];
    let triangles = en_f32(&grand.repeat(3000));
    assert!(trop_long(&triangles, COTE));
    binaire(b"trop long", &triangles)
}

/// La fin de la ligne `…_fichier` : le type, la taille et l'empreinte du fichier de la colonie de l'objet, au pas donné.
fn ligne(objet: &Objet, place: Place, ecrase: bool, pas: u32) -> String {
    let reglages = if ecrase { REGLAGES_A_ECRASER } else { REGLAGES };
    let scenario = lire_scenario_colonie3d(&objet.cases.scenario(reglages).expect("des cases")).expect("il se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, 1).expect("la colonie naît");
    colonie.avancer_n(pas);
    let traits: Vec<Trait3d> = if ecrase {
        let reseau = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA).expect("elle s'écrase").graphe;
        let lieu = |i: usize| [reseau.noeuds[i].x, reseau.noeuds[i].y, reseau.noeuds[i].z];
        reseau.poutres.iter().map(|p| [lieu(p.a), lieu(p.b)]).collect()
    } else {
        colonie.segments().iter().map(|s| [[s.x0, s.y0, s.z0], [s.x1, s.y1, s.z1]]).collect()
    };
    let triangles: Vec<Triangle> =
        enchainer(&traits, RAYON).iter().flat_map(|chaine| tubes(chaine, RAYON, place)).collect();
    let octets = [entete(triangles.len() as u32).as_slice(), &fiches(&triangles)].concat();
    format!("model/stl {} {}", octets.len(), sha256_hex(&octets))
}

#[test]
#[cfg_attr(not(feature = "etape-40"), ignore)]
fn la_page_jouee_sans_navigateur_donne_les_fichiers_du_moteur() {
    let attendu = lire("tests/etape_40/page-attendue.txt");
    let decoupe = |octets: &[u8]| lire_stl(octets).and_then(|t| decouper(&t, COTE)).expect("l'objet se découpe");
    let champignon = decoupe(include_bytes!("../scenarios/objets/champignon.stl"));
    // L'exemple est posé à l'origine : le visiteur n'a pas son fichier.
    let ici = Place { cote: champignon.cote_de_case, origine: [0.0; 3] };
    let depose = decoupe(&objet());
    let la = Place { cote: depose.cote_de_case, origine: depose.origine };
    assert!((la.origine[0] - 1000.0).abs() < la.cote && (la.origine[1] + 300.0).abs() < la.cote, "loin de zéro");
    for (cle, nom, fichier) in [
        ("en_route", "champignon-colonie-1.stl", ligne(&champignon, ici, false, 40)),
        ("colonie", "champignon-colonie-1.stl", ligne(&champignon, ici, false, 150)),
        ("ecrase", "champignon-ecrase-1.stl", ligne(&champignon, ici, true, 150)),
        ("depose", "Mon <b>objet</b>.v2-colonie-1.stl", ligne(&depose, la, false, 150)),
        ("apres_refus", "Mon <b>objet</b>.v2-colonie-1.stl", ligne(&depose, la, false, 150)),
    ] {
        let ligne = format!("{cle}_fichier={nom} {fichier}");
        assert!(attendu.lines().any(|l| l == ligne), "page-attendue.txt n'a pas « {ligne} »");
    }
    if !node_est_la() {
        return;
    }
    let dossier = std::env::temp_dir().join(format!("mycelium-page40-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).expect("un dossier");
    let [un, deux] = ["objet.stl", "trop-long.stl"].map(|nom| dossier.join(nom));
    std::fs::write(&un, objet()).expect("l'objet");
    std::fs::write(&deux, fichier_trop_long()).expect("le fichier trop long");
    let sortie = Command::new("node")
        .arg(racine().join("tests/etape_40/page-wasm.mjs"))
        .arg(racine().join("docs"))
        .args([&un, &deux])
        .output()
        .unwrap_or_else(|e| panic!("le lancement de Node échoue : {e}"));
    std::fs::remove_dir_all(&dossier).expect("le dossier s'efface");
    let obtenu = String::from_utf8(sortie.stdout).expect("de l'UTF-8");
    assert!(sortie.status.success(), "page-wasm.mjs : {}\naprès\n{obtenu}", String::from_utf8_lossy(&sortie.stderr));
    for (rang, (o, a)) in obtenu.lines().zip(attendu.lines()).enumerate() {
        assert_eq!(o, a, "la ligne {} de tests/etape_40/page-attendue.txt", rang + 1);
    }
    assert_eq!(obtenu, attendu, "la page affiche tout tests/etape_40/page-attendue.txt, et rien d'autre");
}
