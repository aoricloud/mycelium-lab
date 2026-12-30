//! Étape 39 : « Écraser » dans la scène de l'objet déposé, sur la page.
//!
//! 1. `la_page_dit_les_nombres_du_code_et_du_fichier` : les nombres du bloc « Écraser la colonie » qui viennent du code et de
//!    `references/objet-ecrase.txt`, et ce qu'il dit de ce chiffre (la durée annoncée n'est pas vérifiée) ;
//! 2. `la_page_jouee_sans_navigateur_ecrase_l_objet` : `tests/etape_39/page-wasm.mjs` joue la page ; ce qu'elle affiche est
//!    `tests/etape_39/page-attendue.txt`, dont les nombres sont ceux du moteur natif.

#[path = "etape_37/solides.rs"]
mod solides;

use std::path::Path;
use std::process::Command;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{CASE_EN_MICROMETRES, HYPHE, ecraser, en_newtons_par_metre};
use mycelium_lab::moule3d::part_remplie;
use mycelium_lab::objet3d::{COTE, REGLAGES_A_ECRASER, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::{DELTA, EPAISSEUR};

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

/// `v` à `chiffres` chiffres significatifs, à la française, sans séparateur de milliers (les nombres d'ici sont petits).
fn francais(v: f64, chiffres: usize) -> String {
    let rang = format!("{v:.*e}", chiffres - 1).split_once('e').expect("un exposant").1.parse::<i32>().expect("entier");
    let decimales = (chiffres as i32 - 1 - rang).max(0) as usize;
    let texte = format!("{v:.decimales$}");
    let texte = if decimales > 0 { texte.trim_end_matches('0').trim_end_matches('.') } else { &texte };
    texte.replace('.', ",")
}

/// `n` avec une espace entre les milliers.
fn entier(n: usize) -> String {
    if n < 1000 { n.to_string() } else { format!("{} {:03}", n / 1000, n % 1000) }
}

#[test]
#[cfg_attr(not(feature = "etape-39"), ignore)]
fn la_page_dit_les_nombres_du_code_et_du_fichier() {
    let (html, code) = (lire("docs/colonie.html"), lire("docs/colonie.js"));
    let debut = html.find("id=\"bloc-objet-ecrase\" hidden>").expect("le bloc, caché au départ");
    let bloc = &html[debut..debut + html[debut..].find("</section>").expect("sa fin")];
    let bloc = bloc.split_whitespace().collect::<Vec<_>>().join(" ");

    let fichier = lire("references/objet-ecrase.txt");
    let colonnes = |nom: &str| -> Vec<(u32, f64, f64)> {
        fichier
            .lines()
            .filter_map(|l| l.strip_prefix(nom)?.strip_prefix(' '))
            .map(|l| {
                let c: Vec<&str> = l.split(' ').collect();
                (c[1].parse().expect("issue"), c[2].parse().expect("raideur"), c[3].parse().expect("part"))
            })
            .collect()
    };
    let (ecrasees, remplissent) = (colonnes("a-ecraser"), colonnes("remplit"));
    let mut raideurs: Vec<f64> = ecrasees.iter().filter(|e| e.0 == 1).map(|e| e.1).collect();
    raideurs.sort_by(f64::total_cmp);
    assert_eq!((ecrasees.len(), raideurs.len()), (100, 98), "deux graines sur cent ne relient pas");
    assert!(
        ecrasees.iter().all(|e| e.0 == 1 || (e.0 == 2 && e.2 < 0.1)),
        "les deux autres s'arrêtent près de leur spore"
    );
    let phrase = format!(
        "pour le champignon, de {} à {} µN par case sur les graines 1 à 100, sauf deux où la colonie s'arrête avant de \
         toucher les plaques.",
        francais(raideurs[0], 2),
        francais(raideurs[97], 2)
    );
    assert!(bloc.contains(&phrase), "le bloc ne dit pas « {phrase} »");
    let mut parts: Vec<f64> = ecrasees.iter().map(|e| e.2).collect();
    parts.sort_by(f64::total_cmp);
    assert!((0.45..0.55).contains(&parts[50]) && bloc.contains("environ la moitié des cases dans le champignon"));
    assert!(remplissent.len() == 20 && remplissent.iter().all(|e| e.0 == 5), "celle qui remplit : 20 refus sur 20");
    assert!(remplissent.iter().all(|e| e.2 > 0.8) && bloc.contains("que le calcul refuse presque toujours"));

    for (morceau, pourquoi) in [
        ("Le haut et le bas sont ceux du fichier (son axe z).", "la plaque du haut descend selon z"),
        ("celle du haut descend d'une case", "DELTA"),
        ("en bleu ceux qui sont comprimés, en rouge ceux qui sont tirés", "les couleurs, que page-wasm.mjs refait"),
        ("ce n'est pas celle de votre objet, ni celle d'un vrai mycélium", "ce que le chiffre n'est pas"),
        (
            "Dans le modèle, une case vaut 7 µm, un choix aussi, quelle que soit la taille de l'objet dans le fichier.",
            "l'échelle",
        ),
        ("<dt>Raideur, dans le modèle</dt>", "le nom du chiffre"),
        ("<button class=\"principal\" id=\"ecraser-objet\" type=\"button\">Écraser</button>", "le bouton"),
    ] {
        assert!(bloc.contains(morceau), "{pourquoi} : « {morceau} »");
    }
    // Ce que le chiffre n'est pas vient tout de suite après les nombres.
    let suite = &bloc[bloc.find("</dl>").expect("la fin des nombres")..];
    assert!(
        suite.starts_with("</dl> <p class=\"note\">Ce chiffre est la raideur des filaments simulés"),
        "l'ordre des notes"
    );
    assert_eq!((DELTA, CASE_EN_MICROMETRES), (1.0, 7.0));
    assert!(code.contains("const CASE_EN_MICROMETRES = 7;"));
    // Rien n'est promis d'un téléphone ni d'un vrai matériau.
    for mot in ["téléphone", "résiste", "solide", "MPa", "kPa"] {
        assert!(!bloc.contains(mot), "le bloc dit « {mot} »");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-39"), ignore)]
fn la_page_jouee_sans_navigateur_ecrase_l_objet() {
    let attendu = lire("tests/etape_39/page-attendue.txt");
    let ligne = |cle: &str| {
        attendu.lines().find_map(|l| l.strip_prefix(cle)?.strip_prefix('=')).unwrap_or_else(|| panic!("pas de {cle}"))
    };
    // Les nombres attendus sont ceux du moteur natif : à la fin, puis au premier pas où la colonie touche les plaques.
    let stl = std::fs::read(racine().join("scenarios/objets/champignon.stl")).expect("le champignon");
    let cases = lire_stl(&stl).and_then(|t| decouper(&t, COTE)).expect("il se découpe").cases;
    let scenario = lire_scenario_colonie3d(&cases.scenario(REGLAGES_A_ECRASER).expect("des cases")).expect("il se lit");
    for (cle, pas) in [("ecrasee", 150), ("tot", 77)] {
        let mut colonie = Colonie3d::nouvelle(&scenario, 1).expect("la colonie naît");
        colonie.avancer_n(pas);
        assert!(ligne(&format!("{cle}_etat")).starts_with(&format!("Écrasée au pas {pas}, avec la graine 1 : ")));
        let e = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA).expect("elle s'écrase");
        let efforts = &e.poussee.solution.as_ref().expect("une solution").efforts;
        let plus_grand = efforts.iter().map(|f| f.normal.abs()).fold(0.0, f64::max);
        let bloc = format!(
            "{} µN par case |  soit {} N/m | 32 cases, soit 0,224 mm | {} / {} | {} ({} nœuds) | {} | {} µN",
            francais(e.poussee.raideur, 3),
            francais(en_newtons_par_metre(e.poussee.raideur), 3),
            e.poussee.tenus,
            e.poussee.pousses,
            entier(e.graphe.poutres.len()),
            entier(e.graphe.noeuds.len()),
            e.graphe.ponts(),
            francais(plus_grand, 3)
        );
        assert_eq!(ligne(&format!("{cle}_bloc")), bloc);
        if pas == 150 {
            let fin = format!(
                "pas 150 / 150 ; filaments {} ; soudures {} ; {:.1} % ; La page ne compare pas cette colonie",
                colonie.segments().len(),
                colonie.nb_anastomoses(),
                100.0 * part_remplie(&colonie)
            );
            assert!(ligne("ecrasee_fin").starts_with(&fin), "« {fin} »");
        }
    }
    if !node_est_la() {
        return;
    }
    let plat = std::env::temp_dir().join(format!("mycelium-plat-{}.stl", std::process::id()));
    std::fs::write(&plat, solides::binaire(b"plat", &solides::en_f32(&solides::pave([0; 3], [32, 20, 2]))))
        .expect("écrit");
    let sortie = Command::new("node")
        .arg(racine().join("tests/etape_39/page-wasm.mjs"))
        .args([racine().join("docs"), plat.clone()])
        .output()
        .unwrap_or_else(|e| panic!("le lancement de Node échoue : {e}"));
    std::fs::remove_file(&plat).expect("le fichier s'efface");
    let obtenu = String::from_utf8(sortie.stdout).expect("de l'UTF-8");
    assert!(sortie.status.success(), "page-wasm.mjs : {}\naprès\n{obtenu}", String::from_utf8_lossy(&sortie.stderr));
    for (rang, (o, a)) in obtenu.lines().zip(attendu.lines()).enumerate() {
        assert_eq!(o, a, "la ligne {} de tests/etape_39/page-attendue.txt", rang + 1);
    }
    assert_eq!(obtenu, attendu, "la page affiche tout tests/etape_39/page-attendue.txt, et rien d'autre");
}
