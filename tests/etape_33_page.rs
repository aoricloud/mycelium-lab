//! Tests d'acceptation de l'étape 33 (la page de la pièce choisie et l'ordinaire) : `docs/colonie.html`,
//! `docs/colonie.js` et la page jouée sans navigateur par `tests/etape_33/page-wasm.mjs`.
//!
//! Ils font pour la pièce choisie ce que `etape_31_page.rs` fait pour la pièce écrasée :
//!
//! 1. le `<select id="scene">` de `colonie.html` a onze `<option>`, de valeurs `"0"` à `"10"`, la onzième est
//!    « La pièce choisie et l'ordinaire », et le code de `colonie.js` porte les empreintes des deux pièces et les
//!    constantes des moules et de la scène choisie ;
//! 2. `colonie.html` a les vingt-et-un éléments de la pièce choisie et du classement, et `colonie.js` les demande par
//!    `getElementById` ;
//! 3. la page dit ce que la pièce choisie est et n'est pas : les 240 tirages de la recherche, les graines neuves, le
//!    tube montré, et le banc qui ne prédit pas un vrai matériau ;
//! 4. le code lit le classement et les deux pièces dans le module, n'écrit aucune valeur du prototype en dur, et tout
//!    nom `mycelium_…` qu'il emploie est une fonction exportée par `docs/mycelium.wasm` ;
//! 5. `docs/colonie.js` est du JavaScript valide, quand Node est là : `node --check` ;
//! 6. la page jouée sans navigateur par `tests/etape_33/page-wasm.mjs` affiche exactement ce qu'attend
//!    `tests/etape_33/page-attendue.txt`, ligne à ligne puis en entier, quand Node est là.
//!
//! Ils n'utilisent aucune fonction de `f64`.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// Les onze valeurs du `<select id="scene">`, dans l'ordre de la page.
const VALEURS_DES_SCENES: [&str; 11] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];

/// Les vingt-et-un éléments que la page de la pièce choisie et de son classement demande.
const IDS_DE_LA_PIECE_CHOISIE: [&str; 21] = [
    "legende-cote",
    "bloc-choisie",
    "ecraser-deux",
    "etat-choisie",
    "nom-choisie",
    "raideur-choisie",
    "raideur-ordinaire",
    "si-choisie",
    "si-ordinaire",
    "appuis-choisie",
    "appuis-ordinaire",
    "poutres-choisie",
    "poutres-ordinaire",
    "ponts-choisie",
    "ponts-ordinaire",
    "effort-choisie",
    "effort-ordinaire",
    "verdict-ordinaire",
    "bloc-classement",
    "classement",
    "choix-classement",
];

/// Les dix phrases de `colonie.html` qui disent ce que la pièce choisie est et n'est pas.
const PHRASES_DE_LA_PAGE: [&str; 10] = [
    "Ces pièces sont les meilleures de 240 tirages du simulateur, pas d'un vrai matériau : ces raideurs sont celles du réseau simulé",
    "le banc ne prédit pas la résistance d'un vrai matériau.",
    "Ici, « tenir » veut dire relier ses deux plaques, avec chacune des graines neuves de la recherche : une colonie qui ne les relie pas a une raideur nulle, et compte zéro. Ce n'est pas une promesse pour toute graine : avec la graine 150, que la recherche n'a pas essayée, la pièce montrée ne les relie pas.",
    "Les cinq premières sont de la même famille : des tubes, avec plus de nourriture que la pièce ordinaire et deux gouttes. Sur les graines neuves, la première du classement ne l'emporte sur aucune des quatre autres plus de 3 fois sur 4 : la recherche trouve une famille, pas une gagnante nette.",
    "combien de fois sur 10 elle est plus raide que la pièce ordinaire (deux raideurs nulles comptent pour une demi-fois).",
    "Enfin, à côté d'elle, une pièce choisie dans une recherche pour sa raideur.",
    "La recherche de l'étape 32 a tiré au hasard 240 variantes de la pièce : le moule, la place de la spore, la nourriture ; le champignon reste celui de la pièce.",
    "Elle les a fait pousser chacune avec les graines 1 à 6 et les a rangées par la médiane de leur raideur. Les cinq premières et la pièce ordinaire ont été rejouées avec 40 graines neuves (101 à 140), qu'elles n'avaient jamais vues.",
    "Les nombres du tableau sont calculés ici, par le moteur, à partir de leurs mesures",
    "et le moteur calcule leurs deux raideurs, l'une après l'autre, dans un fil à part.",
];

/// Seize textes que le code de `colonie.js`, sans blancs, doit porter : la lecture du classement et des deux pièces
/// dans le module, et les phrases qui les affichent.
const LECTURES_DANS_LE_MODULE: [&str; 16] = [
    r#"ordinaire.m = (await WebAssembly.instantiate(module, {})).exports;"#,
    r#"m.mycelium_recherche_ligne_de_la_scene(SCENE_CHOISIE) >>> 0"#,
    r#"m.mycelium_recherche_ligne_de_la_scene(SCENE_PIECE) >>> 0"#,
    r#"ligne.batOrdinaire = m.mycelium_recherche_superiorite(i, ligneOrdinaire);"#,
    r#"${surDix(ligne.batOrdinaire)} fois sur 10"#,
    r#"return (Math.round(100 * part) / 10).toLocaleString("fr-FR");"#,
    r#"l'emporte ${surDix(premiereBatChoisie)} ` + "fois sur 10.""#,
    r#"premiereBatChoisie: m.mycelium_recherche_superiorite(0, ligneChoisie),"#,
    r#"ordinaire.scene = SCENE_PIECE;"#,
    r#"m.mycelium_colonie_temps() >= m.mycelium_colonie_duree() ? `Avec la graine ${vue.graine}, la pièce choisie ne touche pas ses deux plaques à la fin de la scène : ` + "elle ne tient pas, sa raideur est nulle.""#,
    r#"${entier(ligne.neuves.relient)} fois sur ${entier(ligne.neuves.graines)}"#,
    r#"tiennent.length === 1 && tiennent[0] === c"#,
    r#"fil.postMessage({ module: vue.compile, scene: e.scene, graine: vue.graine, pas: temps, empreinte: empreinte(e.m) });"#,
    r#"eo === REFERENCES[SCENE_PIECE]"#,
    r#"if (rang === 0) suivant(1);"#,
    r#"vue.numero === SCENE_CHOISIE) oublierPiece();"#,
];

/// Les valeurs du prototype que la page ne doit plus écrire en dur : elles viennent du module.
const VALEURS_INTERDITES: [&str; 13] = [
    "47,2",
    "41,7",
    "27,7",
    "8,16",
    "5,8",
    "35,6",
    "5,09",
    "40 sur 40",
    "32 sur 40",
    "la 101",
    "la 77",
    "(77)",
    "variante 77",
];

/// Les fonctions du module que la page emploie pour lire le classement et les deux pièces.
const FONCTIONS_DE_LA_RECHERCHE: [&str; 6] = [
    "mycelium_recherche_lignes",
    "mycelium_recherche_variante",
    "mycelium_recherche_piece",
    "mycelium_recherche_bilan",
    "mycelium_recherche_superiorite",
    "mycelium_recherche_ligne_de_la_scene",
];

/// Quatorze lignes entières que `page-attendue.txt` porte avant que Node ne joue la page.
const LIGNES_ATTENDUES_AVANT_NODE: [&str; 14] = [
    "classement_1=1 | 101 | un tube de 11 × 13 cases, paroi de 5 ; nourriture × 1,89 ; 2 gouttes | 49,6 µN par case | 32 fois sur 40 | 47,2 µN par case | 8,2 fois sur 10",
    "classement_5=5 | 77 (montrée) | un tube de 5 × 9 cases, paroi de 2 ; nourriture × 1,74 ; 2 gouttes | 41,6 µN par case | 40 fois sur 40 | 41,7 µN par case | 10 fois sur 10 [montree]",
    "classement_6=— | 0 (l'ordinaire) | tout le cube ; nourriture × 1 ; sans goutte | 10,6 µN par case | 32 fois sur 40 | 10,5 µN par case | —",
    "choix=La pièce montrée est la 77, 5ᵉ du classement, pas la première. C'est la seule des 5 qui relie ses deux plaques avec chacune des 40 graines neuves, et sa raideur y vaut au moins 27,7 µN par case. La 101, la première, est plus raide en médiane sur ces graines (47,2 contre 41,7 µN par case), mais ne relie ses plaques qu'avec 32 graines sur 40 : avec les autres, sa raideur est nulle. Si l'on tire une colonie de chacune, la 101 l'emporte 5,8 fois sur 10.",
    "ecrase_fils=1",
    "ecrase_fin_etat=Écrasées au pas 100, avec la graine 1 : la pièce choisie est la plus raide. Calculs faits l'un après l'autre, chacun dans un fil à part : la pièce choisie en … s, avec … Mo de mémoire ; la pièce ordinaire en … s, avec … Mo de mémoire (mesurés par la page). [etat] bouton allumé",
    "ecrase_fin_choisie=35,6 µN par case | 5,09 N/m | 819 / 868 | 13 174 (11 338 nœuds) | 1 822 | 5,08 µN",
    "ecrase_fin_ordinaire=8,29 µN par case | 1,18 N/m | 1 424 / 1 925 | 22 806 (20 805 nœuds) | 1 997 | 0,911 µN",
    "ecrase_scenes_des_fils=10,9",
    "pas_36_etat=La pièce choisie ne touche pas encore ses deux plaques : le bouton s'allume quand elle y arrive. [etat] bouton éteint",
    "pas_37_etat=Au pas 37, la pièce choisie touche ses deux plaques : vous pouvez écraser les deux. L'ordinaire ne les touche pas à ce pas : sa raideur sera nulle. [etat] bouton allumé",
    "pas_37_fin_ordinaire=0 : elle ne relie pas ses deux plaques | 0 | 28 / 0 | 27 (28 nœuds) | 0 | —",
    "graine_150_fin_etat=Avec la graine 150, la pièce choisie ne touche pas ses deux plaques à la fin de la scène : elle ne tient pas, sa raideur est nulle. [etat] bouton éteint",
    "graine_1_verdict_ordinaire=La pièce ordinaire est la colonie de la scène 9 avec la même graine : c'est son empreinte de référence, au bit près.",
];

/// Les quatre lignes entières qui comptent les fils et les demandes.
const LIGNES_DE_COMPTE: [&str; 4] = ["pas_36_fils=2", "graine_150_fils_arretes=1", "fils=6", "demandes=1"];

/// Les clés et les côtés dont la comparaison est vide en ces lignes.
const CLES_VIDES: [&str; 3] = ["lecture", "graine_150_depart", "graine_150_plus_tard"];
const COTES_VIDES: [&str; 2] = ["choisie", "ordinaire"];

fn racine() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn chemin_module() -> std::path::PathBuf {
    racine().join("docs").join("mycelium.wasm")
}

fn lire_module() -> Vec<u8> {
    let chemin = chemin_module();
    std::fs::read(&chemin).unwrap_or_else(|erreur| panic!("{} : {erreur}", chemin.display()))
}

/// Lit un fichier du dépôt sur le disque et panique avec son chemin s'il manque ou ne se lit pas.
fn lire_fichier(chemin: &str) -> String {
    let complet = racine().join(chemin);
    let texte = std::fs::read_to_string(&complet).unwrap_or_else(|erreur| panic!("{} : {erreur}", complet.display()));
    assert!(texte.lines().next().is_some(), "{} est lu, donc il a des lignes", complet.display());
    texte
}

// ---------------------------------------------------------------------------------------------------------------
// Un petit lecteur du format binaire WebAssembly : juste ce qu'il faut pour la section des exportations, comme dans
// `etape_31_page.rs`.
// ---------------------------------------------------------------------------------------------------------------

/// Un lecteur d'octets avec une position.
struct Lecteur<'a> {
    octets: &'a [u8],
    position: usize,
}

impl<'a> Lecteur<'a> {
    fn new(octets: &'a [u8]) -> Lecteur<'a> {
        Lecteur { octets, position: 0 }
    }

    fn fini(&self) -> bool {
        self.position >= self.octets.len()
    }

    fn octet(&mut self) -> u8 {
        let octet = *self.octets.get(self.position).expect("fin inattendue du module");
        self.position += 1;
        octet
    }

    /// Un entier non signé de 32 bits en LEB128 : 7 bits par octet, le bit de poids fort dit qu'il y en a un autre.
    fn entier(&mut self) -> u32 {
        let mut valeur: u64 = 0;
        for rang in 0..5 {
            let octet = self.octet();
            valeur |= u64::from(octet & 0x7F) << (7 * rang);
            if octet & 0x80 == 0 {
                return u32::try_from(valeur).expect("entier LEB128 trop grand pour 32 bits");
            }
        }
        panic!("entier LEB128 de plus de 5 octets");
    }

    fn tranche(&mut self, longueur: usize) -> &'a [u8] {
        let fin = self.position.checked_add(longueur).filter(|fin| *fin <= self.octets.len());
        let fin = fin.expect("section plus longue que le module");
        let tranche = &self.octets[self.position..fin];
        self.position = fin;
        tranche
    }

    fn nom(&mut self) -> String {
        let longueur = self.entier() as usize;
        String::from_utf8(self.tranche(longueur).to_vec()).expect("nom en UTF-8")
    }
}

/// Une exportation : son nom et son genre (0 fonction, 1 table, 2 mémoire, 3 globale).
struct Exportation {
    nom: String,
    genre: u8,
}

/// Ce que le test lit d'un module : ses exportations, et elles seules.
struct Module {
    exportations: Vec<Exportation>,
}

/// Analyse un module : l'en-tête (`\0asm` puis la version 1), puis les sections repérées par leur numéro. Les
/// sections qui ne servent pas ici sont sautées sans être lues.
fn analyser(octets: &[u8]) -> Module {
    assert!(octets.len() >= 8, "module trop court : {} octets", octets.len());
    assert_eq!(&octets[0..4], b"\0asm", "le module ne commence pas par \\0asm");
    assert_eq!(octets[4..8], [1, 0, 0, 0], "le module n'est pas en version 1");

    let mut module = Module { exportations: Vec::new() };
    let mut lecteur = Lecteur::new(&octets[8..]);
    while !lecteur.fini() {
        let numero = lecteur.octet();
        let taille = lecteur.entier() as usize;
        let mut section = Lecteur::new(lecteur.tranche(taille));
        if numero == 7 {
            for _ in 0..section.entier() {
                let nom = section.nom();
                let genre = section.octet();
                // L'indice de l'exportation ne sert pas ici ; il faut seulement avancer le lecteur.
                section.entier();
                module.exportations.push(Exportation { nom, genre });
            }
        }
    }
    module
}

// ---------------------------------------------------------------------------------------------------------------
// Le texte des pages et de leurs scripts.
// ---------------------------------------------------------------------------------------------------------------

/// Le code d'un script sans ses commentaires : sans les blocs `/* … */` et sans les lignes qui ne sont qu'un
/// commentaire `//`. Un nom qui n'apparaît que dans un commentaire n'est pas employé.
fn sans_commentaires(script: &str) -> String {
    let mut sans_blocs = String::new();
    let mut reste = script;
    while let Some(debut) = reste.find("/*") {
        sans_blocs.push_str(&reste[..debut]);
        reste = reste[debut..].find("*/").map_or("", |fin| &reste[debut + fin + 2..]);
    }
    sans_blocs.push_str(reste);
    let lignes: Vec<&str> = sans_blocs.lines().filter(|ligne| !ligne.trim_start().starts_with("//")).collect();
    lignes.join("\n")
}

/// Le code de `docs/colonie.js`, sans ses commentaires.
fn lire_le_code_de_colonie_js() -> String {
    sans_commentaires(&lire_fichier("docs/colonie.js"))
}

/// Le texte sans blancs : chaque suite de blancs ramenée à une espace.
fn sans_blancs(texte: &str) -> String {
    let mut sortie = String::new();
    let mut dans_blancs = false;
    for caractere in texte.chars() {
        if caractere.is_whitespace() {
            if !dans_blancs {
                sortie.push(' ');
                dans_blancs = true;
            }
        } else {
            sortie.push(caractere);
            dans_blancs = false;
        }
    }
    sortie
}

/// Les noms `mycelium_…` que le texte emploie : chaque suite de lettres, de chiffres et de `_` qui commence par
/// `mycelium_`.
fn noms_employes(texte: &str) -> BTreeSet<String> {
    let mut noms = BTreeSet::new();
    let mut reste = texte;
    while let Some(debut) = reste.find("mycelium_") {
        let a_partir_du_nom = &reste[debut..];
        let fin =
            a_partir_du_nom.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(a_partir_du_nom.len());
        noms.insert(a_partir_du_nom[..fin].to_string());
        reste = &a_partir_du_nom[fin..];
    }
    noms
}

/// Les identifiants que le script demande par `getElementById("…")` (ou avec des apostrophes), dans l'ordre.
fn identifiants_demandes(script: &str) -> Vec<String> {
    let mut identifiants = Vec::new();
    let mut reste = script;
    while let Some(debut) = reste.find("getElementById(") {
        let apres = reste[debut + "getElementById(".len()..].trim_start();
        let Some(guillemet) = apres.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            panic!("getElementById doit recevoir un texte littéral : {}", &apres[..apres.len().min(30)]);
        };
        let nom = &apres[1..];
        let fin = nom.find(guillemet).expect("guillemet fermant de getElementById");
        identifiants.push(nom[..fin].to_string());
        reste = &nom[fin..];
    }
    identifiants
}

/// Les balises du HTML, chacune réduite à son contenu entre `<` et `>` (le nom, puis les attributs).
fn balises(html: &str) -> Vec<&str> {
    html.split('<').skip(1).filter_map(|morceau| morceau.split('>').next()).collect()
}

/// La valeur de l'attribut `nom` d'une balise, s'il y en a un (écrit entre guillemets ou entre apostrophes).
fn valeur_attribut(balise: &str, nom: &str) -> Option<String> {
    let motif = format!("{nom}=");
    for (position, _) in balise.match_indices(&motif) {
        if !balise[..position].ends_with(char::is_whitespace) {
            continue;
        }
        let apres = &balise[position + motif.len()..];
        let guillemet = apres.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let valeur = &apres[1..];
        return Some(valeur[..valeur.find(guillemet)?].to_string());
    }
    None
}

/// La valeur de l'attribut `id` d'une balise, s'il y en a un (écrit entre guillemets ou entre apostrophes).
fn attribut_id(balise: &str) -> Option<String> {
    valeur_attribut(balise, "id")
}

/// Les balises `<option>` du `<select>` d'id `id`, dans l'ordre de la page, chacune avec le texte qu'elle affiche :
/// la balise réduite à son contenu entre `<` et `>` (le nom, puis les attributs), puis ce texte, en minuscules.
/// Panique si l'élément n'existe pas ou n'est pas fermé.
fn options_et_leurs_textes(html: &str, id: &str) -> Vec<(String, String)> {
    let minuscules = html.to_lowercase();
    let mut depart = 0;
    while let Some(position) = minuscules[depart..].find("<select") {
        let debut = depart + position;
        let fin_balise = debut + minuscules[debut..].find('>').expect("balise <select> non fermée");
        if attribut_id(&minuscules[debut + 1..fin_balise]).as_deref() == Some(id) {
            let interieur = &minuscules[fin_balise + 1..];
            let fin = fin_balise + 1 + interieur.find("</select>").expect("balise </select> absente");
            let mut options = Vec::new();
            let mut reste = &minuscules[fin_balise + 1..fin];
            while let Some(position) = reste.find("<option") {
                let apres = &reste[position + 1..];
                let fin_balise = apres.find('>').expect("balise <option> non fermée");
                let balise = apres[..fin_balise].to_string();
                let texte = &apres[fin_balise + 1..];
                let fin_texte = texte.find("</option>").expect("balise </option> absente");
                options.push((balise, texte[..fin_texte].trim().to_string()));
                reste = &texte[fin_texte + "</option>".len()..];
            }
            return options;
        }
        depart = fin_balise + 1;
    }
    panic!("colonie.html n'a pas de <select id=\"{id}\">");
}

/// L'empreinte de référence d'un fichier de `references/` : 64 chiffres hexadécimaux, en minuscules.
fn lire_empreinte_de_reference(nom: &str) -> String {
    let texte = lire_fichier(&format!("references/{nom}"));
    let empreinte = texte.trim().to_lowercase();
    assert_eq!(empreinte.len(), 64, "references/{nom} ne porte pas une empreinte SHA-256 : « {empreinte} »");
    assert!(empreinte.chars().all(|c| c.is_ascii_hexdigit()), "references/{nom} n'est pas en hexadécimal");
    empreinte
}

// ---------------------------------------------------------------------------------------------------------------
// Node.
// ---------------------------------------------------------------------------------------------------------------

/// Vrai si Node est là. Sinon : le test échoue si la variable d'environnement `CI` est définie (les machines de la
/// CI ont Node, et un test qui ne vérifie rien n'y est pas acceptable) ; autrement une note sur la sortie d'erreur
/// et le test passe (un poste sans Node ne bloque pas le développement).
fn node_est_la() -> bool {
    let present = Command::new("node").arg("--version").output().map(|sortie| sortie.status.success()).unwrap_or(false);
    if !present {
        assert!(std::env::var_os("CI").is_none(), "Node est introuvable alors que la variable CI est définie");
        eprintln!("note : Node est absent, ce test ne vérifie rien sur ce poste");
    }
    present
}

// ---------------------------------------------------------------------------------------------------------------
// Les tests.
// ---------------------------------------------------------------------------------------------------------------

/// 1. Le `<select id="scene">` a onze `<option>`, de valeurs `"0"` à `"10"` ; la onzième est « La pièce choisie et
///    l'ordinaire » ; le code porte, entre guillemets, l'empreinte de `references/colonie-piece-77.empreinte` après
///    celle de `references/colonie-piece.empreinte` ; il porte `MOULES` et `SCENE_CHOISIE`.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_onzieme_scene_est_la_piece_choisie() {
    let html = lire_fichier("docs/colonie.html");
    let options = options_et_leurs_textes(&html, "scene");
    assert_eq!(options.len(), VALEURS_DES_SCENES.len(), "le <select id=\"scene\"> n'a pas onze <option> : {options:?}");

    for (position, valeur) in VALEURS_DES_SCENES.iter().enumerate() {
        let (balise, _) = &options[position];
        assert_eq!(
            valeur_attribut(balise, "value").as_deref(),
            Some(*valeur),
            "la valeur de l'<option> de rang {} du <select id=\"scene\">, dans l'ordre",
            position + 1
        );
    }

    let (_, texte) = options.get(10).expect("une onzième <option> lue");
    assert_eq!(
        texte, "la pièce choisie et l'ordinaire",
        "le texte de la onzième <option> n'est pas « La pièce choisie et l'ordinaire »"
    );
    assert!(
        html.contains(">La pièce choisie et l'ordinaire</option>"),
        "la onzième <option> ne contient pas « >La pièce choisie et l'ordinaire</option> »"
    );

    let code = lire_le_code_de_colonie_js();
    let empreinte_piece = lire_empreinte_de_reference("colonie-piece.empreinte");
    let empreinte_77 = lire_empreinte_de_reference("colonie-piece-77.empreinte");
    let position_piece = code.find(&format!("\"{empreinte_piece}\"")).unwrap_or_else(|| {
        panic!("le code de colonie.js ne porte pas l'empreinte de references/colonie-piece.empreinte entre guillemets")
    });
    let position_77 = code.find(&format!("\"{empreinte_77}\"")).unwrap_or_else(|| {
        panic!(
            "le code de colonie.js ne porte pas l'empreinte de references/colonie-piece-77.empreinte entre guillemets"
        )
    });
    assert!(
        position_piece < position_77,
        "l'empreinte de references/colonie-piece-77.empreinte ne vient pas après celle de references/colonie-piece.empreinte"
    );

    let sans_blancs_du_code = sans_blancs(&code);
    assert!(
        sans_blancs_du_code
            .contains("const MOULES = [false, false, false, false, false, true, true, true, true, false, true];"),
        "colonie.js ne porte pas « const MOULES = [false, false, false, false, false, true, true, true, true, false, true]; »"
    );
    assert!(
        sans_blancs_du_code.contains("const SCENE_CHOISIE = 10;"),
        "colonie.js ne porte pas « const SCENE_CHOISIE = 10; »"
    );
    assert!(code.contains("const SCENE_CHOISIE = 10;"), "colonie.js ne porte pas « const SCENE_CHOISIE = 10; »");
}

/// 2. `colonie.html` a un élément pour chacun des vingt-et-un `id`, et le code de `colonie.js` le demande par
///    `getElementById("…")` : du bloc de la pièce choisie au tableau du classement.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_page_a_le_bloc_de_la_piece_choisie_et_le_classement() {
    let html = lire_fichier("docs/colonie.html");
    let existants: BTreeSet<String> = balises(&html).iter().filter_map(|balise| attribut_id(balise)).collect();
    let demandes = identifiants_demandes(&lire_le_code_de_colonie_js());
    assert!(!demandes.is_empty(), "colonie.js ne demande aucun élément par getElementById");

    for identifiant in IDS_DE_LA_PIECE_CHOISIE {
        assert!(existants.contains(identifiant), "colonie.html n'a pas d'élément d'id « {identifiant} »");
        assert!(
            demandes.iter().any(|demande| demande == identifiant),
            "colonie.js ne demande pas l'élément d'id « {identifiant} » par getElementById"
        );
    }

    for attendu in [
        "<button class=\"principal\" id=\"ecraser-deux\" type=\"button\" disabled>Écraser les deux</button>",
        "<section class=\"bloc\" id=\"bloc-choisie\" hidden>",
        "<section class=\"bloc classement\" id=\"bloc-classement\" hidden>",
        "<table class=\"tableau\" id=\"classement\"",
        "<span id=\"legende-cote\" hidden>",
    ] {
        assert!(html.contains(attendu), "colonie.html ne contient pas « {attendu} »");
    }
}

/// 3. `colonie.html`, sans blancs, dit ce que la pièce choisie est et n'est pas ; le code de `colonie.js`, sans
///    blancs, décrit le tube montré et le pas 37.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_page_dit_ce_que_la_piece_choisie_est_et_n_est_pas() {
    let html = sans_blancs(&lire_fichier("docs/colonie.html"));
    for phrase in PHRASES_DE_LA_PAGE {
        assert!(html.contains(phrase), "colonie.html ne dit pas « {phrase} »");
    }

    let code = sans_blancs(&lire_le_code_de_colonie_js());
    assert!(
        code.contains(r#"un petit tube de 5 × 9 cases, ouvert sur les deux plaques, avec 1,74 fois la nourriture de " + "la pièce ordinaire et deux gouttes ; avec la graine 1, elle touche ses deux plaques au pas 37."#),
        "colonie.js ne dit pas ce que la pièce choisie est et quand elle touche ses deux plaques"
    );
}

/// 4. Le code de `colonie.js`, sans blancs, lit le classement et les deux pièces dans le module ; ni lui ni
///    `colonie.html` n'écrit les valeurs du prototype en dur ; tout nom `mycelium_…` qu'il emploie est une fonction
///    exportée par `docs/mycelium.wasm`.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_page_lit_le_classement_et_les_deux_pieces_dans_le_module() {
    let code_sans_commentaires = lire_le_code_de_colonie_js();
    let code = sans_blancs(&code_sans_commentaires);
    let html = lire_fichier("docs/colonie.html").to_lowercase();

    for lecture in LECTURES_DANS_LE_MODULE {
        assert!(code.contains(lecture), "colonie.js ne lit pas « {lecture} » dans le module");
    }

    for interdit in VALEURS_INTERDITES {
        assert!(!code.contains(interdit), "colonie.js écrit en dur « {interdit} », une valeur du prototype");
        assert!(!html.contains(interdit), "colonie.html écrit en dur « {interdit} », une valeur du prototype");
    }

    let module = analyser(&lire_module());
    let exportees: BTreeSet<String> =
        module.exportations.iter().filter(|exportation| exportation.genre == 0).map(|e| e.nom.clone()).collect();
    assert!(!exportees.is_empty(), "docs/mycelium.wasm n'exporte aucune fonction");

    let employes = noms_employes(&code_sans_commentaires);
    assert!(!employes.is_empty(), "le code de colonie.js n'emploie aucun nom mycelium_…");
    let inconnus: Vec<&String> = employes.difference(&exportees).collect();
    assert!(inconnus.is_empty(), "des noms mycelium_… employés ne sont pas exportés par le module : {inconnus:?}");

    for nom in FONCTIONS_DE_LA_RECHERCHE {
        assert!(employes.contains(nom), "colonie.js n'emploie pas {nom}");
    }
}

/// 5. `docs/colonie.js` est du JavaScript valide : `node --check docs/colonie.js` réussit. Le contrôle est sauté,
///    avec une note, quand Node est absent.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn colonie_js_est_du_javascript_valide() {
    if !node_est_la() {
        return;
    }
    let script = racine().join("docs").join("colonie.js");
    let sortie = Command::new("node")
        .arg("--check")
        .arg(&script)
        .output()
        .unwrap_or_else(|erreur| panic!("le lancement de Node échoue : {erreur}"));
    assert!(sortie.status.success(), "colonie.js n'est pas valide : {}", String::from_utf8_lossy(&sortie.stderr));
}

/// 6. `tests/etape_33/page-attendue.txt` n'a pas de `\r`, a 56 lignes et porte les lignes attendues ; avec Node,
///    `node tests/etape_33/page-wasm.mjs docs` réussit et sa sortie égale `page-attendue.txt`, ligne à ligne puis
///    en entier.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_page_jouee_sans_navigateur_affiche_ce_que_le_module_calcule() {
    let attendu = lire_fichier("tests/etape_33/page-attendue.txt");
    assert!(!attendu.contains('\r'), "tests/etape_33/page-attendue.txt contient un \\r");
    let lignes_attendues: Vec<&str> = attendu.lines().collect();
    assert_eq!(lignes_attendues.len(), 56, "tests/etape_33/page-attendue.txt n'a pas 56 lignes");

    for ligne in LIGNES_ATTENDUES_AVANT_NODE {
        assert!(
            lignes_attendues.contains(&ligne),
            "tests/etape_33/page-attendue.txt n'a pas la ligne entière « {ligne} »"
        );
    }
    for cle in CLES_VIDES {
        for cote in COTES_VIDES {
            let ligne = format!("{cle}_{cote}=— | — | — | — | — | —");
            assert!(
                lignes_attendues.contains(&ligne.as_str()),
                "tests/etape_33/page-attendue.txt n'a pas la ligne entière « {ligne} »"
            );
        }
    }
    for ligne in LIGNES_DE_COMPTE {
        assert!(
            lignes_attendues.contains(&ligne),
            "tests/etape_33/page-attendue.txt n'a pas la ligne entière « {ligne} »"
        );
    }

    if !node_est_la() {
        return;
    }
    let sortie = Command::new("node")
        .arg(racine().join("tests").join("etape_33").join("page-wasm.mjs"))
        .arg(racine().join("docs"))
        .current_dir(racine())
        .output()
        .unwrap_or_else(|erreur| panic!("le lancement de Node échoue : {erreur}"));
    assert!(
        sortie.status.success(),
        "node tests/etape_33/page-wasm.mjs docs échoue : {}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    let obtenu = String::from_utf8(sortie.stdout).expect("la sortie de page-wasm.mjs est de l'UTF-8");
    let lignes_obtenues: Vec<&str> = obtenu.lines().collect();
    assert_eq!(
        lignes_obtenues.len(),
        lignes_attendues.len(),
        "la page jouée n'a pas écrit le même nombre de lignes que page-attendue.txt"
    );
    for (rang, (obtenue, attendue)) in lignes_obtenues.iter().zip(lignes_attendues.iter()).enumerate() {
        assert_eq!(obtenue, attendue, "la ligne {} écrite par la page jouée diffère de page-attendue.txt", rang + 1);
    }
    assert_eq!(obtenu, attendu, "la sortie de la page jouée diffère de page-attendue.txt en entier");
}
