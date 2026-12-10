//! La vue de l'étape 30, écrite dans `apercus/etape-30-piece-cote.png` : la pièce de `scenarios/colonie-piece.txt`
//! (graine 1), jouée jusqu'à sa durée puis écrasée entre ses deux plaques, vue de côté (`x` en largeur, `z` en hauteur,
//! `z = 0` en bas : le plancher en bas, le plafond en haut).
//!
//! `cargo run --release --example apercus_etape_30` lit le scénario, avance la [`Colonie3d`] jusqu'à sa durée, l'écrase
//! par [`ecrasement::ecraser`] (les raideurs de [`ecrasement::HYPHE`], des plaques d'une couche, un déplacement de 1) et
//! écrit une image de 256 × 256 pixels, à 16 pixels par case, sur fond blanc. On y dessine d'abord les deux plaques, la
//! couche du plancher (`0 ≤ z < 1`) et celle du plafond (`15 ≤ z < 16`), en gris clair sur toute la largeur ; puis
//! chaque poutre du réseau élagué, d'un nœud à l'autre, en trait d'un pixel tracé par pas d'un quart de pixel au plus.
//!
//! La couleur d'une poutre dit son effort normal `N`, rapporté au plus grand `|N|` de la pièce, `r = |N| / max` : une
//! poutre comprimée (`N < 0`) va du gris au bleu, une poutre tirée (`N > 0`) du gris au rouge, par une interpolation
//! linéaire en `r` arrondie à l'entier. Les poutres les plus chargées se dessinent en dernier (par `r` croissant, à
//! égalité par leur rang). L'exemple écrit sur la sortie la raideur en µN par case et en N/m, le nombre de poutres
//! dessinées et le plus grand `|N|`. Le rendu n'emploie que `+`, `-`, `*`, `/`, `sqrt`, `abs`, `floor`, `round`, `min`,
//! `max`, `clamp` et des conversions `as` : ni fil, ni horloge, ni argument.

use std::cmp::Ordering;
use std::path::Path;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement;
use mycelium_lab::image::ecrire_png;

/// La graine de la colonie.
const GRAINE: u64 = 1;
/// Le déplacement de la plaque du haut, en cases.
const DELTA: f64 = 1.0;
/// Le nombre de couches de cases de chaque plaque.
const EPAISSEUR: u32 = 1;

/// Le fond de l'image.
const FOND: [u8; 3] = [255, 255, 255];
/// Les deux plaques.
const PLAQUE: [u8; 3] = [220, 220, 220];
/// Le gris d'une poutre sans effort.
const GRIS: [u8; 3] = [180, 180, 180];
/// Le bleu d'une poutre comprimée au plus fort.
const BLEU: [u8; 3] = [0, 60, 255];
/// Le rouge d'une poutre tirée au plus fort.
const ROUGE: [u8; 3] = [255, 40, 0];
/// Côté d'une case, en pixels.
const PIXELS: usize = 16;
/// Côté de l'image, en pixels.
const COTE: usize = 256;
/// Longueur d'un pas de tracé, en pixels.
const PAS_PIXEL: f64 = 0.25;

/// Une image RGB, ligne par ligne, prête pour [`ecrire_png`].
struct Toile {
    largeur: usize,
    hauteur: usize,
    pixels: Vec<u8>,
}

impl Toile {
    /// Une toile remplie d'une couleur uniforme.
    fn nouvelle(largeur: usize, hauteur: usize, fond: [u8; 3]) -> Toile {
        let mut pixels = Vec::with_capacity(largeur * hauteur * 3);
        for _ in 0..largeur * hauteur {
            pixels.extend_from_slice(&fond);
        }
        Toile { largeur, hauteur, pixels }
    }

    /// Peint le pixel `(colonne, ligne)` en `couleur`, s'il est dans la toile.
    fn poser(&mut self, colonne: usize, ligne: usize, couleur: [u8; 3]) {
        if colonne >= self.largeur || ligne >= self.hauteur {
            return;
        }
        let i = (ligne * self.largeur + colonne) * 3;
        self.pixels[i..i + 3].copy_from_slice(&couleur);
    }

    /// Écrit la toile en PNG à `chemin`.
    fn ecrire(&self, chemin: &Path) -> Result<(), String> {
        let png = ecrire_png(self.largeur as u32, self.hauteur as u32, &self.pixels);
        std::fs::write(chemin, png).map_err(|e| format!("écriture de {} : {e}", chemin.display()))
    }
}

/// La colonne d'une abscisse en cases : `floor(16 * x)`, bornée à `0..=255`.
fn colonne(x: f64) -> usize {
    (x * PIXELS as f64).floor().clamp(0.0, (COTE - 1) as f64) as usize
}

/// La ligne d'une hauteur `z` en cases, `z = 0` en bas : `255 - floor(16 * z)`, la hauteur bornée à `0..=255`.
fn ligne(z: f64) -> usize {
    let haut = (z * PIXELS as f64).floor().clamp(0.0, (COTE - 1) as f64) as usize;
    COTE - 1 - haut
}

/// La couleur d'une poutre d'effort normal `normal`, `maximum` étant le plus grand `|N|` : du gris au bleu si `N < 0`,
/// du gris au rouge si `N > 0`, linéairement en `r = |N| / maximum`, chaque composante arrondie à l'entier.
fn couleur(normal: f64, maximum: f64) -> [u8; 3] {
    let r = rapport(normal, maximum);
    let but = if normal < 0.0 { BLEU } else { ROUGE };
    let mut sortie = [0u8; 3];
    for i in 0..3 {
        let gris = GRIS[i] as f64;
        sortie[i] = (gris + (but[i] as f64 - gris) * r).round() as u8;
    }
    sortie
}

/// `r = |N| / maximum`, nul si `maximum` l'est.
fn rapport(normal: f64, maximum: f64) -> f64 {
    if maximum > 0.0 { (normal.abs() / maximum).clamp(0.0, 1.0) } else { 0.0 }
}

/// Trace un segment de `(x0, z0)` à `(x1, z1)` (en cases), par pas d'un quart de pixel au plus.
fn tracer(toile: &mut Toile, (x0, z0): (f64, f64), (x1, z1): (f64, f64), teinte: [u8; 3]) {
    let dx = (x1 - x0) * PIXELS as f64;
    let dz = (z1 - z0) * PIXELS as f64;
    let longueur = (dx * dx + dz * dz).sqrt();
    let pas = (longueur / PAS_PIXEL) as u64 + 1;
    for i in 0..=pas {
        let part = i as f64 / pas as f64;
        toile.poser(colonne(x0 + (x1 - x0) * part), ligne(z0 + (z1 - z0) * part), teinte);
    }
}

fn main() -> Result<(), String> {
    let chemin = Path::new("scenarios/colonie-piece.txt");
    let texte = std::fs::read_to_string(chemin).map_err(|e| format!("lecture de {} : {e}", chemin.display()))?;
    let scenario = lire_scenario_colonie3d(&texte).map_err(|e| format!("{} : {e:?}", chemin.display()))?;
    let mut colonie = Colonie3d::nouvelle(&scenario, GRAINE).map_err(|e| format!("construction : {e:?}"))?;
    colonie.avancer_n(colonie.duree());
    let essai = ecrasement::ecraser(&colonie, ecrasement::HYPHE, EPAISSEUR, DELTA)
        .map_err(|e| format!("écrasement : {e:?}"))?;
    let solution = essai.poussee.solution.as_ref().ok_or("la colonie ne relie pas les deux plaques")?;
    let graphe = &essai.graphe;

    let mut maximum = 0.0f64;
    for efforts in &solution.efforts {
        maximum = maximum.max(efforts.normal.abs());
    }

    // Les poutres, par `r` croissant, à égalité par leur rang.
    let mut ordre: Vec<(f64, usize)> =
        solution.efforts.iter().enumerate().map(|(rang, e)| (rapport(e.normal, maximum), rang)).collect();
    ordre.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal).then(a.1.cmp(&b.1)));

    let mut toile = Toile::nouvelle(COTE, COTE, FOND);
    // Les deux plaques : la couche du plancher en bas, celle du plafond en haut, sur toute la largeur.
    for colonne in 0..COTE {
        for rang in 0..PIXELS {
            toile.poser(colonne, COTE - 1 - rang, PLAQUE);
            toile.poser(colonne, rang, PLAQUE);
        }
    }
    for &(_, rang) in &ordre {
        let poutre = &graphe.poutres[rang];
        let (a, b) = (&graphe.noeuds[poutre.a], &graphe.noeuds[poutre.b]);
        let teinte = couleur(solution.efforts[rang].normal, maximum);
        tracer(&mut toile, (a.x, a.z), (b.x, b.z), teinte);
    }

    let dossier = Path::new("apercus");
    std::fs::create_dir_all(dossier).map_err(|e| format!("création de {} : {e}", dossier.display()))?;
    toile.ecrire(&dossier.join("etape-30-piece-cote.png"))?;

    let k = essai.poussee.raideur;
    println!("raideur : {k} µN par case, {} N/m", ecrasement::en_newtons_par_metre(k));
    println!("poutres dessinées : {}", ordre.len());
    println!("plus grand |N| : {maximum}");
    Ok(())
}
