//! La colonie d'un objet dans un fichier STL, comme la page le télécharge (étape 40).
//!
//! `cargo run --release --example colonie_en_stl -- <objet.stl> <graine> <colonie|ecrase> <sortie.stl> [<image.png>]`
//!
//! `colonie` : la colonie qui remplit l'objet, à la fin de ses 150 pas. `ecrase` : le réseau que l'essai
//! écrase, la colonie soudée sans ses bouts qui pendent, avant ses déplacements. Le fichier est à la place de l'objet, dans le repère de son fichier. Avec une image, il
//! dessine ce fichier, vu de côté : `x` en largeur, `z` en hauteur, 16 pixels par case, chaque triangle d'autant plus clair qu'il
//! fait face ; l'objet ne sert qu'au cadrage.
//!
//! `cargo run --release --example colonie_en_stl > references/colonie-en-stl.txt`
//!
//! Sans argument, il écrit une ligne par fichier du champignon de la page, à la graine 1 : `<colonie|ecrase> <octets> <triangles>
//! <SHA-256 du fichier>`.

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, ecraser};
use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::fichier3d::{Place, RAYON, Trait3d, enchainer, entete, fiches, tubes};
use mycelium_lab::image::ecrire_png;
use mycelium_lab::objet3d::{COTE, Objet, REGLAGES, REGLAGES_A_ECRASER, Triangle, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::{DELTA, EPAISSEUR};

/// Le côté d'une case, en pixels.
const CASE: f64 = 16.0;
const FOND: [f64; 3] = [8.0, 9.0, 12.0];
const FILAMENT: [f64; 3] = [236.0, 220.0, 182.0];

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => {
            println!("# Les fichiers du champignon de la page (étape 40). Écrit par examples/colonie_en_stl.rs.");
            let objet = lire(include_bytes!("../scenarios/objets/champignon.stl"));
            for quoi in ["colonie", "ecrase"] {
                // La page pose l'exemple à l'origine : le visiteur n'a pas son fichier.
                let place = Place { cote: objet.cote_de_case, origine: [0.0; 3] };
                let triangles = fichier(&traits(&objet, 1, quoi == "ecrase"), place);
                let octets = ecrire(&triangles);
                println!("{quoi} {} {} {}", octets.len(), triangles.len(), sha256_hex(&octets));
            }
        }
        [entree, graine, quoi @ ("colonie" | "ecrase"), sortie, image @ ..] if image.len() < 2 => {
            let objet = lire(&std::fs::read(entree).expect("le fichier se lit"));
            let place = Place { cote: objet.cote_de_case, origine: objet.origine };
            let traits = traits(&objet, graine.parse().expect("une graine"), *quoi == "ecrase");
            let triangles = fichier(&traits, place);
            std::fs::write(sortie, ecrire(&triangles)).expect("le fichier s'écrit");
            println!("{} triangles", triangles.len());
            if let [image] = image {
                std::fs::write(image, dessiner(&triangles, &objet)).expect("l'image s'écrit");
            }
        }
        _ => {
            eprintln!("usage : colonie_en_stl [<objet.stl> <graine> <colonie|ecrase> <sortie.stl> [<image.png>]]");
            std::process::exit(2);
        }
    }
}

fn lire(octets: &[u8]) -> Objet {
    lire_stl(octets).and_then(|triangles| decouper(&triangles, COTE)).expect("l'objet se découpe")
}

/// Les traits que la page dessine : ceux de la colonie, ou les poutres du réseau écrasé, au repos.
fn traits(objet: &Objet, graine: u64, ecrase: bool) -> Vec<Trait3d> {
    let reglages = if ecrase { REGLAGES_A_ECRASER } else { REGLAGES };
    let scenario = lire_scenario_colonie3d(&objet.cases.scenario(reglages).expect("des cases")).expect("il se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie naît");
    colonie.avancer_n(colonie.duree());
    if !ecrase {
        return colonie.segments().iter().map(|s| [[s.x0, s.y0, s.z0], [s.x1, s.y1, s.z1]]).collect();
    }
    let reseau = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA).expect("elle s'écrase").graphe;
    let lieu = |i: usize| [reseau.noeuds[i].x, reseau.noeuds[i].y, reseau.noeuds[i].z];
    reseau.poutres.iter().map(|p| [lieu(p.a), lieu(p.b)]).collect()
}

fn fichier(traits: &[Trait3d], place: Place) -> Vec<Triangle> {
    enchainer(traits, RAYON).iter().flat_map(|chaine| tubes(chaine, RAYON, place)).collect()
}

fn ecrire(triangles: &[Triangle]) -> Vec<u8> {
    [entete(triangles.len() as u32).as_slice(), &fiches(triangles)].concat()
}

/// L'image des triangles, vus depuis les `y` négatifs : à chaque pixel, le triangle le plus proche.
fn dessiner(triangles: &[Triangle], objet: &Objet) -> Vec<u8> {
    // Une demi-case de marge : les tubes dépassent de la boîte.
    let (largeur, hauteur) = ((objet.cases.largeur + 1) as f64 * CASE, (objet.cases.profondeur + 1) as f64 * CASE);
    let (l, h) = (largeur as usize, hauteur as usize);
    let en_pixels = |v: f32, k: usize| (((f64::from(v) - objet.origine[k]) / objet.cote_de_case) + 0.5) * CASE;
    let mut pixels = vec![(f64::INFINITY, FOND); l * h];
    for t in triangles {
        let [a, b, c] = t.map(|s| [en_pixels(s[0], 0), en_pixels(s[1], 1), hauteur - en_pixels(s[2], 2)]);
        // Deux fois l'aire du triangle dans l'image ; sa part de l'aire du triangle dit s'il fait face.
        let aire = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
        let (u, v) = ((b[1] - a[1]), (c[1] - a[1]));
        let (nx, nz) = ((b[2] - a[2]) * v - u * (c[2] - a[2]), u * (c[0] - a[0]) - (b[0] - a[0]) * v);
        let norme = (aire * aire + nx * nx + nz * nz).sqrt();
        if aire == 0.0 || norme == 0.0 {
            continue;
        }
        let clarte = 0.25 + 0.75 * aire.abs() / norme;
        let borne = |k: usize, max: usize| {
            let (bas, haut) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k]));
            bas.floor().max(0.0) as usize..((haut.floor() + 1.0).max(0.0) as usize).min(max)
        };
        for z in borne(2, h) {
            for x in borne(0, l) {
                let (px, pz) = (x as f64 + 0.5, z as f64 + 0.5);
                let part =
                    |p: [f64; 3], q: [f64; 3]| ((q[0] - p[0]) * (pz - p[2]) - (q[2] - p[2]) * (px - p[0])) / aire;
                let (pc, pa, pb) = (part(a, b), part(b, c), part(c, a));
                if pa < 0.0 || pb < 0.0 || pc < 0.0 {
                    continue;
                }
                let y = pa * a[1] + pb * b[1] + pc * c[1];
                if y < pixels[z * l + x].0 {
                    // Plus loin, plus sombre : jusqu'à la moitié au fond de la boîte.
                    let fond = 1.0 - 0.5 * (y / (CASE * (objet.cases.hauteur + 1) as f64)).clamp(0.0, 1.0);
                    pixels[z * l + x] = (y, FILAMENT.map(|v| v * clarte * fond));
                }
            }
        }
    }
    let rgb: Vec<u8> = pixels.iter().flat_map(|p| p.1.map(|v| v.round() as u8)).collect();
    ecrire_png(l as u32, h as u32, &rgb)
}
