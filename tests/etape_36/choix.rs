//! `references/choix-piece.txt` relu sur le disque, pour les tests de l'étape 36 : un lecteur et des calculs écrits ici,
//! sans le code de `recherche`.
//!
//! Les fonctions de `f64` employées : `+ - * /`, `floor`, `round`, `total_cmp`.

#![allow(dead_code)]

use std::path::Path;

/// Les trois pièces du fichier, dans son ordre : la montrée, celle d'avant et l'ordinaire.
pub const PIECES: [usize; 3] = [9850, 77, 0];
/// Les deux plages de graines où les échecs sont comptés.
pub const PLAGES: [(u64, u64); 2] = [(0, 9_999), (5_000_001, 5_300_000)];
/// Les graines où la raideur est mesurée, les premières de la seconde plage.
pub const GRAINES_DE_LA_RAIDEUR: (u64, u64) = (5_000_001, 5_001_000);

/// Une ligne `tenue` : une pièce, une plage de graines, et celles avec lesquelles la pièce échoue.
pub struct Tenue {
    pub variante: usize,
    pub premiere: u64,
    pub derniere: u64,
    pub colonies: u64,
    pub echecs: Vec<u64>,
}

/// Une ligne `raideur` : une pièce écrasée avec une graine.
pub struct Raideur {
    pub variante: usize,
    pub graine: u64,
    pub raideur: f64,
    pub longueur: f64,
    pub noeuds: usize,
}

/// Le fichier entier, ses lignes de données relues dans leur ordre.
pub struct Choix {
    pub texte: String,
    pub tri: Vec<u64>,
    pub finalistes: Vec<usize>,
    pub variantes: Vec<(usize, String)>,
    pub tenues: Vec<Tenue>,
    pub raideurs: Vec<Raideur>,
}

/// Le texte d'un fichier du dépôt, lu sur le disque.
pub fn lire_fichier(chemin: &str) -> String {
    let complet = Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin);
    let texte = std::fs::read_to_string(&complet).unwrap_or_else(|e| panic!("{} : {e}", complet.display()));
    assert!(texte.lines().next().is_some(), "{} est lu, donc il a des lignes", complet.display());
    texte
}

fn nombre<T: std::str::FromStr>(mot: &str, ligne: &str) -> T {
    mot.parse().unwrap_or_else(|_| panic!("« {mot} » n'est pas un nombre, dans « {ligne} »"))
}

/// Relit le fichier ; panique sur une ligne qu'il ne connaît pas.
pub fn lire_le_choix() -> Choix {
    let texte = lire_fichier("references/choix-piece.txt");
    let (mut tri, mut finalistes) = (Vec::new(), Vec::new());
    let (mut variantes, mut tenues, mut raideurs) = (Vec::new(), Vec::new(), Vec::new());
    for ligne in texte.lines().filter(|ligne| !ligne.starts_with('#')) {
        let mots: Vec<&str> = ligne.split(' ').collect();
        match mots.as_slice() {
            ["tri", nombres @ ..] if tri.is_empty() => tri = nombres.iter().map(|m| nombre(m, ligne)).collect(),
            ["finalistes", numeros @ ..] if finalistes.is_empty() => {
                finalistes = numeros.iter().map(|m| nombre(m, ligne)).collect();
            }
            ["variante", numero, ..] => {
                let suite = &ligne["variante ".len() + numero.len() + 1..];
                variantes.push((nombre(numero, ligne), suite.to_string()));
            }
            ["tenue", variante, premiere, derniere, colonies, echecs, graines @ ..] => {
                let graines: Vec<u64> = graines.iter().map(|m| nombre(m, ligne)).collect();
                assert_eq!(nombre::<usize>(echecs, ligne), graines.len(), "le compte des échecs de « {ligne} »");
                tenues.push(Tenue {
                    variante: nombre(variante, ligne),
                    premiere: nombre(premiere, ligne),
                    derniere: nombre(derniere, ligne),
                    colonies: nombre(colonies, ligne),
                    echecs: graines,
                });
            }
            ["raideur", variante, graine, raideur, longueur, noeuds] => raideurs.push(Raideur {
                variante: nombre(variante, ligne),
                graine: nombre(graine, ligne),
                raideur: nombre(raideur, ligne),
                longueur: nombre(longueur, ligne),
                noeuds: nombre(noeuds, ligne),
            }),
            _ => panic!("references/choix-piece.txt : ligne inconnue « {ligne} »"),
        }
    }
    Choix { texte, tri, finalistes, variantes, tenues, raideurs }
}

impl Choix {
    /// La ligne `tenue` de cette pièce sur la plage `rang` de [`PLAGES`].
    pub fn tenue(&self, variante: usize, rang: usize) -> &Tenue {
        let (premiere, derniere) = PLAGES[rang];
        self.tenues
            .iter()
            .find(|t| (t.variante, t.premiere, t.derniere) == (variante, premiere, derniere))
            .unwrap_or_else(|| panic!("aucune ligne « tenue {variante} {premiere} {derniere} »"))
    }

    /// Les lignes `raideur` de cette pièce, dans l'ordre du fichier.
    pub fn raideurs_de(&self, variante: usize) -> Vec<&Raideur> {
        let lignes: Vec<&Raideur> = self.raideurs.iter().filter(|r| r.variante == variante).collect();
        assert_eq!(lignes.len(), 1000, "variante {variante} : les graines de la raideur");
        lignes
    }

    /// La médiane d'un nombre des lignes `raideur` de cette pièce.
    pub fn mediane(&self, variante: usize, valeur: fn(&Raideur) -> f64) -> f64 {
        mediane(&self.raideurs_de(variante).into_iter().map(valeur).collect::<Vec<f64>>())
    }

    /// Les raideurs de cette pièce, de la plus petite à la plus grande.
    pub fn raideurs_rangees(&self, variante: usize) -> Vec<f64> {
        rangees(&self.raideurs_de(variante).into_iter().map(|r| r.raideur).collect::<Vec<f64>>())
    }
}

/// Les valeurs, de la plus petite à la plus grande.
pub fn rangees(valeurs: &[f64]) -> Vec<f64> {
    let mut v = valeurs.to_vec();
    v.sort_by(f64::total_cmp);
    v
}

/// La valeur du milieu ; entre les deux du milieu si leur nombre est pair.
pub fn mediane(valeurs: &[f64]) -> f64 {
    assert!(!valeurs.is_empty(), "la médiane d'une liste vide");
    let v = rangees(valeurs);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// La chance d'avoir `k` fois pile au plus en `n` lancers d'une pièce juste (`n` ≤ 1 000 : 1/2ⁿ reste un nombre).
pub fn au_plus(k: u32, n: u32) -> f64 {
    assert!(k <= n && n <= 1000, "{k} parmi {n}");
    let mut terme = 1.0;
    for _ in 0..n {
        terme /= 2.0;
    }
    let mut somme = terme;
    for i in 0..k {
        terme = terme * f64::from(n - i) / f64::from(i + 1);
        somme += terme;
    }
    somme
}

/// Un nombre écrit comme la page l'écrit : `decimales` chiffres après la virgule.
pub fn a_la_francaise(valeur: f64, decimales: usize) -> String {
    format!("{valeur:.decimales$}").replace('.', ",")
}

/// Le texte où chaque suite de blancs devient une espace.
pub fn sans_blancs(texte: &str) -> String {
    texte.split_whitespace().collect::<Vec<&str>>().join(" ")
}
