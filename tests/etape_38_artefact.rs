//! Étape 38 : le module de la page (`docs/mycelium.wasm`) et le fil de la découpe (`docs/decoupe.js`), joués par Node.
//!
//! 1. `le_fil_decoupe_comme_le_calcul_natif` : des objets au hasard, binaires et en texte, fermés, troués ou retournés, et des
//!    fichiers mauvais, donnés au vrai fil : les mêmes nombres, au bit près, et la même colonie que le moteur natif ;
//!    la dernière ligne est l'empreinte de référence du champignon ;
//! 2. `le_fil_n_ouvre_aucune_adresse` : son texte n'emploie que le module et le fichier ; ni la page ni lui n'écrivent de
//!    HTML.

#[path = "etape_13/outils.rs"]
mod outils;
#[path = "etape_37/solides.rs"]
mod solides;

use std::path::{Path, PathBuf};
use std::process::Command;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::objet3d::{COTE, ErreurObjet, REGLAGES, Triangle, decouper, lire_stl};
use outils::Hasard;
use solides::{binaire, texte};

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

/// Un objet au hasard, dont les coordonnées ne sont pas entières : quelques tétraèdres et pavés, parfois abîmés.
fn objet(h: &mut Hasard) -> Vec<Triangle> {
    let mut triangles = Vec::new();
    for _ in 0..1 + h.jusqu_a(4) {
        let mut place = || std::array::from_fn(|_| h.jusqu_a(2000) as i64);
        let (a, b, c, d): ([i64; 3], _, _, _) = (place(), place(), place(), place());
        triangles.extend(if a[0] % 2 == 0 {
            solides::tetraedre([a, b, c, d])
        } else {
            solides::pave(std::array::from_fn(|k| a[k].min(b[k])), std::array::from_fn(|k| a[k].max(b[k]) + 40))
        });
    }
    let mut triangles: Vec<Triangle> =
        solides::en_f32(&triangles).into_iter().map(|t| t.map(|p| p.map(|v| v / 7.0 - 100.0))).collect();
    let rang = h.jusqu_a(triangles.len());
    match h.jusqu_a(4) {
        0 => drop(triangles.remove(rang)),
        1 => triangles[rang].swap(0, 1),
        _ => {}
    }
    triangles
}

/// La ligne que `objet-wasm.mjs` doit écrire pour ce fichier.
fn ligne_native(octets: &[u8]) -> String {
    let objet = match lire_stl(octets).and_then(|triangles| decouper(&triangles, COTE)) {
        Ok(objet) => objet,
        Err(ErreurObjet::TropGros) => return "2 0".to_string(),
        Err(ErreurObjet::PasUnStl) => return "3 0".to_string(),
        Err(ErreurObjet::TexteInvalide(ligne)) => return format!("4 {ligne}"),
        Err(ErreurObjet::NombreInvalide(rang)) => return format!("5 {rang}"),
        Err(ErreurObjet::SansTriangle) => return "6 0".to_string(),
        Err(ErreurObjet::TropMince) => return "7 0".to_string(),
        Err(ErreurObjet::TropOuvert(points)) => return format!("8 {points}"),
    };
    let c = &objet.cases;
    let scenario = lire_scenario_colonie3d(&c.scenario(REGLAGES).expect("des cases")).expect("il se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, 1).expect("la colonie naît");
    colonie.avancer_n(20);
    format!(
        "1 {} {} {} {} {} {:016x} {} {} {}",
        c.largeur,
        c.hauteur,
        c.profondeur,
        c.nombre(),
        objet.triangles,
        objet.cote_de_case.to_bits(),
        objet.aretes_ouvertes,
        objet.morceaux,
        colonie.empreinte()
    )
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn le_fil_decoupe_comme_le_calcul_natif() {
    if !node_est_la() {
        return;
    }
    let dossier = std::env::temp_dir().join(format!("mycelium-objets-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).expect("un dossier");
    let mut h = Hasard(3801);
    let mut fichiers: Vec<Vec<u8>> = (0..24)
        .map(|n| {
            let triangles = objet(&mut h);
            if n % 2 == 0 { binaire(b"objet", &triangles) } else { texte("objet", &triangles).into_bytes() }
        })
        .collect();
    let coupe = fichiers[1][..fichiers[1].len() / 2].to_vec();
    fichiers.extend([coupe, b"rien".to_vec(), binaire(b"", &[]), binaire(b"", &[[[1.0, 2.0, 3.0]; 3]])]);
    fichiers.push(binaire(b"", &[[[1.0, f32::NAN, 3.0]; 3]]));
    let chemins: Vec<PathBuf> = (0..fichiers.len()).map(|n| dossier.join(format!("{n}.stl"))).collect();
    for (chemin, octets) in chemins.iter().zip(&fichiers) {
        std::fs::write(chemin, octets).expect("le fichier s'écrit");
    }
    let sortie = Command::new("node")
        .arg(racine().join("tests/etape_38/objet-wasm.mjs"))
        .arg(racine().join("docs/mycelium.wasm"))
        .arg(racine().join("docs/decoupe.js"))
        .args(&chemins)
        .output()
        .unwrap_or_else(|e| panic!("le lancement de Node échoue : {e}"));
    std::fs::remove_dir_all(&dossier).expect("le dossier s'efface");
    assert!(sortie.status.success(), "objet-wasm.mjs : {}", String::from_utf8_lossy(&sortie.stderr));
    let obtenu = String::from_utf8(sortie.stdout).expect("de l'UTF-8");
    let lignes: Vec<&str> = obtenu.lines().collect();
    assert_eq!(lignes.len(), fichiers.len() + 1);
    let mut codes = std::collections::BTreeMap::new();
    for (n, (ligne, octets)) in lignes.iter().zip(&fichiers).enumerate() {
        assert_eq!(*ligne, ligne_native(octets), "le fichier {n}");
        *codes.entry(ligne.split(' ').next().expect("un code").to_string()).or_insert(0) += 1;
    }
    assert!(codes["1"] >= 18, "des objets de toute sorte : {codes:?}");
    assert!(["3", "4", "5", "6", "7"].iter().all(|code| codes.contains_key(*code)), "des refus : {codes:?}");
    assert_eq!(lignes[fichiers.len()], lire("references/colonie-objet.empreinte").trim(), "le champignon, graine 1");
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn le_fil_n_ouvre_aucune_adresse() {
    let sans_commentaires = |texte: String| -> String {
        texte.lines().filter(|ligne| !ligne.trim_start().starts_with("//")).map(|ligne| format!("{ligne}\n")).collect()
    };
    let fil = sans_commentaires(lire("docs/decoupe.js"));
    for interdit in [
        "fetch",
        "import",
        "http",
        "XMLHttpRequest",
        "WebSocket",
        "EventSource",
        "sendBeacon",
        "eval(",
        ".wasm",
        "Function(",
    ] {
        assert!(!fil.contains(interdit), "decoupe.js contient « {interdit} »");
    }
    assert_eq!(fil.matches("fichier.arrayBuffer()").count(), 1, "le fil lit le fichier, une fois");
    let page = sans_commentaires(lire("docs/colonie.js"));
    for interdit in [
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        "document.write",
        "XMLHttpRequest",
        "WebSocket",
        "EventSource",
        "sendBeacon",
        "FormData",
        "localStorage",
        "sessionStorage",
        "indexedDB",
    ] {
        assert!(!page.contains(interdit), "colonie.js contient « {interdit} »");
    }
    assert_eq!(page.matches("fetch(").count(), 1, "un seul `fetch`, celui du module");
    let html = lire("docs/colonie.html");
    assert!(!html.contains("<form"), "un fichier choisi ne part dans aucun formulaire");
}
