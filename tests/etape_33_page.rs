//! Tests d'acceptation de l'étape 33 (la page de la pièce choisie et l'ordinaire) : `docs/colonie.html`,
//! `docs/colonie.js` et la page jouée sans navigateur par `tests/etape_33/page-wasm.mjs`.
//!
//! Ils font pour la pièce choisie ce que `etape_31_page.rs` fait pour la pièce écrasée :
//!
//! 1. le `<select id="scene">` de `colonie.html` a douze `<option>`, de valeurs `"0"` à `"11"`, la onzième est
//!    « La pièce choisie et l'ordinaire », et le code de `colonie.js` porte les empreintes des deux pièces et les
//!    constantes des moules et de la scène choisie ;
//! 2. `colonie.html` a les dix-huit éléments de la pièce choisie, et `colonie.js` les demande par `getElementById` ;
//! 3. la page dit ce que la pièce choisie est et n'est pas : les 24 000 tirages de la recherche, les graines jamais vues,
//!    ce qu'échouer veut dire, la boîte montrée, et le banc qui ne prédit pas un vrai matériau ;
//! 4. le code lit les deux pièces dans le module, n'écrit en dur aucun résultat de leurs essais, n'emploie plus le
//!    classement de la recherche (il a quitté la page à l'étape 36), et tout nom `mycelium_…` qu'il emploie est une
//!    fonction exportée par `docs/mycelium.wasm` ;
//! 5. `docs/colonie.js` est du JavaScript valide, quand Node est là : `node --check` ;
//! 6. la page jouée sans navigateur par `tests/etape_33/page-wasm.mjs` affiche exactement ce qu'attend
//!    `tests/etape_33/page-attendue.txt`, ligne à ligne puis en entier, quand Node est là.
//!
//! Ils n'utilisent aucune fonction de `f64`.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// Les douze valeurs du `<select id="scene">`, dans l'ordre de la page.
const VALEURS_DES_SCENES: [&str; 12] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"];

/// Les dix-huit éléments que la page de la pièce choisie demande.
const IDS_DE_LA_PIECE_CHOISIE: [&str; 18] = [
    "legende-cote",
    "bloc-choisie",
    "ecraser-deux",
    "etat-choisie",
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
    "bloc-choix",
];

/// Les dix phrases de `colonie.html` qui disent ce que la pièce choisie est et n'est pas.
const PHRASES_DE_LA_PAGE: [&str; 10] = [
    "Et ces raideurs sont celles du réseau simulé, avec les choix du banc",
    "le banc ne prédit pas la résistance d'un vrai matériau.",
    "Échouer, c'est ne pas toucher ses deux plaques au bout des 100 pas : la raideur est alors nulle.",
    "La 9850 ne tient pas avec toute graine.",
    "Une autre des 24 000 est peut-être plus raide : le tri a pu la manquer, et il a écarté exprès les pièces trop grosses pour la page et celles qui échouaient, même une seule fois, de 0 à 9 999.",
    "Enfin, à côté d'elle, une pièce choisie dans une recherche pour sa raideur.",
    "24 000 pièces ont été tirées au hasard (le moule, la spore et la nourriture changent, pas le champignon)",
    "Les quatre dernières en lice devaient passer, sur des graines jamais vues, des conditions écrites avant de mesurer. La 9850, première du classement, a été jugée d'abord, et les a toutes passées ; les trois autres n'ont donc pas été jugées.",
    "C'est aussi une plus grosse pièce : son filament fait environ 2,3 fois la longueur de celui de la 77.",
    "et le moteur calcule leurs deux raideurs, l'une après l'autre, dans un fil à part.",
];

/// Sept textes que le code de `colonie.js`, sans blancs, doit porter : la lecture des deux pièces dans le module, et les
/// phrases qui les affichent.
const LECTURES_DANS_LE_MODULE: [&str; 7] = [
    r#"ordinaire.m = (await WebAssembly.instantiate(module, {})).exports;"#,
    r#"ordinaire.scene = SCENE_PIECE;"#,
    r#"m.mycelium_colonie_temps() >= m.mycelium_colonie_duree() ? `Avec la graine ${vue.graine}, la pièce choisie ne touche pas ses deux plaques à la fin de la scène : ` + "elle ne tient pas, sa raideur est nulle.""#,
    r#"fil.postMessage({ module: vue.compile, scene: e.scene, graine: vue.graine, pas: temps, empreinte: empreinte(e.m) });"#,
    r#"eo === REFERENCES[SCENE_PIECE]"#,
    r#"if (rang === 0) suivant(1);"#,
    r#"vue.numero === SCENE_CHOISIE) oublierPiece();"#,
];

/// Des résultats que la page ne doit pas écrire en dur : elle les lit dans le module quand on écrase les pièces. Ceux de la
/// graine 1 aux pas 100 et 59 (`page-attendue.txt`), et ceux d'avant l'étape 36. En minuscules.
const VALEURS_INTERDITES: [&str; 13] =
    ["88,7", "12,7", "28,3", "4,04", "3,63", "2,62", "1,16", "0,166", "38 902", "37 799", "35,6", "5,09", "8,29"];

/// Le début du nom des fonctions du classement, que ni la page ni le module n'ont plus.
const FONCTIONS_DU_CLASSEMENT: &str = "mycelium_recherche";

/// Dix lignes entières que `page-attendue.txt` porte avant que Node ne joue la page.
const LIGNES_ATTENDUES_AVANT_NODE: [&str; 10] = [
    "ecrase_fils=1",
    "ecrase_fin_etat=Écrasées au pas 100, avec la graine 1 : la pièce choisie est la plus raide. Calculs faits l'un après l'autre, chacun dans un fil à part : la pièce choisie en … s, avec … Mo de mémoire ; la pièce ordinaire en … s, avec … Mo de mémoire (mesurés par la page). [etat] bouton allumé",
    "ecrase_fin_choisie=88,7 µN par case | 12,7 N/m | 4 509 / 4 662 | 44 235 (38 902 nœuds) | 5 243 | 3,63 µN",
    "ecrase_fin_ordinaire=28,3 µN par case | 4,04 N/m | 3 861 / 2 995 | 42 629 (37 799 nœuds) | 4 759 | 2,62 µN",
    "ecrase_scenes_des_fils=10,9",
    "pas_58_etat=La pièce choisie ne touche pas encore ses deux plaques : le bouton s'allume quand elle y arrive. [etat] bouton éteint",
    "pas_59_etat=Au pas 59, la pièce choisie touche ses deux plaques : vous pouvez écraser les deux. L'ordinaire ne les touche pas à ce pas : sa raideur sera nulle. [etat] bouton allumé",
    "pas_59_fin_ordinaire=0 : elle ne relie pas ses deux plaques | 0 | 1 651 / 0 | 4 305 (3 887 nœuds) | 414 | —",
    "graine_5032440_fin_etat=Avec la graine 5032440, la pièce choisie ne touche pas ses deux plaques à la fin de la scène : elle ne tient pas, sa raideur est nulle. [etat] bouton éteint",
    "graine_1_verdict_ordinaire=La pièce ordinaire est la colonie de la scène 9 avec la même graine : c'est son empreinte de référence, au bit près.",
];

/// Les quatre lignes entières qui comptent les fils et les demandes.
const LIGNES_DE_COMPTE: [&str; 4] = ["pas_58_fils=2", "graine_5032440_fils_arretes=1", "fils=6", "demandes=1"];

/// Les clés et les côtés dont la comparaison est vide en ces lignes.
const CLES_VIDES: [&str; 3] = ["lecture", "graine_5032440_depart", "graine_5032440_plus_tard"];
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

/// 1. Le `<select id="scene">` a douze `<option>`, de valeurs `"0"` à `"11"` ; la onzième est « La pièce choisie et
///    l'ordinaire » ; le code porte, entre guillemets, l'empreinte de `references/colonie-piece-9850.empreinte` après
///    celle de `references/colonie-piece.empreinte` ; il porte `MOULES` et `SCENE_CHOISIE`.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_onzieme_scene_est_la_piece_choisie() {
    let html = lire_fichier("docs/colonie.html");
    let options = options_et_leurs_textes(&html, "scene");
    assert_eq!(
        options.len(),
        VALEURS_DES_SCENES.len(),
        "le <select id=\"scene\"> n'a pas douze <option> : {options:?}"
    );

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
    let empreinte_choisie = lire_empreinte_de_reference("colonie-piece-9850.empreinte");
    let position_piece = code.find(&format!("\"{empreinte_piece}\"")).unwrap_or_else(|| {
        panic!("le code de colonie.js ne porte pas l'empreinte de references/colonie-piece.empreinte entre guillemets")
    });
    let position_choisie = code.find(&format!("\"{empreinte_choisie}\"")).unwrap_or_else(|| {
        panic!(
            "le code de colonie.js ne porte pas l'empreinte de references/colonie-piece-9850.empreinte entre guillemets"
        )
    });
    assert!(
        position_piece < position_choisie,
        "l'empreinte de references/colonie-piece-9850.empreinte ne vient pas après celle de references/colonie-piece.empreinte"
    );

    let sans_blancs_du_code = sans_blancs(&code);
    assert!(
        sans_blancs_du_code
            .contains("const MOULES = [false, false, false, false, false, true, true, true, true, false, true, true];"),
        "colonie.js ne porte pas « const MOULES = [false, false, false, false, false, true, true, true, true, false, true, true]; »"
    );
    assert!(
        sans_blancs_du_code.contains("const SCENE_CHOISIE = 10;"),
        "colonie.js ne porte pas « const SCENE_CHOISIE = 10; »"
    );
    assert!(code.contains("const SCENE_CHOISIE = 10;"), "colonie.js ne porte pas « const SCENE_CHOISIE = 10; »");
}

/// 2. `colonie.html` a un élément pour chacun des dix-huit `id`, et le code de `colonie.js` le demande par
///    `getElementById("…")` : du bloc de la pièce choisie à celui qui dit pourquoi elle ; ce dernier porte son tableau.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_page_a_le_bloc_de_la_piece_choisie_et_le_choix() {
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
        "<section class=\"bloc choix\" id=\"bloc-choix\" hidden>",
        "<table class=\"tableau\" id=\"choix\"",
        "<span id=\"legende-cote\" hidden>",
    ] {
        assert!(html.contains(attendu), "colonie.html ne contient pas « {attendu} »");
    }
}

/// 3. `colonie.html`, sans blancs, dit ce que la pièce choisie est et n'est pas ; le code de `colonie.js`, sans
///    blancs, décrit la boîte montrée et le pas 59.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_page_dit_ce_que_la_piece_choisie_est_et_n_est_pas() {
    let html = sans_blancs(&lire_fichier("docs/colonie.html"));
    for phrase in PHRASES_DE_LA_PAGE {
        assert!(html.contains(phrase), "colonie.html ne dit pas « {phrase} »");
    }

    let code = sans_blancs(&lire_le_code_de_colonie_js());
    for morceau in [
        r#"une boîte fermée et creuse de 14 × 16 cases, haute de 16, aux parois de 2 cases. Le champignon pousse " + "dans l'épaisseur des parois, pas dans le creux."#,
        r#"Chaque case y a 1,94 fois la nourriture de l'ordinaire, et deux " + "gouttes s'y ajoutent ; avec la graine 1, elle touche ses deux plaques au pas 59."#,
    ] {
        assert!(
            code.contains(morceau),
            "colonie.js ne dit pas ce que la pièce choisie est et quand elle touche ses deux plaques : « {morceau} »"
        );
    }
}

/// 4. Le code de `colonie.js`, sans blancs, lit les deux pièces dans le module ; ni lui ni `colonie.html` n'écrit en dur
///    les résultats de leurs essais ; tout nom `mycelium_…` qu'il emploie est une fonction exportée par
///    `docs/mycelium.wasm`, et ni lui ni le module n'ont plus les fonctions du classement.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_page_lit_les_deux_pieces_dans_le_module() {
    let code_sans_commentaires = lire_le_code_de_colonie_js();
    let code = sans_blancs(&code_sans_commentaires);
    let code_minuscule = code.to_lowercase();
    let html = lire_fichier("docs/colonie.html").to_lowercase();

    for lecture in LECTURES_DANS_LE_MODULE {
        assert!(code.contains(lecture), "colonie.js ne lit pas « {lecture} » dans le module");
    }

    for interdit in VALEURS_INTERDITES {
        assert!(!code_minuscule.contains(interdit), "colonie.js écrit en dur « {interdit} », une valeur du module");
        assert!(!html.contains(interdit), "colonie.html écrit en dur « {interdit} », une valeur du module");
    }

    let module = analyser(&lire_module());
    let exportees: BTreeSet<String> =
        module.exportations.iter().filter(|exportation| exportation.genre == 0).map(|e| e.nom.clone()).collect();
    assert!(!exportees.is_empty(), "docs/mycelium.wasm n'exporte aucune fonction");

    let employes = noms_employes(&code_sans_commentaires);
    assert!(!employes.is_empty(), "le code de colonie.js n'emploie aucun nom mycelium_…");
    let inconnus: Vec<&String> = employes.difference(&exportees).collect();
    assert!(inconnus.is_empty(), "des noms mycelium_… employés ne sont pas exportés par le module : {inconnus:?}");

    for noms in [&employes, &exportees] {
        let du_classement: Vec<&String> = noms.iter().filter(|nom| nom.starts_with(FONCTIONS_DU_CLASSEMENT)).collect();
        assert!(du_classement.is_empty(), "le classement a quitté la page et le module : {du_classement:?}");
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

/// 6. `tests/etape_33/page-attendue.txt` n'a pas de `\r`, a 46 lignes et porte les lignes attendues ; avec Node,
///    `node tests/etape_33/page-wasm.mjs docs` réussit et sa sortie égale `page-attendue.txt`, ligne à ligne puis
///    en entier.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn la_page_jouee_sans_navigateur_affiche_ce_que_le_module_calcule() {
    let attendu = lire_fichier("tests/etape_33/page-attendue.txt");
    assert!(!attendu.contains('\r'), "tests/etape_33/page-attendue.txt contient un \\r");
    let lignes_attendues: Vec<&str> = attendu.lines().collect();
    assert_eq!(lignes_attendues.len(), 46, "tests/etape_33/page-attendue.txt n'a pas 46 lignes");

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
