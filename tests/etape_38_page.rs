//! Étape 38 : la page de l'objet déposé (`docs/colonie.html`, `docs/colonie.js`).
//!
//! 1. `la_douzieme_scene_est_l_objet_depose` : son `<option>`, son bloc, son champ de fichier et ses éléments ;
//! 2. `la_page_dit_les_nombres_du_code` : 32 Mo, 32 cases, 20 secondes, et que le fichier ne
//!    part nulle part ;
//! 3. `la_page_jouee_sans_navigateur_lit_refuse_et_montre` : `tests/etape_38/page-wasm.mjs`, contre
//!    `tests/etape_38/page-attendue.txt` ; avant Node, les nombres de ses colonies sont refaits par le moteur.

#[path = "etape_37/solides.rs"]
mod solides;

use std::path::Path;
use std::process::Command;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::moule3d::part_remplie;
use mycelium_lab::objet3d::{COTE, Cases, OCTETS_MAX, REGLAGES, SEUIL, SOUS, decouper, lire_stl};
use solides::{binaire, en_f32, pave, tetraedre, texte};

fn racine() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn lire(chemin: &str) -> String {
    std::fs::read_to_string(racine().join(chemin)).unwrap_or_else(|e| panic!("{chemin} : {e}"))
}

fn sans_blancs(texte: &str) -> String {
    texte.split_whitespace().collect::<Vec<&str>>().join(" ")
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
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn la_douzieme_scene_est_l_objet_depose() {
    let (html, code) = (lire("docs/colonie.html"), lire("docs/colonie.js"));
    let suite = "<option value=\"10\">La pièce choisie et l'ordinaire</option> \
                 <option value=\"11\">Votre objet (un fichier STL)</option> </select>";
    assert!(sans_blancs(&html).contains(suite), "la douzième <option> est la dernière");
    for morceau in [
        "<section class=\"bloc\" id=\"bloc-objet\" hidden>",
        "<label class=\"depot\" id=\"depot\">",
        "<input id=\"fichier\" type=\"file\" accept=\".stl,model/stl\">",
        "<p class=\"etat\" id=\"etat-objet\" role=\"status\"></p>",
        "<button id=\"exemple\" type=\"button\">Revenir au champignon</button>",
    ] {
        assert_eq!(html.matches(morceau).count(), 1, "colonie.html a « {morceau} »");
    }
    let bloc = &html[html.find("id=\"bloc-objet\"").expect("le bloc")..];
    let bloc = &bloc[..bloc.find("</section>").expect("sa fin")];
    for nom in ["nom", "boite", "cases", "cote", "triangles", "surface", "morceaux"] {
        assert!(bloc.contains(&format!("<output id=\"{nom}-objet\">—</output>")), "la sortie {nom}-objet");
        assert!(code.contains(&format!("getElementById(\"{nom}-objet\")")), "colonie.js demande {nom}-objet");
    }
    assert!(code.contains("const SCENE_OBJET = 11;"));
    // L'empreinte du champignon vient la dernière, à la place de la scène 11.
    let empreinte = lire("references/colonie-objet.empreinte");
    let fin = format!("  \"{}\",\n];\nconst GRAINE_DE_REFERENCE = 1;", empreinte.trim());
    assert_eq!(code.matches(&fin).count(), 1, "l'empreinte de la scène 11");
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn la_page_dit_les_nombres_du_code() {
    let (html, code) = (sans_blancs(&lire("docs/colonie.html")), sans_blancs(&lire("docs/colonie.js")));
    assert_eq!(OCTETS_MAX, 32 << 20, "32 Mo");
    assert!(html.contains("32 Mo au plus. Il est lu dans votre navigateur et n'est envoyé nulle part."));
    assert!(code.contains("if (fichier.size > m.mycelium_objet_octets_max()) {"));
    assert!(code.contains("2: \"il est trop gros : 32 Mo au plus\","));
    assert_eq!((COTE, SOUS * SOUS * SOUS, SEUIL), (32, 512, 8), "32 cases, 8 points sur 512");
    assert!(html.contains("L'objet est mis à l'échelle : 32 cases à son plus grand côté, parfois moins"));
    assert!(html.contains("Une case est prise dès que l'objet en occupe un petit coin"));
    assert!(html.contains("une paroi de moins d'un cinquième de case peut se trouer"));
    assert!(code.contains("7: \"l'objet est trop mince : découpé en 32 cases, il n'en reste rien\","));
    assert!(code.contains("const GARDE_DECOUPE = 20;") && code.contains("}, GARDE_DECOUPE * 1000);"));
    assert!(html.contains("Et un objet à vous : déposez un fichier STL, la colonie pousse dedans."));
    // La nourriture est partout la même, et rien d'autre ne guide les pointes : ce que dit la description.
    assert!(code.contains(
        "la colonie part de son cœur et pousse dedans, sans en sortir. \" + \"La nourriture y est partout la même."
    ));
    let mots: Vec<&str> = REGLAGES.lines().filter_map(|ligne| ligne.split(' ').next()).collect();
    assert_eq!(mots, ["substrat", "croissance", "couplage", "thigmotropisme", "duree"]);
    // Le bout du fil est dit dans son en-tête, et le code n'envoie le fichier qu'à lui.
    assert_eq!(code.matches("fil.postMessage({ module: vue.compile, fichier });").count(), 1);
    assert_eq!(code.matches("new Worker(\"decoupe.js\")").count(), 1);
}

/// Un bon fichier : un pavé et un petit tétraèdre à part ; il manque un triangle au pavé.
fn bon() -> Vec<u8> {
    let c = 1024;
    let mut triangles = pave([0; 3], [32 * c, 6 * c, 9 * c]);
    triangles.extend(tetraedre([[0, 20 * c, 0], [8 * c, 20 * c, 0], [0, 28 * c, 0], [0, 20 * c, 8 * c]]));
    triangles.remove(3);
    texte("un bon fichier", &en_f32(&triangles)).into_bytes()
}

/// Un barreau d'une case de côté et de 32 de long, de 4 unités par case.
fn barreau() -> Vec<u8> {
    let triangles = en_f32(&pave([0; 3], [4, 4, 128]));
    binaire(b"un barreau", &triangles)
}

fn cases_de(octets: &[u8]) -> Cases {
    lire_stl(octets).and_then(|triangles| decouper(&triangles, COTE)).expect("l'objet se découpe").cases
}

fn colonie(cases: &Cases, graine: u64) -> Colonie3d {
    let scenario = lire_scenario_colonie3d(&cases.scenario(REGLAGES).expect("des cases")).expect("il se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie naît");
    colonie.avancer_n(scenario.duree);
    colonie
}

/// La ligne `…_fin` de la page pour cette colonie, sans son verdict.
fn ligne_de_fin(cle: &str, colonie: &Colonie3d) -> String {
    let (filaments, part) = (colonie.segments().len(), 100.0 * part_remplie(colonie));
    format!("{cle}_fin=pas 150 / 150 ; filaments {filaments} ; {part:.1} % ; ")
}

/// La première graine où la colonie du barreau meurt près de sa spore : plus de pointe, et moins d'un dixième des cases.
fn graine_morte(cases: &Cases) -> u64 {
    (2..500)
        .find(|&graine| {
            let colonie = colonie(cases, graine);
            colonie.pointes() == 0 && part_remplie(&colonie) < 0.1
        })
        .expect("une colonie meurt dans le barreau")
}

#[test]
#[cfg_attr(not(feature = "etape-38"), ignore)]
fn la_page_jouee_sans_navigateur_lit_refuse_et_montre() {
    let attendu = lire("tests/etape_38/page-attendue.txt");
    let champignon = std::fs::read(racine().join("scenarios/objets/champignon.stl")).expect("le champignon");
    let (bon, barreau) = (bon(), barreau());
    let (du_bon, du_barreau) = (cases_de(&bon), cases_de(&barreau));
    let morte = graine_morte(&du_barreau);
    for (cle, colonie) in [
        ("exemple", colonie(&cases_de(&champignon), 1)),
        ("bon", colonie(&du_bon, 1)),
        ("graine_8", colonie(&du_bon, 8)),
        ("mauvais", colonie(&du_bon, 1)),
        ("morte", colonie(&du_barreau, morte)),
        ("retour", colonie(&cases_de(&champignon), 1)),
    ] {
        let debut = ligne_de_fin(cle, &colonie);
        assert!(attendu.lines().any(|ligne| ligne.starts_with(&debut)), "page-attendue.txt n'a pas « {debut} »");
    }
    assert!(attendu.contains(&format!("morte_etat=Avec la graine {morte}, la colonie s'est arrêtée près de sa spore")));
    if !node_est_la() {
        return;
    }
    let dossier = std::env::temp_dir().join(format!("mycelium-page38-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).expect("un dossier");
    let [un, deux, trois] = ["bon.stl", "barreau.stl", "mauvais.stl"].map(|nom| dossier.join(nom));
    std::fs::write(&un, &bon).expect("le bon");
    std::fs::write(&deux, &barreau).expect("le barreau");
    std::fs::write(&trois, &bon[..bon.len() / 2]).expect("le mauvais, coupé");
    let sortie = Command::new("node")
        .arg(racine().join("tests/etape_38/page-wasm.mjs"))
        .arg(racine().join("docs"))
        .args([&un, &deux])
        .arg(morte.to_string())
        .arg(&trois)
        .output()
        .unwrap_or_else(|e| panic!("le lancement de Node échoue : {e}"));
    std::fs::remove_dir_all(&dossier).expect("le dossier s'efface");
    let obtenu = String::from_utf8(sortie.stdout).expect("de l'UTF-8");
    assert!(sortie.status.success(), "page-wasm.mjs : {}\naprès\n{obtenu}", String::from_utf8_lossy(&sortie.stderr));
    for (rang, (o, a)) in obtenu.lines().zip(attendu.lines()).enumerate() {
        assert_eq!(o, a, "la ligne {} de tests/etape_38/page-attendue.txt", rang + 1);
    }
    assert_eq!(obtenu, attendu, "la page affiche tout tests/etape_38/page-attendue.txt, et rien d'autre");
}
