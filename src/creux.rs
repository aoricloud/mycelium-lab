//! Creux : le solveur linéaire creux du calcul de raideur en volume (étape 29, M4).
//!
//! Le même service que [`crate::systeme::resoudre_avec_imposes`] (les déplacements, les réactions, l'énergie, et le
//! refus d'un mécanisme), pour une matrice symétrique définie positive **creuse** : on ne range que ses termes non
//! nuls. Le solveur plein de [`crate::systeme`] coûte `n³/3` opérations et `n²` nombres, ce qui le borne à quelques
//! milliers d'inconnues ; une colonie en volume en a plus de 200 000 (les deux pièces de la page, à la graine 1 : 37 799 et
//! 38 902 nœuds, six inconnues chacun), mais chaque inconnue n'en touche que quelques dizaines.
//!
//! # La méthode
//!
//! 1. **Les inconnues libres** : comme dans `systeme`, les degrés de liberté imposés sortent du système et leurs
//!    valeurs passent au second membre (`f_l − K_li u_i`).
//! 2. **La renumérotation** ([`Renumerotation`]) : l'ordre dans lequel on élimine les inconnues décide du
//!    **remplissage**, les termes de `L` qui sont nuls dans `A`. Le **degré minimal** travaille sur le graphe des
//!    **nœuds** (l'appelant dit à quel nœud appartient chaque inconnue, [`MatriceCreuse::avec_noeuds`]). Sa définition
//!    fixe l'ordre, sans rien laisser au code :
//!    - les sommets sont les nœuds qui ont au moins une inconnue **libre** ; deux nœuds différents sont voisins si un
//!      terme **rangé** de la matrice (même nul) joint une inconnue libre de l'un à une inconnue libre de l'autre ;
//!    - le **degré** d'un nœud est le nombre de ses voisins (des nœuds, quel que soit leur nombre d'inconnues) ;
//!    - à chaque pas, on élimine le nœud de plus petit degré, **le plus petit numéro de nœud à égalité** ; ses voisins
//!      deviennent voisins deux à deux, il sort du graphe, et les degrés sont **recomptés exactement** (ni degré
//!      approché, ni nœuds fusionnés, ni plusieurs nœuds éliminés d'un coup) ;
//!    - les inconnues libres du nœud éliminé prennent les rangs suivants, dans l'ordre croissant de leurs numéros
//!      (pour des poutres, l'ordre de leurs axes).
//!
//!    Le code est libre de sa structure tant qu'il rend **cet ordre-là** (un test le compare à cette définition). Pour
//!    ne pas ranger tout le graphe d'élimination, on le tient sous la forme du **graphe quotient** (un nœud éliminé
//!    devient un « élément » qui retient la liste de ses voisins ; les voisins d'un nœud sont alors ses voisins directs
//!    et ceux de ses éléments), et le degré est recompté exactement après chaque élimination (George et Liu, *Computer
//!    Solution of Large Sparse Positive Definite Systems*, 1981, ch. 5 ; George
//!    et Liu 1989, *SIAM Review* 31, « The evolution of the minimum degree ordering algorithm » : cités de mémoire, pas
//!    relus). Une colonie est un **arbre** plus quelques ponts : un arbre éliminé feuilles d'abord ne remplit rien, et
//!    le degré minimal prend toujours une feuille (degré un) tant qu'il en reste.
//! 3. **La factorisation symbolique** : l'**arbre d'élimination** (l'algorithme de Liu, avec compression des chemins),
//!    puis le motif de chaque ligne de `L` (les sommets de l'arbre atteints en remontant depuis les termes de la ligne
//!    de `A`) ; le nombre de termes de `L` est connu **avant** le calcul, et au-delà du plafond donné le système est
//!    refusé ([`ErreurCreuse::TropGrand`]) avant que la mémoire de `L` ne soit prise (T. A. Davis, *Direct Methods for
//!    Sparse Linear Systems*, SIAM 2006, ch. 4, `cs_etree`, `cs_ereach` et `cs_chol` : cités de mémoire, pas relus).
//! 4. **La factorisation numérique** `Â = L Lᵀ` de la matrice mise à l'échelle, **ligne par ligne** : la ligne `r` de
//!    `L` est la solution d'un système triangulaire creux par les colonnes déjà calculées. `L` est rangée **par
//!    colonnes** (les lignes de chaque colonne croissantes), sa diagonale à part.
//! 5. **Le plus petit mode** et le refus d'un mécanisme : ceux de `systeme`, mot pour mot.
//! 6. La descente, la remontée, puis les réactions et l'énergie, comme dans `systeme`.
//!
//! # La mise à l'échelle et le mécanisme
//!
//! Ceux de [`crate::systeme`] : on divise la ligne et la colonne `i` par `√A[i][i]`, la diagonale de la matrice mise à
//! l'échelle est prise pour `1.0` ; le plus petit mode est estimé par deux pas d'itération inverse, le vecteur de
//! départ pesant chaque inconnue par `1 / L[i][i]²`, et un système dont le mode est au plus
//! [`SEUIL_SINGULIER`](crate::systeme::SEUIL_SINGULIER) (ou n'est pas un nombre) rend [`ErreurCreuse::Mecanisme`]. **Un
//! système singulier ne rend jamais un nombre.**
//!
//! # Égal à `systeme` dans l'ordre naturel : les opérations, une à une
//!
//! Sans renumérotation ([`Renumerotation::Aucune`]), le résultat est **celui de `systeme`, nombre pour nombre** (au
//! sens de `==` ; le signe d'un zéro peut différer). Ce n'est vrai que si chaque opération en `f64` est celle de
//! `systeme.rs`, dans le même ordre. `m` est le nombre d'inconnues libres, `r` et `c` leurs rangs dans l'ordre
//! d'élimination, `g(r)` le degré de liberté de l'inconnue de rang `r`, `A` la matrice libre :
//!
//! 1. l'échelle : `s[r] = 1.0 / A[r][r].sqrt()` ; un terme de la matrice mise à l'échelle, ligne `r`, colonne
//!    `c < r` : `Â[r][c] = A[r][c] * s[r] * s[c]` (la ligne d'abord : `(A[r][c] * s[r]) * s[c]`) ; sa diagonale est
//!    prise pour `1.0`, sans la calculer ;
//! 2. un terme de `L`, pour `c < r` : on part de `Â[r][c]` (zéro s'il n'est pas rangé), on retranche **un à un** les
//!    produits `L[r][k] * L[c][k]` pour `k` **croissant** de `0` à `c − 1` (ceux dont les deux facteurs sont dans le
//!    motif ; les autres sont nuls dans le plein), puis on **divise** par `L[c][c]` (on ne multiplie pas par son
//!    inverse) ;
//! 3. le pivot : on part de `1.0`, on retranche un à un les carrés `L[r][k] * L[r][k]` pour `k` croissant ; s'il
//!    n'est pas `> 0.0` (nul, négatif ou `NaN`), le système est refusé ; sinon `L[r][r]` est sa racine ;
//! 4. la descente `L z = x`, pour `r` croissant : `x[r]` moins, un à un, les `L[r][k] * x[k]` pour `k` croissant,
//!    puis **divisé** par `L[r][r]` ; la remontée `Lᵀ y = z`, pour `r` décroissant : `x[r]` moins, un à un, les
//!    `L[k][r] * x[k]` pour `k` **croissant** de `r + 1` à `m − 1`, puis divisé par `L[r][r]` ;
//! 5. le plus petit mode : le vecteur de départ `z[r] = 1.0 / (L[r][r] * L[r][r])` ; deux fois : `d` est une copie de
//!    `z`, `z` devient la solution de `Â z = d` (le point 4), et `mode = (z·d) / (z·z)`, chaque produit scalaire sommé
//!    à partir de `0.0` pour `r` croissant ; le mode rendu est celui du second pas ;
//! 6. le second membre de l'inconnue de rang `r` : on part de `f[g(r)]`, on retranche un à un les
//!    `K[g(r)][j] * valeur` des degrés de liberté imposés `(j, valeur)` **dans l'ordre de la liste `imposes`** (un
//!    terme qui n'est pas rangé est sauté), puis on multiplie par `s[r]` ; après la descente et la remontée, le
//!    déplacement est `x[r] * s[r]` ; un degré de liberté imposé garde sa valeur, au bit près ;
//! 7. pour chaque degré de liberté `i`, de `0` à `n − 1` : `ku` est la ligne `i` de `K` fois les déplacements, sommée
//!    à partir de `0.0` dans l'ordre des colonnes rangées ; la réaction est `ku − f[i]` si `i` est imposé, `0.0`
//!    sinon ; l'énergie, partie de `0.0`, reçoit `0.5 * u[i] * ku`.
//!
//! Sauter une soustraction que le plein fait avec un zéro (`x − 0 · y`) ne change pas `x`, et la multiplication de
//! `f64` est commutative au bit près. Une seule exception connue : un terme infini ou `NaN` que le plein multiplierait
//! par un zéro rangé (`0 · ∞ = NaN`) ; les deux refusent alors le plus souvent le système, mais pas forcément de la
//! même façon.
//!
//! Avec le degré minimal ([`Renumerotation::DegreMinimal`]), ce sont **les mêmes opérations sur la matrice libre
//! rangée dans l'ordre d'élimination** : les déplacements, le plus petit mode et le nombre de termes de `L` sont, au
//! bit près, ceux de l'ordre naturel appliqué à cette matrice rangée ; les réactions et l'énergie (le point 7) se
//! somment toujours dans l'ordre des degrés de liberté et des colonnes de `K`. Par rapport à l'ordre naturel de `K`
//! elle-même, ce sont les mêmes nombres **à l'arrondi près**.
//!
//! # Le déterminisme
//!
//! Des boucles dans un ordre fixe, les égalités du degré minimal départagées par le plus petit numéro, un `BTreeSet` et
//! des `Vec`, aucune `HashMap`, ni fil ni parallélisme, ni `unsafe` ; parmi les fonctions de `f64`, seulement
//! `+ - * /` et `sqrt`. Le même résultat, bit à bit, sur toutes les machines.

use std::collections::BTreeSet;

use crate::systeme::{Mecanisme, Resolution, SEUIL_SINGULIER};

/// Le plafond du nombre de termes de `L` (diagonale comprise) que [`crate::poutres3d`] donne au solveur : 20 millions,
/// soit 240 Mo pour `L` (un `f64` et un numéro de ligne de quatre octets par terme). **Mesuré** (prototype de l'étape
/// 29, sur un Ryzen 7 5700X) : une colonie de 20 338 segments sans ponts en demande 1,0 million (un arbre ne remplit
/// rien) ; avec 4 213 ponts approchés, 3,2 millions ; une grille cubique de 19³ nœuds, 19,8 millions (30 s, 272 Mo pour
/// tout le processus) ; de 20³, 26,6 millions (40 s, 357 Mo) : refusée.
pub const TERMES_MAX: usize = 20_000_000;

/// Une matrice carrée creuse de `n` lignes, **symétrique par contrat** : chaque ligne range ses termes non nuls (les
/// deux triangles), par colonnes croissantes, et le nœud de chacune de ses inconnues (pour la renumérotation).
#[derive(Clone, Debug, PartialEq)]
pub struct MatriceCreuse {
    n: usize,
    /// Les termes de la ligne `i` sont aux places `debuts[i]..debuts[i + 1]`.
    debuts: Vec<usize>,
    colonnes: Vec<usize>,
    valeurs: Vec<f64>,
    /// Le nœud de chaque inconnue ; par défaut, chaque inconnue est son propre nœud.
    noeud_de: Vec<usize>,
}

impl MatriceCreuse {
    /// La matrice de `n` lignes dont les termes sont donnés par des triplets `(ligne, colonne, valeur)`. Plusieurs
    /// triplets à la même place s'ajoutent, **dans l'ordre de la liste**, à partir de zéro (comme `k[i][j] += v` dans
    /// une matrice pleine remplie dans le même ordre : la première valeur rangée est `0.0 + v`, donc `-0.0` devient
    /// `0.0`). Toute place nommée par un triplet est rangée, même si sa valeur est nulle ou le devient. Chaque inconnue
    /// est son propre nœud.
    ///
    /// Le solveur lit le triangle inférieur pour factoriser, les lignes entières pour les réactions et le second membre
    /// : l'appelant donne les deux triangles, égaux (`(i, j, v)` et `(j, i, v)`).
    ///
    /// # Panics
    ///
    /// Panique si une ligne ou une colonne sort de `0..n` ; le message contient « hors d'une matrice ».
    pub fn depuis_termes(n: usize, termes: &[(usize, usize, f64)]) -> MatriceCreuse {
        for &(i, j, _) in termes {
            assert!(i < n && j < n, "le terme ({i}, {j}) est hors d'une matrice de {n} × {n}");
        }
        // Un tri stable par place : les triplets d'une même place restent dans l'ordre de la liste.
        let mut ordre: Vec<usize> = (0..termes.len()).collect();
        ordre.sort_by_key(|&t| (termes[t].0, termes[t].1));
        let (mut debuts, mut colonnes, mut valeurs) = (vec![0; n + 1], Vec::new(), Vec::new());
        let mut p = 0;
        for i in 0..n {
            while p < ordre.len() && termes[ordre[p]].0 == i {
                let j = termes[ordre[p]].1;
                let mut somme = 0.0;
                while p < ordre.len() && termes[ordre[p]].0 == i && termes[ordre[p]].1 == j {
                    somme += termes[ordre[p]].2;
                    p += 1;
                }
                colonnes.push(j);
                valeurs.push(somme);
            }
            debuts[i + 1] = colonnes.len();
        }
        MatriceCreuse { n, debuts, colonnes, valeurs, noeud_de: (0..n).collect() }
    }

    /// La matrice de blocs de `cote × cote` termes dont on donne le motif et les ajouts, sans jamais garder la liste des
    /// ajouts : la mémoire prise est celle de la matrice, à peu de chose près. Pour chaque nœud `a`, `voisins[a]` est la
    /// liste croissante, sans répétition, des nœuds `b` dont le bloc `(a, b)` est rangé (lui-même compris s'il l'est) ; tous
    /// les termes d'un bloc rangé le sont, même nuls. `ajouts` reçoit une fonction `(a, b, i, j, v)` qui ajoute `v` au terme
    /// `(cote · a + i, cote · b + j)`, dans l'ordre des appels et à partir de zéro. L'inconnue `cote · a + i` appartient au
    /// nœud `a`. Si chaque place d'un bloc rangé reçoit au moins un ajout, c'est la matrice que
    /// [`MatriceCreuse::depuis_termes`] rend pour la liste des mêmes triplets, bit pour bit, avec ces nœuds.
    ///
    /// # Panics
    ///
    /// Panique si la liste d'un nœud n'est pas strictement croissante, ou nomme un nœud qui n'existe pas (le message contient
    /// « n'est pas un motif ») ; si un ajout tombe hors du motif : un bloc qui n'est pas rangé, ou une place hors du bloc (le message contient
    /// « hors du motif ») ; ou si `a` n'est pas un nœud.
    pub fn depuis_blocs(
        cote: usize,
        voisins: &[Vec<usize>],
        ajouts: impl FnOnce(&mut dyn FnMut(usize, usize, usize, usize, f64)),
    ) -> MatriceCreuse {
        for (a, liste) in voisins.iter().enumerate() {
            let croissante = liste.windows(2).all(|paire| paire[0] < paire[1]);
            assert!(
                croissante && liste.last().is_none_or(|&b| b < voisins.len()),
                "la liste du nœud {a}, {liste:?}, n'est pas un motif de {} nœuds",
                voisins.len()
            );
        }
        let n = cote * voisins.len();
        let mut debuts = Vec::with_capacity(n + 1);
        debuts.push(0);
        let blocs: usize = voisins.iter().map(Vec::len).sum();
        let mut colonnes = Vec::with_capacity(cote * cote * blocs);
        for liste in voisins {
            for _ in 0..cote {
                for &b in liste {
                    colonnes.extend((0..cote).map(|j| cote * b + j));
                }
                debuts.push(colonnes.len());
            }
        }
        let mut valeurs = vec![0.0; colonnes.len()];
        ajouts(&mut |a, b, i, j, v| {
            let rang = voisins[a].binary_search(&b).unwrap_or_else(|_| panic!("le bloc ({a}, {b}) est hors du motif"));
            assert!(i < cote && j < cote, "le terme ({i}, {j}) d'un bloc de {cote} × {cote} est hors du motif");
            valeurs[debuts[cote * a + i] + cote * rang + j] += v;
        });
        MatriceCreuse { n, debuts, colonnes, valeurs, noeud_de: (0..n).map(|i| i / cote).collect() }
    }

    /// La matrice creuse d'une matrice pleine `a` de `n × n` nombres, rangée ligne par ligne : ses termes non nuls (un
    /// `NaN` compte comme non nul ; `-0.0` est un zéro).
    ///
    /// # Panics
    ///
    /// Panique si `a` n'a pas `n × n` nombres.
    pub fn depuis_pleine(a: &[f64], n: usize) -> MatriceCreuse {
        assert_eq!(a.len(), n * n, "une matrice de {n} × {n} a {} nombres, pas {}", n * n, a.len());
        let (mut debuts, mut colonnes, mut valeurs) = (vec![0; n + 1], Vec::new(), Vec::new());
        for i in 0..n {
            for j in 0..n {
                let v = a[i * n + j];
                if v != 0.0 {
                    colonnes.push(j);
                    valeurs.push(v);
                }
            }
            debuts[i + 1] = colonnes.len();
        }
        MatriceCreuse { n, debuts, colonnes, valeurs, noeud_de: (0..n).collect() }
    }

    /// La même matrice, dont l'inconnue `i` appartient au nœud `noeud_de[i]` : la renumérotation garde ensemble les
    /// inconnues d'un même nœud. Les numéros de nœud sont libres, de `0` à `n − 1`.
    ///
    /// # Panics
    ///
    /// Panique si `noeud_de` n'a pas `n` numéros (le message contient « un nœud par inconnue »), ou si un numéro
    /// n'est pas dans `0..n`.
    pub fn avec_noeuds(mut self, noeud_de: Vec<usize>) -> MatriceCreuse {
        assert_eq!(
            noeud_de.len(),
            self.n,
            "il faut un nœud par inconnue : {} numéros pour {} inconnues",
            noeud_de.len(),
            self.n
        );
        for (i, &noeud) in noeud_de.iter().enumerate() {
            assert!(noeud < self.n, "le nœud {noeud} de l'inconnue {i} n'est pas dans 0..{}", self.n);
        }
        self.noeud_de = noeud_de;
        self
    }

    /// Le nombre de lignes (et de colonnes).
    pub fn n(&self) -> usize {
        self.n
    }

    /// Le nombre de termes rangés, des deux triangles.
    pub fn termes(&self) -> usize {
        self.colonnes.len()
    }

    /// Les colonnes et les valeurs des termes rangés de la ligne `i`, par colonnes croissantes.
    ///
    /// # Panics
    ///
    /// Panique si `i` n'est pas dans `0..n`.
    pub fn ligne(&self, i: usize) -> (&[usize], &[f64]) {
        assert!(i < self.n, "la ligne {i} est hors d'une matrice de {} lignes", self.n);
        let places = self.debuts[i]..self.debuts[i + 1];
        (&self.colonnes[places.clone()], &self.valeurs[places])
    }

    /// Le terme `(i, j)`, zéro s'il n'est pas rangé.
    ///
    /// # Panics
    ///
    /// Panique si `i` n'est pas dans `0..n`.
    pub fn terme(&self, i: usize, j: usize) -> f64 {
        let (colonnes, valeurs) = self.ligne(i);
        colonnes.binary_search(&j).map_or(0.0, |place| valeurs[place])
    }

    /// Le produit `A x`, chaque ligne sommée dans l'ordre de ses colonnes à partir de zéro.
    ///
    /// # Panics
    ///
    /// Panique si `x` n'a pas `n` nombres.
    pub fn produit(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.n, "un produit de {} lignes attend {} nombres, pas {}", self.n, self.n, x.len());
        (0..self.n).map(|i| self.produit_de_la_ligne(i, x)).collect()
    }

    /// La ligne `i` fois `x`, sommée à partir de zéro dans l'ordre des colonnes rangées.
    fn produit_de_la_ligne(&self, i: usize, x: &[f64]) -> f64 {
        let (colonnes, valeurs) = self.ligne(i);
        colonnes.iter().zip(valeurs).fold(0.0, |somme, (&j, &v)| somme + v * x[j])
    }

    /// La place du terme `(i, j)` parmi les termes rangés, `None` s'il n'est pas rangé.
    fn place(&self, i: usize, j: usize) -> Option<usize> {
        let debut = self.debuts[i];
        self.colonnes[debut..self.debuts[i + 1]].binary_search(&j).ok().map(|p| debut + p)
    }
}

/// L'ordre d'élimination des inconnues libres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renumerotation {
    /// L'ordre des numéros, tel quel : les nombres de [`crate::systeme`], au bit près (voir le module). Le remplissage
    /// peut être grand.
    Aucune,
    /// Le degré minimal sur le graphe des nœuds (voir le module).
    DegreMinimal,
}

/// Ce que le calcul a coûté, et le plus petit mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Statistiques {
    /// Le nombre d'inconnues libres `m`.
    pub inconnues: usize,
    /// Le nombre d'inconnues libres plus le nombre de termes rangés (même nuls) strictement sous la diagonale de la
    /// matrice libre : son triangle inférieur, diagonale comprise.
    pub termes_de_a: usize,
    /// Le nombre de termes de `L`, diagonale comprise (au plus `m (m + 1) / 2`), dans l'ordre d'élimination choisi :
    /// compté sur le motif des termes rangés sans lire leurs valeurs, c'est celui d'une élimination symbolique.
    pub termes_de_l: usize,
    /// Le plus petit mode de la matrice libre mise à l'échelle (`+∞` sans inconnue libre) : voir [`crate::systeme`].
    pub plus_petit_mode: f64,
}

/// Ce qui empêche le calcul : jamais un nombre à la place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurCreuse {
    /// La matrice libre est singulière, n'est pas définie positive, ou est trop mal conditionnée pour qu'on la
    /// distingue d'une matrice singulière (son plus petit mode est au plus
    /// [`SEUIL_SINGULIER`](crate::systeme::SEUIL_SINGULIER)).
    Mecanisme,
    /// `L` aurait plus de termes que le plafond donné (ou plus de `u32::MAX` inconnues libres) : `termes_de_l` est son
    /// nombre de termes, connu avant le calcul (saturé à `usize::MAX`).
    TropGrand {
        /// Le nombre de termes de `L`, diagonale comprise.
        termes_de_l: usize,
    },
}

impl From<Mecanisme> for ErreurCreuse {
    fn from(_: Mecanisme) -> Self {
        ErreurCreuse::Mecanisme
    }
}

/// Le plus petit mode de la matrice libre de `k` (sans les degrés de liberté de `imposes`, dont les valeurs ne servent
/// pas), dans l'ordre `renumerotation` : la mesure que compare [`SEUIL_SINGULIER`](crate::systeme::SEUIL_SINGULIER)
/// (voir [`crate::systeme`]). Zéro si la matrice libre n'est pas définie positive, `+∞` sans inconnue libre.
///
/// # Errors
///
/// [`ErreurCreuse::TropGrand`] si `L` aurait plus de `termes_max` termes ; jamais [`ErreurCreuse::Mecanisme`] : une
/// diagonale sans raideur rend `Ok(0.0)` avant le compte, un pivot qui n'est pas strictement positif rend `Ok(0.0)`
/// après (l'ordre de [`resoudre_avec_imposes`]).
///
/// # Panics
///
/// Panique si un degré de liberté imposé sort de `0..n` ou se répète : dans les deux cas le message, celui de
/// `systeme`, contient « imposé deux fois ».
pub fn plus_petit_mode(
    k: &MatriceCreuse,
    imposes: &[(usize, f64)],
    renumerotation: Renumerotation,
    termes_max: usize,
) -> Result<f64, ErreurCreuse> {
    let est_impose = verifier_les_imposes(k.n(), imposes);
    let plan = match preparer(k, &est_impose, renumerotation, termes_max) {
        Ok(plan) => plan,
        Err(ErreurCreuse::Mecanisme) => return Ok(0.0), // une diagonale sans raideur
        Err(e) => return Err(e),
    };
    Ok(factoriser(k, &plan).map_or(0.0, |facteur| facteur.plus_petit_mode()))
}

/// Résout `K u = f` quand certains degrés de liberté sont imposés, comme [`crate::systeme::resoudre_avec_imposes`] :
/// `imposes` donne des couples (degré de liberté, valeur finie), sans répétition et dans `0..n` ; les autres sont les
/// inconnues libres, `K_ll u_l = f_l − K_li u_i` ; les réactions aux degrés de liberté imposés sont `K u − f` à ces
/// places (zéro exactement ailleurs), l'énergie `½ uᵀ K u`. Rend aussi les [`Statistiques`] du calcul.
///
/// # Errors
///
/// Dans cet ordre :
///
/// 1. [`ErreurCreuse::Mecanisme`] si la diagonale d'une inconnue libre n'est pas un nombre fini strictement positif,
///    ou n'est pas rangée : avant tout compte, quel que soit le plafond ;
/// 2. [`ErreurCreuse::TropGrand`] si `L` aurait plus de `termes_max` termes, diagonale comprise (à l'égalité, le
///    système est accepté) : avant de prendre la mémoire de `L` et avant tout calcul numérique ;
/// 3. [`ErreurCreuse::Mecanisme`] si un pivot n'est pas strictement positif, ou si le plus petit mode est au plus
///    [`SEUIL_SINGULIER`](crate::systeme::SEUIL_SINGULIER) ou n'est pas un nombre.
///
/// # Panics
///
/// Panique si `f` n'a pas `n` nombres (le message contient « forces sont attendues »), ou si un degré de liberté
/// imposé sort de `0..n` ou se répète (le message, celui de `systeme`, contient « imposé deux fois »).
pub fn resoudre_avec_imposes(
    k: &MatriceCreuse,
    f: &[f64],
    imposes: &[(usize, f64)],
    renumerotation: Renumerotation,
    termes_max: usize,
) -> Result<(Resolution, Statistiques), ErreurCreuse> {
    let n = k.n();
    assert!(f.len() == n, "{n} forces sont attendues, pas {}", f.len());
    let est_impose = verifier_les_imposes(n, imposes);
    let plan = preparer(k, &est_impose, renumerotation, termes_max)?;
    let facteur = factoriser(k, &plan).ok_or(Mecanisme)?;
    let mode = facteur.plus_petit_mode();
    if mode.is_nan() || mode <= SEUIL_SINGULIER {
        return Err(Mecanisme.into());
    }

    // Le second membre de chaque inconnue libre, dans l'ordre d'élimination : `f` moins les termes des imposés, dans
    // l'ordre de la liste `imposes`, puis la mise à l'échelle.
    let mut place_dans_la_liste = vec![usize::MAX; n];
    for (p, &(ddl, _)) in imposes.iter().enumerate() {
        place_dans_la_liste[ddl] = p;
    }
    let mut x = Vec::with_capacity(plan.ordre.len());
    let mut touches: Vec<(usize, f64)> = Vec::new();
    for (r, &i) in plan.ordre.iter().enumerate() {
        touches.clear();
        let (colonnes, valeurs) = k.ligne(i);
        for (&j, &v) in colonnes.iter().zip(valeurs) {
            if place_dans_la_liste[j] != usize::MAX {
                touches.push((place_dans_la_liste[j], v));
            }
        }
        touches.sort_unstable_by_key(|&(p, _)| p);
        let mut second_membre = f[i];
        for &(p, v) in &touches {
            second_membre -= v * imposes[p].1;
        }
        x.push(second_membre * plan.echelle[r]);
    }
    facteur.resoudre_a_l_echelle(&mut x);

    let mut deplacements = vec![0.0; n];
    for &(ddl, valeur) in imposes {
        deplacements[ddl] = valeur;
    }
    for (r, &i) in plan.ordre.iter().enumerate() {
        deplacements[i] = x[r] * plan.echelle[r];
    }
    let (mut reactions, mut energie) = (vec![0.0; n], 0.0);
    for i in 0..n {
        let ku = k.produit_de_la_ligne(i, &deplacements);
        if est_impose[i] {
            reactions[i] = ku - f[i];
        }
        energie += 0.5 * deplacements[i] * ku;
    }
    let statistiques = Statistiques {
        inconnues: plan.ordre.len(),
        termes_de_a: plan.termes_de_a,
        termes_de_l: plan.termes_de_l,
        plus_petit_mode: mode,
    };
    Ok((Resolution { deplacements, reactions, energie }, statistiques))
}

/// Le marqueur d'un rang ou d'un parent qui n'existe pas.
const AUCUN: usize = usize::MAX;

/// Vérifie les degrés de liberté imposés (dans `0..n`, sans répétition) et rend, pour chaque degré de liberté, s'il est
/// imposé. Le message est celui de [`crate::systeme`].
fn verifier_les_imposes(n: usize, imposes: &[(usize, f64)]) -> Vec<bool> {
    let mut est_impose = vec![false; n];
    for &(ddl, _) in imposes {
        assert!(ddl < n && !est_impose[ddl], "degré de liberté {ddl} hors de 0..{n} ou imposé deux fois");
        est_impose[ddl] = true;
    }
    est_impose
}

/// Ce que le calcul sait des inconnues libres avant de factoriser : leur ordre, leur échelle, l'arbre d'élimination et
/// le compte des termes.
struct Plan {
    /// Le degré de liberté de l'inconnue de chaque rang.
    ordre: Vec<usize>,
    /// Le rang de chaque degré de liberté, `AUCUN` s'il est imposé.
    rang: Vec<usize>,
    /// `1 / √A[r][r]` pour chaque rang.
    echelle: Vec<f64>,
    /// Le parent de chaque rang dans l'arbre d'élimination, `AUCUN` pour une racine.
    parent: Vec<usize>,
    /// Le nombre de termes de chaque colonne de `L`, sous la diagonale.
    termes_par_colonne: Vec<usize>,
    termes_de_a: usize,
    termes_de_l: usize,
}

impl Plan {
    /// Les termes de la ligne de rang `r` de la matrice libre sous la diagonale : (rang de la colonne, valeur).
    fn bas<'a>(&'a self, k: &'a MatriceCreuse, r: usize) -> impl Iterator<Item = (usize, f64)> + 'a {
        let (colonnes, valeurs) = k.ligne(self.ordre[r]);
        colonnes.iter().zip(valeurs).filter_map(move |(&j, &v)| (self.rang[j] < r).then_some((self.rang[j], v)))
    }

    /// Met dans `chemin` les colonnes de `L` non nulles de la ligne de rang `r` (hors diagonale), sans ordre : les
    /// sommets de l'arbre atteints en remontant depuis les termes de la ligne de `A`. `marque` sert de mémoire : une
    /// valeur différente de `r` veut dire « pas encore vu pour cette ligne ».
    fn motif_de_la_ligne(&self, k: &MatriceCreuse, r: usize, marque: &mut [usize], chemin: &mut Vec<usize>) {
        chemin.clear();
        marque[r] = r;
        for (c, _) in self.bas(k, r) {
            let mut i = c;
            while marque[i] != r {
                chemin.push(i);
                marque[i] = r;
                i = self.parent[i];
            }
        }
    }
}

/// Prépare le calcul : la diagonale, l'ordre, l'échelle, l'arbre d'élimination et le compte des termes de `L`, sans
/// prendre la mémoire de `L`.
///
/// # Errors
///
/// [`ErreurCreuse::Mecanisme`] si la diagonale d'une inconnue libre n'est pas rangée, finie et strictement positive ;
/// puis [`ErreurCreuse::TropGrand`] si `L` aurait plus de `termes_max` termes (ou plus de `u32::MAX` inconnues).
fn preparer(
    k: &MatriceCreuse,
    est_impose: &[bool],
    renumerotation: Renumerotation,
    termes_max: usize,
) -> Result<Plan, ErreurCreuse> {
    let n = k.n();
    let libres: Vec<usize> = (0..n).filter(|&i| !est_impose[i]).collect();
    for &i in &libres {
        let diagonale = k.place(i, i).map(|p| k.valeurs[p]);
        if !diagonale.is_some_and(|d| d.is_finite() && d > 0.0) {
            return Err(ErreurCreuse::Mecanisme);
        }
    }
    let m = libres.len();
    if u32::try_from(m).is_err() {
        return Err(ErreurCreuse::TropGrand { termes_de_l: usize::MAX });
    }
    let ordre = match renumerotation {
        Renumerotation::Aucune => libres,
        Renumerotation::DegreMinimal => ordre_de_degre_minimal(k, est_impose),
    };
    let mut rang = vec![AUCUN; n];
    for (r, &i) in ordre.iter().enumerate() {
        rang[i] = r;
    }
    let echelle: Vec<f64> = ordre.iter().map(|&i| 1.0 / k.terme(i, i).sqrt()).collect();
    let mut plan = Plan {
        ordre,
        rang,
        echelle,
        parent: vec![AUCUN; m],
        termes_par_colonne: vec![0; m],
        termes_de_a: m,
        termes_de_l: m,
    };

    // L'arbre d'élimination (Liu, avec compression des chemins) et le compte des termes de A sous la diagonale.
    let mut ancetre = vec![AUCUN; m];
    for r in 0..m {
        let bas: Vec<usize> = plan.bas(k, r).map(|(c, _)| c).collect();
        plan.termes_de_a += bas.len();
        for c in bas {
            let mut i = c;
            while i != AUCUN && i < r {
                let suivant = ancetre[i];
                ancetre[i] = r;
                if suivant == AUCUN {
                    plan.parent[i] = r;
                }
                i = suivant;
            }
        }
    }

    // Le motif de chaque ligne de L, compté : la mémoire de L n'est pas encore prise.
    let (mut marque, mut chemin) = (vec![AUCUN; m], Vec::new());
    let mut termes_par_colonne = vec![0; m];
    let mut termes_de_l = m;
    for r in 0..m {
        plan.motif_de_la_ligne(k, r, &mut marque, &mut chemin);
        termes_de_l = termes_de_l.saturating_add(chemin.len());
        for &c in &chemin {
            termes_par_colonne[c] += 1;
        }
    }
    plan.termes_par_colonne = termes_par_colonne;
    plan.termes_de_l = termes_de_l;
    if termes_de_l > termes_max {
        return Err(ErreurCreuse::TropGrand { termes_de_l });
    }
    Ok(plan)
}

/// L'ordre d'élimination des inconnues libres par degré minimal, sur le graphe des nœuds tenu sous la forme du graphe
/// quotient : un nœud éliminé devient un « élément » qui retient ses voisins ; le degré d'un nœud est le nombre exact
/// de ses voisins (ses voisins directs et ceux de ses éléments), recompté après chaque élimination.
fn ordre_de_degre_minimal(k: &MatriceCreuse, est_impose: &[bool]) -> Vec<usize> {
    let n = k.n();
    let noeud_de = &k.noeud_de;
    // Les voisins directs de chaque nœud : un terme rangé joint deux inconnues libres de deux nœuds différents.
    let mut voisins: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut present = vec![false; n];
    for i in (0..n).filter(|&i| !est_impose[i]) {
        let a = noeud_de[i];
        present[a] = true;
        for &j in k.ligne(i).0 {
            let b = noeud_de[j];
            if !est_impose[j] && a != b {
                if voisins[a].last() != Some(&b) {
                    voisins[a].push(b);
                }
                if voisins[b].last() != Some(&a) {
                    voisins[b].push(a);
                }
            }
        }
    }
    for liste in &mut voisins {
        liste.sort_unstable();
        liste.dedup();
    }
    // Les inconnues libres de chaque nœud, par numéros croissants : `tri` les groupe, `debut` en donne les places.
    let mut tri: Vec<usize> = (0..n).filter(|&i| !est_impose[i]).collect();
    tri.sort_by_key(|&i| noeud_de[i]);
    let mut debut = vec![0; n + 1];
    for &i in &tri {
        debut[noeud_de[i] + 1] += 1;
    }
    for v in 0..n {
        debut[v + 1] += debut[v];
    }

    let mut degre = vec![0; n];
    let mut file = BTreeSet::new();
    for v in (0..n).filter(|&v| present[v]) {
        degre[v] = voisins[v].len();
        file.insert((degre[v], v));
    }
    let mut elements: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut membres: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut vivant = vec![false; n];
    let (mut marque, mut vu) = (vec![0_usize; n], vec![0_usize; n]);
    let (mut tour, mut jeton) = (0, 0);
    let mut ordre = Vec::with_capacity(tri.len());
    while let Some((_, p)) = file.pop_first() {
        ordre.extend_from_slice(&tri[debut[p]..debut[p + 1]]);
        // Les voisins de `p` : ses voisins directs et les membres de ses éléments.
        tour += 1;
        marque[p] = tour;
        let mut autour = Vec::new();
        for &w in &voisins[p] {
            if marque[w] != tour {
                marque[w] = tour;
                autour.push(w);
            }
        }
        for &e in &elements[p] {
            for &w in &membres[e] {
                if marque[w] != tour {
                    marque[w] = tour;
                    autour.push(w);
                }
            }
            vivant[e] = false; // absorbé par l'élément `p`
        }
        for &e in &std::mem::take(&mut elements[p]) {
            membres[e] = Vec::new();
        }
        voisins[p] = Vec::new();
        vivant[p] = true;
        membres[p] = autour.clone();
        // Chaque voisin perd ce que l'élément `p` couvre, gagne `p`, et son degré est recompté.
        for &u in &autour {
            voisins[u].retain(|&w| marque[w] != tour);
            elements[u].retain(|&e| vivant[e]);
            elements[u].push(p);
            jeton += 1;
            vu[u] = jeton;
            let mut nombre = 0;
            for &w in voisins[u].iter().chain(elements[u].iter().flat_map(|&e| &membres[e])) {
                if vu[w] != jeton {
                    vu[w] = jeton;
                    nombre += 1;
                }
            }
            if nombre != degre[u] {
                file.remove(&(degre[u], u));
                file.insert((nombre, u));
                degre[u] = nombre;
            }
        }
    }
    ordre
}

/// La factorisation `Â = L Lᵀ` de la matrice mise à l'échelle : `L` par colonnes, sa diagonale à part.
struct Facteur {
    m: usize,
    diagonale: Vec<f64>,
    /// Les termes de la colonne `c` (sous la diagonale) sont aux places `debuts[c]..debuts[c + 1]`.
    debuts: Vec<usize>,
    lignes: Vec<u32>,
    valeurs: Vec<f64>,
}

/// Factorise ligne par ligne la matrice libre mise à l'échelle, ou rend `None` si un pivot n'est pas strictement
/// positif (nul, négatif ou `NaN`).
fn factoriser(k: &MatriceCreuse, plan: &Plan) -> Option<Facteur> {
    let m = plan.ordre.len();
    let mut debuts = vec![0; m + 1];
    for c in 0..m {
        debuts[c + 1] = debuts[c] + plan.termes_par_colonne[c];
    }
    let mut remplis: Vec<usize> = debuts[..m].to_vec();
    let mut lignes = vec![0_u32; debuts[m]];
    let mut valeurs = vec![0.0; debuts[m]];
    let mut diagonale = vec![0.0; m];
    let (mut marque, mut chemin) = (vec![AUCUN; m], Vec::new());
    let mut x = vec![0.0; m];
    for r in 0..m {
        for (c, v) in plan.bas(k, r) {
            x[c] = v * plan.echelle[r] * plan.echelle[c];
        }
        plan.motif_de_la_ligne(k, r, &mut marque, &mut chemin);
        chemin.sort_unstable();
        let mut pivot = 1.0; // la diagonale de la matrice mise à l'échelle
        for &c in &chemin {
            let terme = x[c] / diagonale[c];
            x[c] = 0.0;
            retrancher(&mut x, terme, &lignes[debuts[c]..remplis[c]], &valeurs[debuts[c]..remplis[c]]);
            pivot -= terme * terme;
            // `r < m <= u32::MAX` : `preparer` l'a vérifié.
            lignes[remplis[c]] = r as u32;
            valeurs[remplis[c]] = terme;
            remplis[c] += 1;
        }
        if pivot > 0.0 {
            diagonale[r] = pivot.sqrt();
        } else {
            return None; // nul, négatif ou NaN
        }
    }
    Some(Facteur { m, diagonale, debuts, lignes, valeurs })
}

/// Retranche de `x` le produit de `terme` par une colonne de `L`, terme à terme dans l'ordre rangé. Une fonction à part, et
/// jamais recopiée dans l'appelant, pour l'attente dans la page : le moteur d'Edge ne passe à la version optimisée d'une
/// fonction WebAssembly qu'à un nouvel appel (Chrome a le même, non mesuré), et la factorisation entière n'en est qu'un.
#[inline(never)]
fn retrancher(x: &mut [f64], terme: f64, lignes: &[u32], valeurs: &[f64]) {
    for (&ligne, &valeur) in lignes.iter().zip(valeurs) {
        x[ligne as usize] -= terme * valeur;
    }
}

impl Facteur {
    /// Remplace `x` par la solution `y` de `Â y = x` : une descente (`L z = x`) puis une remontée (`Lᵀ y = z`), dans
    /// l'ordre des opérations de [`crate::systeme`].
    fn resoudre_a_l_echelle(&self, x: &mut [f64]) {
        for c in 0..self.m {
            x[c] /= self.diagonale[c];
            let xc = x[c];
            for q in self.debuts[c]..self.debuts[c + 1] {
                x[self.lignes[q] as usize] -= self.valeurs[q] * xc;
            }
        }
        for r in (0..self.m).rev() {
            for q in self.debuts[r]..self.debuts[r + 1] {
                x[r] -= self.valeurs[q] * x[self.lignes[q] as usize];
            }
            x[r] /= self.diagonale[r];
        }
    }

    /// La plus petite valeur propre de `Â`, estimée par deux pas d'itération inverse, comme dans [`crate::systeme`] :
    /// `+∞` sans inconnue.
    fn plus_petit_mode(&self) -> f64 {
        if self.m == 0 {
            return f64::INFINITY;
        }
        let mut z: Vec<f64> = self.diagonale.iter().map(|&d| 1.0 / (d * d)).collect();
        let mut mode = 0.0;
        for _ in 0..2 {
            let depart = z.clone();
            self.resoudre_a_l_echelle(&mut z);
            mode = produit_scalaire(&z, &depart) / produit_scalaire(&z, &z);
        }
        mode
    }
}

/// Le produit scalaire de deux vecteurs de même longueur, sommé à partir de zéro.
fn produit_scalaire(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0, |somme, (x, y)| somme + x * y)
}
