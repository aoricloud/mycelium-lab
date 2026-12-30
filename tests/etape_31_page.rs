//! Tests d'acceptation de l'étape 31 (la page de la pièce écrasée) : `docs/colonie.html`, `docs/colonie.js` et le
//! fil `docs/ecrasement.js`, qui portent la dixième scène.
//!
//! Ils font pour la pièce ce que `etape_28_page.rs` fait pour les moules :
//!
//! 1. le `<select id="scene">` de `colonie.html` a douze `<option>`, de valeurs `"0"` à `"11"`, et la dixième est
//!    « La pièce écrasée » ; le code de `colonie.js` porte l'empreinte de `references/colonie-piece.empreinte` ;
//! 2. `colonie.html` a les seize éléments de la pièce, du bouton « Écraser » à la légende des efforts, et
//!    `colonie.js` les demande par `getElementById` ;
//! 3. la page dit ce que le chiffre est et n'est pas : la raideur du réseau simulé, pas celle d'un vrai
//!    champignon, une case valant 7 µm, et les ponts d'anastomose qui la multiplient ;
//! 4. l'essai part dans un seul fil, `new Worker("ecrasement.js")` (l'autre `new Worker` de la page lit un objet déposé :
//!    `etape_38_page.rs`), qui n'emploie que le module : ni `fetch`, ni
//!    `import`, ni `.wasm` dans son code, et chaque nom `mycelium_…` qu'il emploie est une exportation du module ;
//! 5. la page lit ses nombres dans le module, et n'écrit aucune des valeurs du prototype en dur ;
//! 6. les deux scripts sont du JavaScript valide, quand Node est là : `node --check`.
//!
//! Ils n'utilisent aucune fonction de `f64`.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// Les douze valeurs du `<select id="scene">`, dans l'ordre de la page.
const VALEURS_DES_SCENES: [&str; 12] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"];

/// Les seize éléments que la page de la pièce demande : le bouton, les mesures, le nuage et ses légendes.
const IDS_DE_LA_PIECE: [&str; 16] = [
    "bloc-piece",
    "ecraser",
    "etat-piece",
    "raideur",
    "raideur-si",
    "appuis",
    "poutres",
    "ponts",
    "effort-max",
    "nuage",
    "legende-nuage",
    "verdict-nuage",
    "facteur-ponts",
    "legende-plaques",
    "legende-efforts",
    "legende-temps",
];

/// Les phrases de la page qui disent ce que le chiffre est, et ce qu'il n'est pas.
const PHRASES_DE_LA_PAGE: [&str; 5] = [
    "Ce chiffre est la raideur du réseau simulé, avec des raideurs d'hyphe choisies par le banc",
    "ce n'est pas celle d'un vrai champignon",
    "En N/m, une case vaut 7 µm, un choix aussi.",
    "la plaque du bas tient la pièce, celle du haut descend d'une case",
    "les branches qui ne relient rien sont retirées",
];

/// Les deux phrases que la retouche T2 pose sur les ponts d'anastomose : elles sont dans la page posée.
const PHRASES_T2: [&str; 2] = [
    "(une poutre à chaque soudure, sauf les plus courtes, fondues ; un choix du banc) comptent beaucoup",
    "dans les 40 colonies du nuage, ils multiplient la raideur par 4 à 47, par <output id=\"facteur-ponts\">—</output> en médiane",
];

/// Les nombres que la page lit dans le module, écrits tels quels dans le code de `colonie.js`.
const LECTURES_DANS_LE_MODULE: [&str; 9] = [
    "m.mycelium_colonie_plaques_touchees() === 3",
    "m.mycelium_colonie_plaques_touchees() !== 3) return;",
    "${points.length} relient les deux plaques ; ${nonReliees} ne les relient pas",
    "à la puissance ${enFrancais(vue.nuage.pente)} (R² = ${enFrancais(vue.nuage.r2, 2)})",
    "sortieFacteur.textContent = entier(Math.round(vue.nuage.facteur));",
    "${enFrancais(d.raideur)} µN par case",
    "soit ${enFrancais(d.newtons)} N/m",
    "${enFrancais(d.effortMax)} µN",
    "p.densite === vif.densite && p.raideur === vif.raideur",
];

/// Les valeurs du prototype que la page ne doit plus écrire en dur : elles viennent du module.
const VALEURS_INTERDITES: [&str; 11] =
    ["33 relient", "40 relient", "2,55", "4,44", "0,91", "0,37", "8,29", "28,3", "1,18", "4,04", "13 environ"];

/// Les retouches R2 et R4 : reprendre la croissance oublie la pièce, et le fil a un délai de garde.
const RETOUCHES_R2_R4: [&str; 2] = ["vue.numero === SCENE_PIECE) oublierPiece();", "const GARDE = 60;"];

/// Les fonctions que chaque code emploie, en plus de celles qu'il partage avec l'autre.
const FONCTIONS_DE_LA_PAGE: [&str; 4] = [
    "mycelium_colonie_plaques_touchees",
    "mycelium_colonie_piece_epaisseur",
    "mycelium_nuage_droite",
    "mycelium_nuage_facteur_des_ponts",
];

/// Les fonctions que le fil de l'essai emploie.
const FONCTIONS_DU_FIL: [&str; 5] = [
    "mycelium_colonie_ecraser",
    "mycelium_colonie_raideur",
    "mycelium_colonie_raideur_newtons_par_metre",
    "mycelium_colonie_piece_deplacement",
    "mycelium_colonie_empreinte_mot",
];

fn racine() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn chemin_module() -> std::path::PathBuf {
    racine().join("docs").join("mycelium.wasm")
}

fn lire_module() -> Vec<u8> {
    std::fs::read(chemin_module()).unwrap_or_else(|erreur| panic!("docs/mycelium.wasm se lit : {erreur}"))
}

fn lire_page(nom: &str) -> String {
    std::fs::read_to_string(racine().join("docs").join(nom))
        .unwrap_or_else(|erreur| panic!("docs/{nom} existe et se lit : {erreur}"))
}

// ---------------------------------------------------------------------------------------------------------------
// Un petit lecteur du format binaire WebAssembly : juste ce qu'il faut pour la section des exportations, comme dans
// `etape_28_page.rs`.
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
    sans_commentaires(&lire_page("colonie.js"))
}

/// Le code de `docs/ecrasement.js`, sans ses commentaires.
fn lire_le_code_du_fil() -> String {
    sans_commentaires(&lire_page("ecrasement.js"))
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
    let texte = std::fs::read_to_string(racine().join("references").join(nom))
        .unwrap_or_else(|erreur| panic!("references/{nom} se lit : {erreur}"));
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

/// 1. Le `<select id="scene">` a douze `<option>`, de valeurs `"0"` à `"11"` ; la dixième contient
///    `>La pièce écrasée</option>` ; le code de `colonie.js` contient, entre guillemets, l'empreinte de
///    `references/colonie-piece.empreinte`.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn la_dixieme_scene_est_la_piece_ecrasee() {
    let html = lire_page("colonie.html");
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

    let (_, texte) = options.get(9).expect("une dixième <option> lue");
    assert_eq!(texte, "la pièce écrasée", "le texte de la dixième <option> n'est pas « La pièce écrasée »");
    assert!(
        html.contains(">La pièce écrasée</option>"),
        "la dixième <option> ne contient pas « >La pièce écrasée</option> »"
    );

    let code = lire_le_code_de_colonie_js();
    let empreinte = lire_empreinte_de_reference("colonie-piece.empreinte");
    assert!(
        code.contains(&format!("\"{empreinte}\"")),
        "le code de colonie.js ne porte pas l'empreinte de references/colonie-piece.empreinte entre guillemets"
    );
}

/// 2. `colonie.html` a un élément pour chacun des seize `id`, et le code de `colonie.js` le demande par
///    `getElementById("…")` : du bouton « Écraser » aux légendes de la pièce et du nuage.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn la_page_a_le_bouton_la_raideur_et_le_nuage() {
    let html = lire_page("colonie.html");
    let existants: BTreeSet<String> = balises(&html).iter().filter_map(|balise| attribut_id(balise)).collect();
    let demandes = identifiants_demandes(&lire_le_code_de_colonie_js());
    assert!(!demandes.is_empty(), "colonie.js ne demande aucun élément par getElementById");

    for identifiant in IDS_DE_LA_PIECE {
        assert!(existants.contains(identifiant), "colonie.html n'a pas d'élément d'id « {identifiant} »");
        assert!(
            demandes.iter().any(|demande| demande == identifiant),
            "colonie.js ne demande pas l'élément d'id « {identifiant} » par getElementById"
        );
    }

    for attendu in [
        "<button class=\"principal\" id=\"ecraser\" type=\"button\" disabled>Écraser</button>",
        "<section class=\"bloc\" id=\"bloc-piece\" hidden>",
        "<canvas id=\"nuage\"",
        "aria-label=\"Le nuage : la raideur",
    ] {
        assert!(html.contains(attendu), "colonie.html ne contient pas « {attendu} »");
    }
}

/// 3. `colonie.html`, sans blancs, dit ce que le chiffre est et n'est pas ; le code de `colonie.js`, sans blancs,
///    dit quand la colonie touche le plafond au pas 65.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn la_page_dit_ce_que_le_chiffre_est_et_n_est_pas() {
    let html = sans_blancs(&lire_page("colonie.html"));
    for phrase in PHRASES_DE_LA_PAGE {
        assert!(html.contains(phrase), "colonie.html ne dit pas « {phrase} »");
    }
    for phrase in PHRASES_T2 {
        assert!(html.contains(phrase), "colonie.html ne dit pas « {phrase} » (la retouche T2 est dans la page posée)");
    }

    let code = sans_blancs(&lire_le_code_de_colonie_js());
    assert!(
        code.contains("avec la graine 1, la colonie touche le plafond \" + \"au pas 65"),
        "colonie.js ne dit pas que la colonie touche le plafond au pas 65"
    );
}

/// 4. Le code de `colonie.js` a un seul `new Worker("ecrasement.js")`, et deux `new Worker(` en tout ; tout nom
///    `mycelium_…` des deux codes est une fonction exportée par `docs/mycelium.wasm` ; et le fil n'emploie ni
///    `fetch(`, ni `import`, ni `.wasm`.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn le_fil_de_l_essai_n_emploie_que_le_module() {
    let code_page = lire_le_code_de_colonie_js();
    let code_fil = lire_le_code_du_fil();

    assert_eq!(code_page.matches("new Worker(").count(), 2, "colonie.js n'a pas deux « new Worker( »");
    assert_eq!(
        code_page.matches("new Worker(\"ecrasement.js\")").count(),
        1,
        "colonie.js ne lance pas new Worker(\"ecrasement.js\") à un seul endroit"
    );
    assert!(code_page.contains("module: vue.compile"), "colonie.js n'envoie pas « module: vue.compile » au fil");
    assert!(
        code_page.contains("empreinte: empreinte(e.m)"),
        "colonie.js n'envoie pas « empreinte: empreinte(e.m) » au fil"
    );

    for interdit in ["fetch(", "import", "http", ".wasm", "eval(", "XMLHttpRequest", "importScripts"] {
        assert!(!code_fil.contains(interdit), "le code de ecrasement.js contient « {interdit} »");
    }
    assert!(
        code_fil.contains("WebAssembly.instantiate(module, {})"),
        "ecrasement.js n'instancie pas le module avec « WebAssembly.instantiate(module, {{}}) »"
    );
    assert!(
        code_fil.contains("if (lireEmpreinte(m) !== empreinte) {"),
        "ecrasement.js ne vérifie pas « if (lireEmpreinte(m) !== empreinte) {{ »"
    );

    let module = analyser(&lire_module());
    let exportees: BTreeSet<String> =
        module.exportations.iter().filter(|exportation| exportation.genre == 0).map(|e| e.nom.clone()).collect();
    assert!(!exportees.is_empty(), "docs/mycelium.wasm n'exporte aucune fonction");

    let employes_page = noms_employes(&code_page);
    let employes_fil = noms_employes(&code_fil);
    assert!(!employes_page.is_empty(), "le code de colonie.js n'emploie aucun nom mycelium_…");
    assert!(!employes_fil.is_empty(), "le code de ecrasement.js n'emploie aucun nom mycelium_…");

    for employes in [&employes_page, &employes_fil] {
        let inconnus: Vec<&String> = employes.difference(&exportees).collect();
        assert!(inconnus.is_empty(), "des noms mycelium_… employés ne sont pas exportés par le module : {inconnus:?}");
    }

    for nom in FONCTIONS_DE_LA_PAGE {
        assert!(employes_page.contains(nom), "colonie.js n'emploie pas {nom}");
    }
    for nom in FONCTIONS_DU_FIL {
        assert!(employes_fil.contains(nom), "ecrasement.js n'emploie pas {nom}");
    }
}

/// 5. Le code de `colonie.js`, sans blancs, lit ses nombres dans le module ; ni ce code ni `colonie.html` n'écrit
///    les valeurs du prototype en dur. Avec les retouches R2 et R4, reprendre la croissance oublie la pièce et le
///    fil a un délai de garde.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn la_page_lit_ses_nombres_dans_le_module() {
    let code = sans_blancs(&lire_le_code_de_colonie_js());
    let html = lire_page("colonie.html");

    for lecture in LECTURES_DANS_LE_MODULE {
        assert!(code.contains(lecture), "colonie.js ne lit pas « {lecture} » dans le module");
    }

    for interdit in VALEURS_INTERDITES {
        assert!(!code.contains(interdit), "colonie.js écrit en dur « {interdit} », une valeur du prototype");
        assert!(!html.contains(interdit), "colonie.html écrit en dur « {interdit} », une valeur du prototype");
    }

    for retouche in RETOUCHES_R2_R4 {
        assert!(code.contains(retouche), "colonie.js ne porte pas la retouche « {retouche} »");
    }
}

/// 6. Les deux scripts sont du JavaScript valide : `node --check docs/colonie.js` et
///    `node --check docs/ecrasement.js` réussissent. Le contrôle est sauté, avec une note, quand Node est absent.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn les_scripts_sont_du_javascript_valide() {
    if !node_est_la() {
        return;
    }
    for nom in ["colonie.js", "ecrasement.js"] {
        let script = racine().join("docs").join(nom);
        let sortie = Command::new("node")
            .arg("--check")
            .arg(&script)
            .output()
            .unwrap_or_else(|erreur| panic!("le lancement de Node échoue : {erreur}"));
        assert!(sortie.status.success(), "{nom} n'est pas valide : {}", String::from_utf8_lossy(&sortie.stderr));
    }
}
