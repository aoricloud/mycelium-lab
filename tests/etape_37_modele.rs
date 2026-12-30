//! Étape 37 : la section de `MODELE.md` sur l'objet découpé en cases.
//!
//! `la_section_dit_les_nombres_du_code` : elle est écrite une fois, après celle de l'étape 36 ; les choix qu'elle donne sont
//! les constantes du code, et les nombres du champignon sont refaits par le moteur.

use std::path::Path;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::moule3d::part_remplie;
use mycelium_lab::objet3d::{COTE, DOUTE_MAX, FINESSE, OCTETS_MAX, REGLAGES, SEUIL, SOUS, decouper, lire_stl};

const TITRE: &str = "\n# L'objet déposé, découpé en cases (étape 37, marche 6 de la 3D)\n";

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn la_section_dit_les_nombres_du_code() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let modele = std::fs::read_to_string(racine.join("MODELE.md")).expect("MODELE.md");
    assert_eq!(modele.matches(TITRE).count(), 1, "le titre, une fois");
    let debut = modele.find(TITRE).expect("le titre");
    let etape_36 =
        modele.find("\n# La règle du bord partout, et la 9850 sur la page (étape 36)\n").expect("l'étape 36");
    assert!(etape_36 < debut, "après l'étape 36");
    let section = &modele[debut + 1..];
    let section =
        section[..section.find("\n# ").unwrap_or(section.len())].split_whitespace().collect::<Vec<_>>().join(" ");

    assert_eq!((COTE, FINESSE, SOUS.pow(3), SEUIL, DOUTE_MAX, OCTETS_MAX), (32, 1024, 512, 8, 5, 32 << 20));
    assert!(
        REGLAGES.contains("croissance 0.6 12 ") && REGLAGES.contains("duree 150\n") && !REGLAGES.contains("anastomose")
    );
    let octets = std::fs::read(racine.join("scenarios/objets/champignon.stl")).expect("le champignon");
    let objet = lire_stl(&octets).and_then(|triangles| decouper(&triangles, COTE)).expect("il se découpe");
    let scenario = lire_scenario_colonie3d(&objet.cases.scenario(REGLAGES).expect("des cases")).expect("il se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, 1).expect("la colonie naît");
    colonie.avancer_n(scenario.duree);
    let milliers = |n: usize| format!("{} {:03}", n / 1000, n % 1000);
    let champignon = format!(
        "a {} triangles et {} cases ; avec la graine 1, la colonie en atteint {:.0} % en {} filaments",
        objet.triangles,
        milliers(objet.cases.nombre()),
        100.0 * part_remplie(&colonie),
        milliers(colonie.segments().len())
    );
    for phrase in [
        champignon.as_str(),
        "L'objet est mis à l'échelle : son plus grand côté fait 32 cases.",
        "une grille de 1 024 pas par case",
        "a 512 points d'essai, un tous les huitièmes de case ; elle est prise si 8 au moins sont dans l'objet",
        "plus d'un point douteux pour cinq dans l'objet, et le fichier est refusé",
        "un fichier de plus de 32 Mo n'est pas lu",
        "Le pas est de 0,6 case, et la durée de 150 pas (choix)",
        "Statut **mesuré**",
        "Un fichier mal fermé est deviné",
        "Le banc ne prédit pas la résistance d'un vrai matériau.",
        "`cargo run --example preuve_par_lots`",
    ] {
        assert!(section.contains(phrase), "la section de l'étape 37 ne dit pas « {phrase} »");
    }
}
