//! Un fichier STL découpé en cases, comme la page le fait (étape 37), et la colonie qui y pousse, dessinée de côté.
//!
//! `cargo run --release --example decouper_objet -- <fichier.stl> [<graine> <image.png>]`, ou
//! `cargo run --release --example decouper_objet -- <fichier.stl> cases <sortie.txt>`
//!
//! Il écrit une ligne `nom valeur` par chose vue : la boîte, les cases, les triangles, le côté d'une case (dans l'unité du
//! fichier), les arêtes ouvertes, les points douteux, les morceaux et la case de la spore. Avec une graine
//! et une image, il fait pousser la colonie de la page ([`REGLAGES`]) jusqu'à la fin, écrit ses filaments, la part des cases
//! atteinte et son empreinte, et la dessine. Avec le mot `cases`, il écrit l'objet découpé, une rangée
//! par ligne : c'est ainsi que l'exemple de la page est embarqué (`references/objet-champignon.txt`). Un fichier refusé donne
//! le code de sortie 2 et sa raison.
//!
//! L'image : `x` en largeur, `z` en hauteur (`z = 0` en bas), 8 pixels par case. Une colonne de cases qui touche l'objet est
//! grise, le fond est sombre ; chaque filament est un trait, du bleu (`y = 0`) au jaune (le plus grand `y`), les derniers
//! laissés par-dessus. Le rendu n'emploie que `+`, `-`, `*`, `/`, `abs`, `max`, `min`, `floor` et des conversions `as`.

use std::process::ExitCode;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::image::ecrire_png;
use mycelium_lab::moule3d::part_remplie;
use mycelium_lab::objet3d::{COTE, Cases, Objet, REGLAGES, decouper, lire_stl, trop_long};

/// Le côté d'une case, en pixels.
const CASE: usize = 8;
const FOND: [u8; 3] = [8, 9, 12];
const OBJET: [u8; 3] = [44, 52, 58];
const BLEU: [f64; 3] = [40.0, 110.0, 220.0];
const JAUNE: [f64; 3] = [250.0, 236.0, 72.0];

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let resultat = match arguments.as_slice() {
        [fichier] => decrire(fichier).map(|_| ()),
        [fichier, mot, sortie] if mot == "cases" => decrire(fichier).and_then(|objet| ecrire_les_cases(&objet, sortie)),
        [fichier, graine, image] => decrire(fichier).and_then(|objet| pousser(&objet.cases, graine, image)),
        _ => Err("usage : decouper_objet <fichier.stl> [<graine> <image.png> | cases <sortie.txt>]".to_string()),
    };
    match resultat {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

/// Lit et découpe le fichier, écrit ce que la découpe a vu, et rend l'objet.
fn decrire(fichier: &str) -> Result<Objet, String> {
    let octets = std::fs::read(fichier).map_err(|e| format!("{fichier} : {e}"))?;
    let refus = |e| format!("{fichier} est refusé : {e:?}");
    let triangles = lire_stl(&octets).map_err(refus)?;
    if trop_long(&triangles, COTE) {
        return Err(format!("{fichier} est refusé : trop long à découper"));
    }
    let objet = decouper(&triangles, COTE).map_err(refus)?;
    let cases = &objet.cases;
    let (x, y, z) = cases.spore().ok_or("un objet découpé a une case")?;
    println!("boite {} {} {}", cases.largeur, cases.hauteur, cases.profondeur);
    println!("cases {}", cases.nombre());
    println!("triangles {}", objet.triangles);
    println!("cote_de_case {}", objet.cote_de_case);
    println!("aretes_ouvertes {}", objet.aretes_ouvertes);
    println!("points_douteux {}", objet.points_douteux);
    println!("morceaux {}", objet.morceaux);
    println!("spore {x} {y} {z}");
    Ok(objet)
}

/// Écrit l'objet découpé : une ligne `objet` avec sa boîte et ce que la découpe a vu, puis une rangée de cases par ligne, en
/// hexadécimal, le bit `x` pour la case `x`.
fn ecrire_les_cases(objet: &Objet, sortie: &str) -> Result<(), String> {
    let c = &objet.cases;
    let mut texte = format!(
        "# Un objet découpé par examples/decouper_objet.rs ; le format est dans src/vitrine_objet3d.rs.\n\
         objet {} {} {} {} {} {} {}\n",
        c.largeur, c.hauteur, c.profondeur, objet.triangles, objet.cote_de_case, objet.aretes_ouvertes, objet.morceaux
    );
    for rangee in c.libres.chunks(c.largeur) {
        let mot = rangee.iter().enumerate().fold(0u32, |mot, (x, &libre)| mot | u32::from(libre) << x);
        texte.push_str(&format!("{mot:x}\n"));
    }
    std::fs::write(sortie, texte).map_err(|e| format!("{sortie} : {e}"))
}

/// Fait pousser la colonie de la page dans l'objet, écrit ses nombres et la dessine.
fn pousser(cases: &Cases, graine: &str, image: &str) -> Result<(), String> {
    let graine: u64 = graine.parse().map_err(|_| format!("graine illisible : {graine}"))?;
    let texte = cases.scenario(REGLAGES).ok_or("un objet découpé a une case")?;
    let scenario = lire_scenario_colonie3d(&texte).map_err(|e| format!("le scénario : {e:?}"))?;
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).map_err(|e| format!("la colonie : {e:?}"))?;
    colonie.avancer_n(scenario.duree);
    println!("filaments {}", colonie.segments().len());
    println!("part {}", part_remplie(&colonie));
    println!("empreinte {}", colonie.empreinte());
    let png = ecrire_png((cases.largeur * CASE) as u32, (cases.profondeur * CASE) as u32, &dessiner(cases, &colonie));
    std::fs::write(image, png).map_err(|e| format!("{image} : {e}"))
}

/// Les pixels de la vue de côté, ligne par ligne, du haut vers le bas.
fn dessiner(cases: &Cases, colonie: &Colonie3d) -> Vec<u8> {
    let (largeur, hauteur) = (cases.largeur * CASE, cases.profondeur * CASE);
    let mut pixels = FOND.repeat(largeur * hauteur);
    let mut poser = |x: usize, z: usize, couleur: [u8; 3]| {
        let i = 3 * ((hauteur - 1 - z.min(hauteur - 1)) * largeur + x.min(largeur - 1));
        pixels[i..i + 3].copy_from_slice(&couleur);
    };
    for z in 0..hauteur {
        for x in 0..largeur {
            let case = |y: usize| (z / CASE * cases.hauteur + y) * cases.largeur + x / CASE;
            if (0..cases.hauteur).any(|y| cases.libres[case(y)]) {
                poser(x, z, OBJET);
            }
        }
    }
    for s in colonie.segments() {
        let t = (s.y0 + s.y1) / (2.0 * cases.hauteur as f64);
        let couleur = std::array::from_fn(|k| (BLEU[k] + (JAUNE[k] - BLEU[k]) * t) as u8);
        let (x0, z0) = (s.x0 * CASE as f64, s.z0 * CASE as f64);
        let (dx, dz) = (s.x1 * CASE as f64 - x0, s.z1 * CASE as f64 - z0);
        // Un pas d'un demi-pixel au plus.
        let pas = (2.0 * dx.abs().max(dz.abs())).floor() as usize + 1;
        for n in 0..=pas {
            let part = n as f64 / pas as f64;
            poser((x0 + dx * part) as usize, (z0 + dz * part) as usize, couleur);
        }
    }
    pixels
}
