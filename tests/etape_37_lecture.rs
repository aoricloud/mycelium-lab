//! Étape 37 : la lecture d'un fichier STL (`objet3d::lire_stl`).
//!
//! 1. `les_deux_ecritures_donnent_les_memes_triangles` : le même objet, en binaire et en texte, au bit près ; un binaire dont
//!    l'en-tête commence par `solid` reste un binaire ;
//! 2. `un_texte_se_lit_dans_ses_variantes` : majuscules, fins de ligne `\r\n`, tabulations, lignes vides, plusieurs solides,
//!    un nom qui contient des mots-clés ou des octets hors d'ASCII, la marque de l'UTF-8 ;
//! 3. `chaque_refus_a_son_erreur` : chaque faute, et le numéro qu'elle porte ;
//! 4. `un_fichier_coupe_n_importe_ou_est_refuse` : les deux écritures, coupées à chaque octet ;
//! 5. `des_octets_au_hasard_ne_font_jamais_paniquer` : du bruit, et des fichiers bons dont des octets changent, lus puis
//!    découpés.

#[path = "etape_13/outils.rs"]
mod outils;
#[path = "etape_37/solides.rs"]
mod solides;

use mycelium_lab::objet3d::{COTE, ErreurObjet, OCTETS_MAX, Triangle, decouper, lire_stl};
use outils::Hasard;
use solides::{binaire, en_f32, pave, texte};

/// Un petit objet dont les coordonnées ne tombent pas juste en décimal.
fn objet() -> Vec<Triangle> {
    en_f32(&pave([0, -7, 3], [10, 5, 21])).into_iter().map(|t| t.map(|p| p.map(|v| v / 3.0))).collect()
}

/// Les bits de chaque coordonnée.
fn bits(triangles: &[Triangle]) -> Vec<u32> {
    triangles.iter().flatten().flatten().map(|v| v.to_bits()).collect()
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn les_deux_ecritures_donnent_les_memes_triangles() {
    let objet = objet();
    for entete in [&b"un objet"[..], b"solid un binaire qui trompe son monde"] {
        let lus = lire_stl(&binaire(entete, &objet)).expect("le binaire se lit");
        assert_eq!(bits(&lus), bits(&objet), "le binaire");
    }
    let lus = lire_stl(texte("objet", &objet).as_bytes()).expect("le texte se lit");
    assert_eq!(bits(&lus), bits(&objet), "le texte");
    let (a, b) = (decouper(&objet, COTE), decouper(&lus, COTE));
    assert_eq!(a, b, "les mêmes cases");
    assert!(a.is_ok(), "l'objet se découpe");
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_texte_se_lit_dans_ses_variantes() {
    let objet = objet();
    let simple = texte("facet vertex endsolid", &objet);
    let deux = simple.clone() + "\n\n" + &simple;
    let tabule = simple.replace("  ", "\t").replace('\n', "\r\n\r\n");
    let mut hors_ascii = b"solid pi\xe8ce\n".to_vec();
    hors_ascii.extend(simple.split_once('\n').expect("une ligne").1.as_bytes());
    let marque = [b"\xEF\xBB\xBF".as_slice(), simple.as_bytes()].concat();
    let cas: [(&str, Vec<u8>, usize); 6] = [
        ("la marque d'un texte en UTF-8", marque, 1),
        ("un nom fait de mots-clés", simple.clone().into_bytes(), 1),
        ("deux solides", deux.into_bytes(), 2),
        ("en majuscules", simple.to_uppercase().into_bytes(), 1),
        ("tabulations, fins de ligne de Windows, lignes vides", tabule.into_bytes(), 1),
        ("un nom hors d'ASCII", hors_ascii, 1),
    ];
    for (nom, octets, fois) in cas {
        let lus = lire_stl(&octets).unwrap_or_else(|e| panic!("{nom} : {e:?}"));
        assert_eq!(bits(&lus), bits(&objet).repeat(fois), "{nom}");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn chaque_refus_a_son_erreur() {
    let objet = objet();
    let bon = texte("o", &objet);
    let lignes: Vec<&str> = bon.lines().collect();
    let sans = |rang: usize| {
        let gardees: Vec<&str> = lignes.iter().enumerate().filter(|(i, _)| *i != rang).map(|(_, l)| *l).collect();
        gardees.join("\n").into_bytes()
    };
    let mut infini = objet.clone();
    infini[4][2][1] = f32::INFINITY;
    let mut pas_un_nombre = objet.clone();
    pas_un_nombre[0][0][0] = f32::NAN;
    let mut trop_long = binaire(b"o", &objet);
    trop_long.push(0);
    let mut annonce_trop = binaire(b"o", &objet);
    annonce_trop[80] += 1;
    let cas: [(&str, Vec<u8>, ErreurObjet); 16] = [
        ("vide", vec![], ErreurObjet::PasUnStl),
        ("des lignes vides", b"\n\n  \n".to_vec(), ErreurObjet::PasUnStl),
        ("un autre format", b"o objet\nv 0 0 0\n".to_vec(), ErreurObjet::PasUnStl),
        ("un octet de trop", trop_long, ErreurObjet::PasUnStl),
        ("un triangle annoncé de trop", annonce_trop, ErreurObjet::PasUnStl),
        ("trop gros", vec![0; OCTETS_MAX + 1], ErreurObjet::TropGros),
        ("binaire sans triangle", binaire(b"o", &[]), ErreurObjet::SansTriangle),
        ("texte sans triangle", b"solid o\nendsolid o\n".to_vec(), ErreurObjet::SansTriangle),
        ("un infini", binaire(b"o", &infini), ErreurObjet::NombreInvalide(5)),
        ("un NaN en texte", texte("o", &pas_un_nombre).into_bytes(), ErreurObjet::NombreInvalide(1)),
        ("un sommet manque", sans(5), ErreurObjet::TexteInvalide(6)),
        ("la fin d'une facette manque", sans(7), ErreurObjet::TexteInvalide(8)),
        ("le début d'une boucle manque", sans(2), ErreurObjet::TexteInvalide(3)),
        ("la fin du solide manque", sans(lignes.len() - 1), ErreurObjet::TexteInvalide(lignes.len() - 1)),
        ("un nombre illisible", bon.replacen("vertex ", "vertex x", 1).into_bytes(), ErreurObjet::TexteInvalide(4)),
        ("deux nombres", b"solid\nfacet\nouter\nvertex 1 2\n".to_vec(), ErreurObjet::TexteInvalide(4)),
    ];
    for (nom, octets, erreur) in cas {
        assert_eq!(lire_stl(&octets), Err(erreur), "{nom}");
    }
    // Après un premier solide, une ligne inconnue est une faute du texte, pas un autre format.
    let suite = bon.clone() + "et la suite\n";
    assert_eq!(lire_stl(suite.as_bytes()), Err(ErreurObjet::TexteInvalide(lignes.len() + 1)));
    // Un quatrième sommet dans une boucle.
    let quatre = bon.replacen("    endloop", "      vertex 0 0 0\n    endloop", 1);
    assert_eq!(lire_stl(quatre.as_bytes()), Err(ErreurObjet::TexteInvalide(7)));
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn un_fichier_coupe_n_importe_ou_est_refuse() {
    let objet = objet();
    let (binaire, texte) = (binaire(b"o", &objet), texte("o", &objet));
    for n in 0..binaire.len() {
        assert_eq!(lire_stl(&binaire[..n]), Err(ErreurObjet::PasUnStl), "le binaire coupé à {n} octets");
    }
    // Le dernier mot, `endsolid o`, peut perdre son nom sans rien changer.
    let fin = texte.rfind("endsolid").expect("la fin") + "endsolid".len();
    for n in 0..fin {
        let coupe = lire_stl(&texte.as_bytes()[..n]);
        assert!(
            matches!(coupe, Err(ErreurObjet::PasUnStl | ErreurObjet::TexteInvalide(_))),
            "le texte coupé à {n} octets : {coupe:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn des_octets_au_hasard_ne_font_jamais_paniquer() {
    let mut h = Hasard(3701);
    let objet = objet();
    let (bon_binaire, bon_texte) = (binaire(b"o", &objet), texte("o", &objet).into_bytes());
    let (mut lus, mut refuses) = (0, 0);
    for essai in 0..3000 {
        let mut octets = match essai % 3 {
            0 => (0..h.jusqu_a(400)).map(|_| h.suivant() as u8).collect(),
            1 => bon_binaire.clone(),
            _ => bon_texte.clone(),
        };
        for _ in 0..1 + h.jusqu_a(6) {
            if !octets.is_empty() {
                let place = h.jusqu_a(octets.len());
                octets[place] = h.suivant() as u8;
            }
        }
        // Une boîte de 4 cases suffit : c'est la panique qu'on cherche.
        match lire_stl(&octets).and_then(|triangles| decouper(&triangles, 4)) {
            Ok(objet) => {
                assert!(objet.cases.nombre() > 0, "un objet découpé a une case");
                lus += 1;
            }
            Err(_) => refuses += 1,
        }
    }
    assert!(lus > 300 && refuses > 1500, "les deux arrivent : {lus} lus, {refuses} refusés");
}
