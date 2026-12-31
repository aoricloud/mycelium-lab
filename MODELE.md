# Le modèle de l'étape 3 : la figure 3 de Meškauskas, Fricker et Moore (2004)

Ce document décrit le modèle tel que `src/voisinage.rs` l'implémente, et les nombres que
`examples/figure_3.rs` mesure. Il est écrit pour être lu sans connaître Lydite : les noms de champs du code sont
donnés à côté des symboles, et chaque valeur est reliée à sa source.

**En bref.** Une colonie 2D d'apex pousse depuis une spore ; chaque pointe lit un champ de densité et un vecteur
d'évitement produits par les hyphes déjà déposées, tourne son cap, avance d'un pas et se ramifie là où la densité
est faible. Sur les graines 1 à 30, pendant 400 pas, avec les paramètres publiés de la figure 3, la pente moyenne du
rayon sur `]200, 400]` vaut **0,927989445** (écart-type 0,045114820 ; minimum 0,827648054 ; maximum 0,999753857), le
R² moyen de l'ajustement linéaire vaut **0,998992171**, l'exposant moyen vaut **1,012551264**, et le nombre de pointes
à 400 pas vaut **192,333** en moyenne (182 à 208). La valeur publiée est **0,86** ; la pente mesurée n'est pas 0,86 :
l'écart est **+0,067989445**. La figure est donc reproduite **en esprit** (croissance linéaire, pente sous 1, exposant
proche de 1), mais **pas en valeur**.

## 1. Les deux articles de référence

| Article | Adresse bibliographique | Adresse en ligne | Ce qu'on y prend |
|---|---|---|---|
| [A] Meškauskas, Fricker et Moore (2004) | *Mycological Research* **108**(11):1241–1256 | réimpression : <https://davidmoore.org.uk/cyberweb/images_2016/Manuscripts/Meskauskas_etal_simulating_coloniesNS02.pdf> | la figure 3 et sa pente d'environ 0,86 ; la vitesse d'un apex (1), le facteur de persistance `k = 0,1`, le seuil de densité `0,06`, la constante `lc = 20`, la ramification à 40 % par itération ; aucune équation n'est prise dans [A] |
| [B] Meškauskas, McNulty et Moore (2004) | *Mycological Research* **108**:341–353 | adresse en ligne non consignée dans le dépôt | les équations **3 et 4** (champ de densité et poids des sections), l'équation **11** (vecteur d'évitement), l'équation **13** (mise à jour du cap) |

L'article [B] est le compagnon mathématique de [A]. Les numéros d'équations sont ceux cités par la feuille de route et
par la documentation de `src/voisinage.rs` ; les PDF n'ont pas été relus ligne à ligne dans cet environnement (voir
« Ce qui n'a pas été vérifié »). L'article [A] est en 3D ; c'est une de ses figures seulement qui se refait en 2D (voir
« Limites »).

La prédiction de vitesse radiale constante, utilisée comme seconde vérification, vient d'Edelstein (1982), *Journal of
Theoretical Biology* **98** ; la feuille de route cite à côté d'elle le lien <https://arxiv.org/pdf/q-bio/0402004>.

## 2. Le modèle

### 2.1 Notation

Le temps est entier : `t = 0, 1, 2, …`. À chaque pas :

- `x_i(t)` est la position de la pointe de l'apex `i` au début du pas `t` ;
- `h_i(t)` est son cap, un vecteur unitaire (`h_i(t) = (hx_i, hy_i)`, `|h_i| = 1`) ;
- `σ_i(t)` est sa section courante (voir § 2.7) ;
- `S(t)` est l'ensemble des segments d'hyphe déjà déposés avant le pas `t` ;
- pour un segment `s`, `σ(s)` est sa section, `n(σ(s))` le nombre de segments de cette section au moment de la
  lecture, `d_s(x)` la distance euclidienne du point `x` au segment fini `s`, et `q_s(x)` le point de `s` le plus
  proche de `x` ;
- `[condition]` vaut 1 si la condition est vraie, 0 sinon.

Les paramètres sont notés `pas`, `persistance` (`k`), `seuil_densite` (`D_seuil`), `probabilite_ramification` (`p`),
`lc`, `epsilon` (`ε`), `portee` et `angle_max` (`α_max`).

### 2.2 Le champ de densité (équations 3 et 4)

Chaque segment déjà déposé contribue au champ de densité lu par une pointe. Un segment d'une section de `n` segments
pèse `lc / n` ; sa contribution décroît comme `1 / (d² + ε²)` et s'annule au-delà de `portee` :

```text
D_i(t) = Σ_{s ∈ S(t), σ(s) ≠ σ_i(t)}
          [d_s(x_i(t)) ≤ portee] · (lc / n(σ(s))) · 1 / (d_s(x_i(t))² + ε²)
```

Le point important pour un biologiste : le champ est **la somme des hyphes voisines** ; chaque section y contribue
pour un poids total constant `lc`, réparti sur ses segments (`lc / n` par segment) ; il est donc plus fort dans un
réseau dense. Deux adoucissements sont ceux du code :

- `ε` (`epsilon = 1,0`) évite la divergence quand une pointe passe à distance nulle d'un segment ;
- `portee` (`60,0`) est une coupure : les segments plus loin ne comptent pas. L'article n'a pas cette coupure ; c'est
  un choix de calcul, sans effet notable sur le champ à longue distance puisque la contribution décroît en `1/d²`.

La section courante de la pointe est exclue : **une pointe ne se repousse pas elle-même**. Les internodes plus anciens
de la même hyphe, eux, sont des voisins comme les autres. `n(σ(s))` est le nombre de segments de la section au moment
de la lecture, pas au moment où le segment a été déposé : le poids d'un segment diminue à mesure que l'internode
s'allonge.

### 2.3 Le vecteur d'évitement (équation 11)

Chaque segment repousse la pointe dans la direction qui va de son point le plus proche vers la pointe, avec le même
poids de section et un noyau plus raide :

```text
E_i(t) = Σ_{s ∈ S(t), σ(s) ≠ σ_i(t)}
          [d_s(x_i(t)) ≤ portee] · (lc / n(σ(s))) · (x_i(t) − q_s(x_i(t))) / (d_s(x_i(t))² + ε²)³
```

Le poids scalaire contient déjà un facteur `1 / (d² + ε²)`, donc il décroît en `1/d⁶` à grande distance ; la norme
du vecteur, elle, décroît en `1/d⁵`, car le numérateur contient en plus `(x_i − q_s)`, de longueur `d`. Ce sont les
segments très proches qui dominent. `E_i` est un vecteur ; sa norme n'est pas utilisée telle quelle, puisque
l'équation suivante le normalise.

### 2.4 Le cap (équation 13)

Le nouveau cap mélange l'ancien cap et la direction d'évitement :

```text
h_i'(t) = ( k · h_i(t) + (1 − k) · E_i(t) / ‖E_i(t)‖ )
          / ‖ k · h_i(t) + (1 − k) · E_i(t) / ‖E_i(t)‖ ‖
```

avec `k = persistance = 0,1`. Trois cas particuliers sont traités par le code :

- si `k = 1`, l'autotropisme est supprimé et `h_i' = h_i` ;
- si `E_i = 0` (pointe isolée, aucun segment dans la portée), le cap est inchangé ;
- si la combinaison donne un vecteur nul, le cap est inchangé.

Le cap reste donc unitaire. Il n'est pas limité à un ensemble fini de directions : la combinaison et la normalisation
sont continues. Les tables de cosinus et de sinus à 360 entrées ne servent qu'à tourner un cap d'un angle entier lors
d'une ramification (§ 2.6).

### 2.5 L'avancée

Chaque apex avance de `pas` dans son nouveau cap et laisse un segment :

```text
x_i(t + 1) = x_i(t) + pas · h_i'(t)
```

Le segment va de `x_i(t)` à `x_i(t + 1)`. La longueur d'un segment vaut donc exactement `pas` (à l'arrondi près des
opérations `f64`). Avec `pas = 1,0`, une pente de rayon se lit directement en fois la vitesse d'un apex.

### 2.6 La ramification

Au début du pas, la pointe a lu sa densité `D_i(t)`. La ramification se produit si deux conditions sont réunies :

1. un tirage uniforme `U ∈ [0, 1)` est inférieur à `p = probabilite_ramification = 0,4` ;
2. `D_i(t) < D_seuil = 0,06`.

Alors :

```text
côté  ∈ {−1, +1}                       (équiprobable)
α     ∈ {0, 1, …, α_max}               (uniforme, en degrés entiers ; α_max = 180)
h_fille = R(côté · α) · h_i'(t)         (rotation du nouveau cap du parent)
x_fille(t)     = x_i(t)                 (le point de ramification est la position du parent au début du pas)
x_fille(t + 1) = x_i(t) + pas · h_fille
```

La branche naît donc **au point où le parent se trouvait au début du pas**, et elle avance dès ce pas de naissance :
elle laisse son premier segment en même temps que le parent. Elle ne peut pas se ramifier avant le pas suivant. Avec
`angle_max = 180`, l'angle est tiré uniformément entre 0 et 180 degrés, sans préférence de côté.

Détail important pour la structure : quand une ramification a lieu, **le parent et la branche commencent chacun une
section neuve** au point de ramification. Le segment que le parent vient de déposer de ce point vers l'avant est
rattaché à la nouvelle section du parent ; l'ancienne section s'arrête au point de ramification.

### 2.7 Les sections

Une **section** est un internode : la portion d'hyphe entre deux ramifications. Elle porte un numéro, et chaque
segment déposé est rattaché à la section de l'apex qui l'a déposé.

- Le poids d'un segment dans le champ est `lc / n`, où `n` est le nombre de segments de sa section au moment de la
  lecture.
- La section courante d'une pointe est exclue de son propre champ : une pointe ne voit ni le segment qu'elle vient de
  déposer, ni les autres segments du même internode.
- Les internodes plus anciens de la même hyphe (avant la dernière ramification) ne sont pas exclus : ils comptent
  comme des voisins.
- À chaque ramification, deux sections neuves apparaissent (celle de la branche et celle de la continuation du
  parent), et l'ancienne section du parent se termine au point de ramification.

### 2.8 L'ordre du pas et la mise à jour synchrone

Un pas se déroule ainsi, dans un ordre fixe :

1. **Perception.** Tous les apex présents au début du pas lisent le même état : le champ de densité et le vecteur
   d'évitement calculés sur `S(t)`, avant qu'aucun segment du pas ne soit déposé. Les caps et les densités sont
   mémorisés.
2. **Avancée.** Chaque apex du début du pas avance avec son cap mémorisé et dépose son segment.
3. **Ramifications.** Les branches éventuelles naissent au point de départ du parent ; elles avancent dans le même pas
   et déposent leur premier segment.
4. **Enregistrement.** Les ramifications, le rayon et le nombre de pointes du pas sont ajoutés aux séries.

La mise à jour est donc **synchrone** : un apex ne lit jamais l'état déjà avancé d'un autre apex du même pas. Les
tirages aléatoires, eux, sont consommés dans l'ordre fixe des identifiants des apex.

### 2.9 Le hasard et le déterminisme

Le générateur est `splitmix64`, écrit dans `src/alea.rs` ; la graine est un entier `u64`. Le même scénario et la même
graine donnent la même suite de tirages, donc le même état, sur toutes les machines. Aucune fonction de la
bibliothèque mathématique du système n'est appelée : `+`, `-`, `*`, `/` et `sqrt` suffisent, et le logarithme des
mesures est celui, écrit dans le dépôt, de `mesures::logarithme`. Les cosinus et sinus des angles de ramification
viennent des tables `croissance::COS` et `croissance::SIN` (un degré par indice).

L'empreinte de référence de la graine 7 après 150 pas est dans
`references/voisinage-graine-7.empreinte` :

```text
45186a1be013f720b5e41bd5b32df64e07fb32c531143b818a5c31519e925180
```

Détail d'implémentation sans effet sur les nombres : les segments sont rangés dans un index spatial par case de côté
`min(portee, 8)` ; une requête visite les cases autour de la pointe jusqu'à `portee + pas/2`. Cela garantit de voir
tous les segments à moins de `portee` de la pointe (le milieu d'un segment est au plus à `pas/2` de son point le plus
proche), puis la coupure exacte est appliquée. La distance utilisée est celle au segment fini (projection bornée à
`[0, 1]`), pas à la droite qui le porte.

## 3. Les paramètres et leur provenance

Les valeurs de `Parametres::figure_3()` sont les suivantes. La colonne « provenance » distingue ce qui est **publié
dans l'article**, ce qui est **choisi par nous** et ce qui serait **réglé** au sens d'un ajustement sur des données.

| Champ du code | Symbole | Valeur | Unité | Provenance | Source ou raison |
|---|---|---:|---|---|---|
| `pas` | `pas` | 1,0 | longueur / pas | publié dans l'article | vitesse d'un apex (1) [A] |
| `persistance` | `k` | 0,1 | sans dimension | publié dans l'article | facteur de persistance `k = 0,1` [A] |
| `seuil_densite` | `D_seuil` | 0,06 | densité | publié dans l'article | seuil de densité 0,06 [A] |
| `probabilite_ramification` | `p` | 0,4 | par pas | publié dans l'article | 40 % par itération [A] |
| `lc` | `lc` | 20,0 | densité · longueur² | publié dans l'article | constante d'ajustement `lc = 20` du poids d'une section [A] |
| `epsilon` | `ε` | 1,0 | longueur | choisi par nous | adoucissement du noyau, absent des valeurs publiées ; évite la divergence à distance nulle |
| `portee` | `portee` | 60,0 | longueur | choisi par nous | coupure du champ ; l'article n'a pas de coupure |
| `angle_max` | `α_max` | 180 | degré | choisi par nous | l'article ne donne pas l'angle de ramification ; 180° = tirage uniforme sans préférence |
| `nb_apex_depart` | `n_0` | 1 | nombre | choisi par nous | l'article ne donne pas le nombre d'apex au départ ; une spore |

**Aucun paramètre n'est réglé au sens d'un ajustement.** Le dépôt ne contient ni calibration sur des colonies réelles,
ni recherche de la valeur 0,86. Les valeurs non publiées sont des choix de commodité, pas des valeurs ajustées. C'est
pourquoi la pente mesurée peut différer de la valeur publiée sans que cela soit un échec de réglage.

### 3.1 Les conventions de mesure

| Convention | Valeur | Provenance |
|---|---|---|
| Spore | `(0, 0)` | choix de l'exemple ; le modèle est invariant par translation |
| Durée | 400 pas | tests d'acceptation de l'étape 3 |
| Fenêtre de la pente et de l'exposant | `]200, 400]`, soit `t = 201, …, 400` (200 points) | tests d'acceptation |
| Graines de la mesure | 1 à 30 (jeu A) | tests d'acceptation |
| Rayon | plus grande distance entre la spore et une extrémité de segment | code (`Colonie::rayon`) |
| Ajustement linéaire | moindres carrés de `r(t)` sur `t` ; pente et R² | code (`voisinage::ajuster_rayon`) |
| Exposant | moindres carrés de `ln r(t)` sur `ln t` | code (`voisinage::exposant`) |
| Nombre de pointes | nombre d'apex vivants après 400 pas | code (`Colonie::pointes`) |

## 4. Les hypothèses

Les hypothèses ci-dessous sont celles du module `voisinage` (la figure 3). Elles ne décrivent pas le modèle couplé de
l'étape 2, qui a son propre substrat.

### 4.1 Substrat riche

Le module ne lit aucun champ de nutriments, ne consomme rien et ne modélise aucune carence : le milieu est supposé
riche et homogène. La seule limite à l'extension est la répulsion des hyphes déjà déposées et la règle de
ramification. Le couplage colonie–substrat (`src/simulation.rs`, étape 2) est un autre modèle ; il ne sert pas à la
figure 3.

### 4.2 Apex immortels

Aucun apex ne meurt, ne s'anastomose et ne fusionne. Le nombre de pointes ne fait qu'augmenter : avec un seul apex au
départ, `pointes(t) = 1 + ramifications(t)`. Il n'y a ni compétition entre apex, ni arrêt de croissance, ni
dégénérescence.

### 4.3 Sections

Chaque internode entre deux ramifications est une section. Le poids d'un segment est `lc / n`, où `n` est le nombre de
segments de sa section au moment de la lecture. La section courante d'une pointe est exclue de son propre champ : une
pointe ne se repousse pas elle-même, mais les internodes plus anciens de la même hyphe sont des voisins. Une
ramification crée deux sections neuves et termine l'ancienne section du parent au point de ramification.

### 4.4 Mise à jour synchrone

Tous les apex présents au début d'un pas lisent le même état, puis avancent avec leurs caps mémorisés. Un apex ne voit
jamais les segments déposés pendant le même pas par un autre apex. Les apex nés pendant le pas avancent dans ce pas,
mais ne se ramifient qu'au pas suivant.

### 4.5 Noyau en 1/d² en 2D

Le champ de densité est une somme de noyaux isotropes `1 / (d² + ε²)` dans le plan. À grande distance, il décroît
comme `1/d²`. C'est le noyau en `1/d²` du modèle publié, conservé en 2D avec l'adoucissement `ε` et la coupure
`portee` ; ce n'est pas la solution d'une équation de diffusion 2D, et le modèle ne prétend pas en dériver. Le vecteur
d'évitement utilise le même noyau élevé au cube : son poids scalaire décroît en `1/d⁶`, mais la norme du vecteur
décroît en `1/d⁵`, car le numérateur contient en plus `(x_i − q_s)`, de longueur `d`.

### 4.6 Autres hypothèses de fait

- Le plan est infini : il n'y a ni boîte de Petri, ni bord, ni paroi dans ce module.
- Les positions sont continues ; un segment a exactement la longueur `pas`.
- Le cap est unitaire et continu ; seuls les angles de ramification sont entiers (tables à 1 degré).
- La ramification est un processus de Bernoulli par apex et par pas, indépendant entre apex, conditionné par la
  densité et par le tirage.
- Le côté de la branche est équiprobable ; l'angle est uniforme dans `0 … angle_max`.
- Le hasard est entièrement déterministe à graine fixée (`splitmix64`).

## 5. Le rayon, la fenêtre et les statistiques

### 5.1 Définition du rayon

Le rayon `r(t)` est la **plus grande distance entre la spore et une extrémité de segment** parmi tous les segments
déposés jusqu'au pas `t` inclus. Ce n'est pas la distance maximale des pointes vivantes, ni le rayon du plus petit
cercle contenant la colonie : c'est un maximum courant sur les extrémités déjà atteintes. Il est donc monotone (il ne
peut pas diminuer) et vaut 0 au temps 0. Avec la spore en `(0, 0)` :

```text
r(t) = max_{s déposé au plus tard au pas t} ‖ (x1_s, y1_s) − (0, 0) ‖
```

où `(x1_s, y1_s)` est l'extrémité d'arrivée du segment `s`.

### 5.2 La fenêtre de mesure

La fenêtre est `]200, 400]` : elle exclut le pas 200 et inclut le pas 400, soit les temps `t = 201, 202, …, 400`
(200 points). Les 200 premiers pas sont donc exclus : c'est une convention des tests d'acceptation, destinée à laisser
la colonie établir sa structure et à mesurer la croissance tardive. La fenêtre n'est pas donnée par l'article.

Sur ces points, on ajuste une droite `r(t) = a · t + b` par moindres carrés. La **pente** `a` est en unités de
longueur par pas ; avec `pas = 1,0`, elle s'interprète directement comme un multiple de la vitesse d'un apex. Le
**R²** est `1 − SCR / SCT`, où `SCR` est la somme des carrés des résidus et `SCT` la somme des carrés des écarts à la
moyenne de `r`.

### 5.3 L'exposant

L'exposant `β` est la pente de la régression de `ln r(t)` sur `ln t`, sur la même fenêtre `]200, 400]`. Il mesure la
forme de la croissance : `β = 1` pour une droite passant par l'origine, `β = 2` pour une croissance en surface
(`r ~ t²`). Le logarithme est celui du dépôt (`mesures::logarithme`), pour que le résultat soit identique sur toutes
les machines.

## 6. Les résultats mesurés

`cargo run --example figure_3` joue les graines 1 à 30, depuis `(0, 0)`, avec `Parametres::figure_3()`, pendant
400 pas. Voici sa sortie, recopiée telle quelle (point décimal, neuf décimales pour les pentes, R² et exposants).

| Graine | Pente du rayon | R² linéaire | Exposant | Pointes à 400 pas |
|---:|---:|---:|---:|---:|
| 1 | 0.941144792 | 0.999323335 | 1.041858772 | 183 |
| 2 | 0.954531480 | 0.999502612 | 1.028748719 | 191 |
| 3 | 0.961668681 | 0.999716165 | 1.049207513 | 196 |
| 4 | 0.870327035 | 0.999331120 | 0.969814801 | 188 |
| 5 | 0.909077082 | 0.997833983 | 0.976529219 | 192 |
| 6 | 0.827648054 | 0.997561752 | 0.912889002 | 188 |
| 7 | 0.995512188 | 0.999999234 | 1.056942282 | 198 |
| 8 | 0.922380028 | 0.996733357 | 1.004922763 | 191 |
| 9 | 0.904093645 | 0.999065589 | 0.999735029 | 188 |
| 10 | 0.932534508 | 0.998913341 | 1.022403102 | 188 |
| 11 | 0.956515190 | 0.999551667 | 1.073423505 | 208 |
| 12 | 0.911407157 | 0.999648949 | 0.988863849 | 194 |
| 13 | 0.932957708 | 0.998477613 | 1.040785544 | 204 |
| 14 | 0.858502269 | 0.999078815 | 0.944759668 | 199 |
| 15 | 0.873955987 | 0.997199919 | 0.939246290 | 191 |
| 16 | 0.876303181 | 0.999117387 | 1.001608091 | 198 |
| 17 | 0.903606018 | 0.999235551 | 0.981388807 | 194 |
| 18 | 0.951403256 | 0.998432395 | 1.042892896 | 193 |
| 19 | 0.977800103 | 0.999980873 | 1.045688145 | 201 |
| 20 | 0.933625945 | 0.998755962 | 1.037865917 | 196 |
| 21 | 0.954182756 | 0.999837100 | 1.054398680 | 195 |
| 22 | 0.994888339 | 0.999999020 | 1.063646975 | 183 |
| 23 | 0.894556532 | 0.999222502 | 0.991456801 | 191 |
| 24 | 0.898512128 | 0.998932450 | 0.969054182 | 185 |
| 25 | 0.974471241 | 0.999459423 | 1.075694179 | 194 |
| 26 | 0.999012156 | 0.999999964 | 1.057056506 | 182 |
| 27 | 0.876974668 | 0.997686799 | 0.969976657 | 196 |
| 28 | 0.963680448 | 0.998483604 | 1.063925656 | 184 |
| 29 | 0.999753857 | 0.999999998 | 1.006011170 | 184 |
| 30 | 0.888656919 | 0.998684654 | 0.965743210 | 195 |

Statistiques du jeu :

| Grandeur | Valeur |
|---|---:|
| Pente moyenne | 0.927989445 |
| Écart-type (population) de la pente | 0.045114820 |
| Pente minimale | 0.827648054 |
| Pente maximale | 0.999753857 |
| R² moyen de l'ajustement linéaire | 0.998992171 |
| Exposant moyen | 1.012551264 |
| Pointes à 400 pas : moyenne | 192.333 |
| Pointes à 400 pas : minimum | 182 |
| Pointes à 400 pas : maximum | 208 |

Toutes les graines ont une pente strictement inférieure à 1 et un R² supérieur à 0,995 ; tous les exposants sont
dans `[0,85 ; 1,15]`.

## 7. La figure est-elle reproduite ?

### 7.1 En esprit : oui

- **Croissance linéaire.** Le R² moyen de l'ajustement linéaire vaut 0,998992171 ; le plus faible d'une graine vaut
  0,996733357 (graine 8). C'est au-dessus du seuil de 0,995 de la feuille de route.
- **Pente sous 1.** La pente moyenne vaut 0,927989445, et la plus grande pente d'une graine vaut 0,999753857 : aucune
  colonie ne dépasse la vitesse de ses apex.
- **Pente dans l'intervalle cible.** La moyenne est dans `[0,80 ; 0,97]`.
- **Exposant proche de 1.** L'exposant moyen vaut 1,012551264 ; les valeurs par graine vont de 0,912889002 à
  1,075694179.
- **Pas de croissance exponentielle.** Les tests d'acceptation vérifient que la pente de `ln(pointes)` sur `]300, 400]`
  est au plus 0,85 fois celle sur `]200, 300]` ; le nombre de pointes à 400 pas reste de l'ordre de 200, pas
  exponentiel.

### 7.2 En valeur : non

La valeur publiée est **0,86** (« the slope of the line in both cases in Fig. 3 is about 0.86 »). La pente moyenne
mesurée sur les 30 graines est **0,927989445**, et l'écart à la valeur publiée est **+0,067989445**. Ce n'est pas
0,86 : la figure n'est pas reproduite en valeur. Aucune graine ne donne exactement 0,86 ; la plus proche est la graine
14, avec 0,858502269 (soit −0,001497731 par rapport à 0,86), et la graine 4 donne 0,870327035 (+0,010327035).

Le commentaire de `tests/etape_3_figure.rs` cite 0,915 pour un prototype ; ce n'est pas la mesure du code actuel. Les
nombres de ce document sont ceux de `examples/figure_3.rs` sur le code commité.

## 8. Les seuils des tests et d'où ils viennent

Les seuils numériques sont, sauf mention contraire, des choix de la vague qui a écrit les tests d'acceptation avant le
code. Ils ne sont pas des valeurs publiées et ils ne sont pas ajustés sur la figure. La feuille de route fixe la
cible de la figure 3 : croissance linéaire (R² ≥ 0,995), pente moyenne sous 1 et dans `[0,80 ; 0,97]` ; la valeur
publiée 0,86 est dans l'intervalle mais n'est pas la cible.

### 8.1 `tests/etape_3_figure.rs`

| Critère | Seuil | Origine |
|---|---|---|
| R² de l'ajustement linéaire, par graine | ≥ 0,995 | feuille de route (cible) |
| Pente du rayon, par graine | 0,80 à 1,00 | feuille de route (pente sous 1) et marge du test |
| Pente moyenne du jeu | 0,80 à 0,97 | feuille de route |
| Exposant, par graine | 0,85 à 1,15 | test d'acceptation (tolérance autour de 1) |
| R² linéaire moyen − R² logarithmique moyen | ≥ 0,004 | test d'acceptation (le linéaire doit mieux ajuster qu'une exponentielle, `ln r` ajusté sur `t`) |
| Écart des pentes moyennes entre les jeux A et B | ≤ 0,03 | test d'acceptation (indépendance à la graine) |
| Écart-type des pentes | ≤ 0,06 | test d'acceptation |
| Étendue des pentes (max − min) | ≤ 0,25 | test d'acceptation |
| Rayon au temps `t` | ≤ `pas · t` | conséquence géométrique : un apex avance d'au plus `pas` par pas |

### 8.2 `tests/etape_3_edelstein.rs`

Ces tests vérifient la prédiction d'Edelstein (1982) : la vitesse radiale d'une colonie est constante. Les tolérances
sont des choix de la vague de tests.

| Critère | Seuil | Origine |
|---|---|---|
| Rapport max/min des pentes moyennes sur `]100, 200]`, `]200, 300]`, `]300, 400]` | ≤ 1,06 | vitesse radiale constante (Edelstein 1982) ; tolérance du test |
| Coefficient de variation des 16 vitesses glissantes (fenêtres de 50 pas, pas de 10, sur `]200, 400]`) | ≤ 0,15 | même prédiction ; tolérance du test |
| Rapport de la moyenne de la seconde moitié à celle de la première moitié des vitesses glissantes | 0,95 à 1,08 | même prédiction ; tolérance du test |
| Exposant moyen du rayon sur `]200, 400]` | 0,95 à 1,05 | même prédiction ; tolérance du test |
| Pente de `ln(pointes)` sur `]300, 400]` | ≤ 0,85 × la pente sur `]200, 300]` | test d'acceptation : pas de croissance exponentielle |

### 8.3 `tests/etape_3_sanity.rs`

| Critère | Seuil | Origine |
|---|---|---|
| Pente du rayon sans autotropisme (`persistance = 1`), par graine | ≥ 0,999 | attendu exact : les apex vont tout droit |
| Moyenne sans autotropisme − moyenne du modèle de base | ≥ 0,05 | test d'acceptation |
| Pointes à 24 pas sans limite de densité (`seuil_densite = ∞`) | ≥ 100 | test d'acceptation ; observé jusqu'à 8 613 pointes |
| Pente de `ln(pointes)` sur `t = 6 … 24` sans limite | ≥ 0,25 | test d'acceptation |
| Pointes à 24 pas du modèle de base | ≤ 10 | test d'acceptation |
| Pente de `ln(pointes)` sur `t = 6 … 24` du modèle de base | ≤ 0,10 | test d'acceptation |
| Densité à chaque ramification du modèle de base | < 0,06 | définition du seuil de densité |
| Densité maximale à une ramification sans limite | > 100 | test d'acceptation |

### 8.4 `tests/etape_3_coherence.rs` et `tests/etape_3_determinisme.rs`

| Critère | Seuil | Origine |
|---|---|---|
| Pointes à 400 pas, graines 1 à 10 | 150 à 260 | test d'acceptation ; observé 181 à 213 dans le commentaire |
| Exposant `β` de `pointes(t) ~ t^β`, `t = 201 … 400` | 1,6 à 2,2 | test d'acceptation ; observé 1,91 |
| Contrats de panique (`depuis_spore`, mesures) | exacts | documentation des fonctions |
| Même graine, mêmes octets et même empreinte | exact | règles du dépôt |
| `avancer_n(n)` = `n` appels à `avancer` | exact | règles du dépôt |
| Empreinte de référence de la graine 7 à 150 pas | exacte | `references/voisinage-graine-7.empreinte` |

## 9. Les limites

### 9.1 2D contre 3D

Le modèle publié est **en 3D**. Ses colonies « de boîte de Petri » sont une couche mince de 3D (quatre unités
d'épaisseur) maintenue par un tropisme horizontal (constante 0,002), pas un vrai 2D. Ce dépôt simule un plan 2D : les
positions, les distances et les noyaux sont dans le plan. La géométrie, la normalisation du champ et les valeurs absolues de densité
ne sont donc pas celles de l'article. Seule la figure 3 est visée en 2D ; les figures 6 et 7, qui dépendent du passage
du 3D au plat, ne sont pas reproduites. Le présent document ne prétend pas que le modèle 2D soit une réduction exacte
du modèle 3D.

### 9.2 Ce que la figure 3 publiée ne donne pas

L'article n'a aucun tableau, et la plupart de ses figures sont des images. La figure 3 donne une droite dont la pente
est « about 0.86 », mais elle ne donne pas :

- les valeurs numériques du rayon, pas à pas, ni les points de la courbe ;
- le nombre de colonies ou de graines simulées, ni la dispersion autour de la droite ;
- la définition exacte du rayon et la fenêtre d'ajustement utilisée pour obtenir 0,86 ;
- les conditions des « deux cas » de la figure 3 (le dépôt n'en identifie pas les paramètres) ;
- l'angle de ramification et le nombre d'apex au départ, qui manquent aussi dans l'article ;
- une coupure du noyau : l'article n'en a pas, alors que le code utilise `portee = 60`.

On ne peut donc pas comparer point par point la courbe publiée et la nôtre, ni calculer un résidu sur les données
d'origine. On compare une statistique (pente, R², exposant) à une valeur annoncée, ce qui est plus faible qu'une
superposition de courbes. C'est pourquoi le document dit « reproduite en esprit, pas en valeur ».

### 9.3 La dérive de la pente au-delà de la durée mesurée

La mesure s'arrête à 400 pas. À l'intérieur de la fenêtre, les tests d'Edelstein bornent la dérive : le rapport entre
les pentes moyennes des fenêtres `]100, 200]`, `]200, 300]` et `]300, 400]` doit rester au plus 1,06. Mais **rien
n'est mesuré après 400 pas**. Le modèle n'affirme donc pas que la vitesse radiale reste constante indéfiniment : à
mesure que la colonie s'épaissit et que les sections s'allongent, la densité et les poids `lc / n` évoluent, et la
pente pourrait dériver. Aucune extrapolation au-delà de la durée mesurée n'est faite, et aucune affirmation de régime
asymptotique n'est avancée.

### 9.4 Autres limites

- Le module n'a **ni substrat, ni carence, ni anastomose, ni mort d'apex, ni bord de boîte**. Ce sont des hypothèses
  du modèle de la figure 3, pas des oublis : le modèle couplé de l'étape 2 est distinct.
- Le plan est infini ; une colonie qui pousserait longtemps sortirait de toute boîte de Petri réelle sans rencontrer
  de paroi.
- La ramification est un processus de Bernoulli par pas ; elle ne modélise pas de mécanisme biochimique explicite.
- Le modèle ne représente pas la largeur des hyphes, ni leur diamètre, ni la fusion, ni la translocation.
- Les paramètres non publiés (`epsilon`, `portee`, `angle_max`, `nb_apex_depart`) sont des choix ; une autre valeur
  changerait les nombres, même si les tests qualitatifs resteraient sans doute satisfaits.
- La pente de 0,86 est une valeur annoncée pour la figure 3 de l'article, pas une mesure de colonies réelles ; le
  dépôt ne contient aucune calibration sur des données biologiques.

## 10. Ce qui n'a pas été vérifié

- **Les PDF des deux articles n'ont pas été relus ligne à ligne** dans cet environnement (pas d'accès réseau). Les
  numéros d'équations (3, 4, 11, 13) viennent de la feuille de route et de la documentation du module ; les formes
  exactes des équations publiées n'ont pas été confrontées au texte.
- **La courbe publiée de la figure 3 n'a pas été numérisée** : on ne vérifie pas les résidus par rapport à ses points,
  seulement la pente annoncée et la linéarité.
- **La 3D n'a pas été simulée** : le modèle 2D n'est pas comparé à une version 3D du même code, et les figures 6 et 7
  de l'article ne sont pas reproduites.
- **La dérive de la pente après 400 pas n'a pas été mesurée** ; aucune durée plus longue n'a été testée.
- **La décomposition du déficit de pente** (pourquoi la pente vaut environ 0,93 au lieu de 1) n'a pas été mesurée :
  on ne quantifie pas séparément la composante radiale moyenne des caps, l'effet des sections et l'effet de la
  ramification.
- **La sensibilité aux paramètres non publiés** n'a été testée que qualitativement (les tests font varier `lc`,
  `epsilon` et `portee` à l'extrême) ; il n'y a pas de balayage systématique ni d'intervalle de confiance sur la
  pente moyenne.
- **Les 30 graines de l'exemple ne donnent pas un intervalle de confiance** : l'écart-type et le minimum/maximum sont
  descriptifs. Les tests d'acceptation utilisent aussi un second jeu (graines 1001 à 1030) pour vérifier
  l'indépendance à la graine, mais l'exemple ne mesure que le jeu A.
- **Aucune comparaison à des colonies réelles** n'est faite dans ce module ; les mesures de vraies colonies (par
  exemple la dimension fractale d'*Ashbya gossypii*) sont des garde-fous d'autres étapes, pas une validation de la
  figure 3.
- **Le lien entre la valeur publiée 0,86 et les paramètres publiés** n'est pas établi : on ne sait pas si l'article a
  utilisé exactement ces valeurs, ni sur quelle fenêtre il a ajusté sa droite.
- **Le comportement sur d'autres plateformes** n'a pas été observé ici : la preuve locale a été jouée sous Linux ; la
  CI du dépôt rejoue Linux et Windows, mais ce document ne rapporte que les nombres de l'exécution locale.

## 11. Reproduire

```sh
cargo run --example figure_3
```

La sortie de cette commande est celle du § 6. Les tests d'acceptation de l'étape 3 s'exécutent avec la fonctionnalité
`etape-3` :

```sh
cargo test --features etape-3
```

# Le chimiotropisme (étape 6)

Ce modèle appartient au couplage (`simulation::Simulation`, celui de la vitrine), pas au modèle de la figure 3 décrit plus
haut. Il ajoute une seule chose à une pointe : se pencher vers le côté où il y a plus de nutriments.

## Ce que fait le code

À chaque pas, juste après sa marche au hasard, une pointe lit le gradient du substrat dans la case où elle se trouve
(`Substrat::gradient` : des différences centrées ; un voisin hors de la grille ou bloqué est remplacé par la case
elle-même, comme dans la diffusion) et tourne de

`force · s · sin(angle du gradient − direction de la pointe)` degrés, avec `s = n / (n + G₀)`,

où `n` est la norme du gradient et `G₀ = 0,01` la constante de saturation : un gradient très faible tourne peu, un
gradient très fort tourne au plus de `force` degrés, à angle droit. La direction est un entier (un degré par indice de
table) : le virage réel est donc arrondi **au sort**, sa partie entière plus un degré avec la probabilité de sa partie
fractionnaire, de sorte qu'en moyenne le virage appliqué est exactement le virage réel. Le scénario règle la force par la
ligne `chimiotropisme <force>`, dans l'intervalle `[0 ; 45]`. À force nulle (le défaut), ou dans un gradient nul, la pointe
ne tire aucun nombre de plus : l'état est celui d'avant, octet pour octet, et `references/couplage-graine-1.empreinte` ne
change pas. Avec une force non nulle, l'écriture canonique de l'état se termine par la force (voir la documentation de
`Simulation::ecrire_canonique`).

## La référence, et ce qu'elle ne donne pas

Les références sont D. Turrà, M. El Ghalid, F. Rossi et A. Di Pietro, *Nature* 527:521–524 (2015) (le chimiotropisme de
*Fusarium oxysporum* vers des signaux de la plante hôte), et S. Hopkins et G. P. Boswell, *Fungal Ecology* 5:124–136
(2012) (un modèle de saut de vitesse de la réponse du mycélium à une répartition inégale des nutriments). **Nous n'avons
pu lire que les résumés de ces deux articles** : leurs méthodes, leurs figures et leurs équations ne sont pas lues, et
aucun test n'exige une valeur publiée. C'est donc une reproduction en esprit du chimiotropisme : la forme du virage
(`force · s · sin`), la constante `G₀ = 0,01`, la borne de 45° et l'arrondi tiré au sort sont des choix de modélisation,
ni calibrés ni tirés de ces articles.

## Ce que les tests vérifient

- À force nulle, le moteur de la V0 est inchangé bit à bit (les empreintes d'avant ne bougent pas).
- Pour une pointe seule, immobile, dans un gradient constant, l'orientation moyenne à l'équilibre est une valeur calculée
  exactement, hors du code testé (`tests/etape_6/chaine-t1-exact.py`, que le juge a recalculée par une autre méthode : mêmes
  huit chiffres). Pour une amplitude de marche de 20 et `p = force · s` : 0,2016 pour `p = 0,5`, 0,3814 pour 1, 0,6357 pour 2
  et 0,8410 pour 4.
- Plus la force est grande, plus la part de la colonie tournée vers la tache est grande (moyenne sur 100 graines, avec une
  marge mesurée).
- Les 63 tests ont été jugés avant d'être gelés : 113 fautes volontaires sur 120 sont tuées, les 7 autres n'ont aucun
  effet observable.

## Pourquoi la force est bornée à 45

L'orientation moyenne ne croît pas sans fin avec la force. À une amplitude de 20, elle vaut 0,9988 pour `p = 45`, 0,8905
pour `p = 120` et −0,216 pour `p = 360` : au-delà de `p` ≈ 57 (où `p · sin 1° = 1`), la pointe à un degré du gradient le
dépasse, et finit par le fuir. La borne de 45 garde « plus de force, plus d'orientation » vraie pour toutes les
amplitudes calculées (de 1 à 359).

## Ce qu'on voit

Sur le scénario `scenarios/chimiotropisme-sans.txt` (la spore en `(20, 60)`, une tache en `(42, 40)`, 100 pas), la part de
la biomasse qui finit à moins de 12 cases du centre de la tache, moyenne de 40 graines (`cargo run --release --example
mesure_chimiotropisme` refait ce tableau) :

| Force | Biomasse moyenne | Près de la tache | Colonies qui la touchent |
|---|---|---|---|
| 0 | 829,5 | 4,5 % | 19 sur 40 |
| 2 | 1 104,3 | 6,5 % | 23 sur 40 |
| 5 | 959,2 | 10,7 % | 24 sur 40 |
| 10 | 833,8 | 16,7 % | 24 sur 40 |
| 20 | 661,3 | 22,3 % | 25 sur 40 |
| 45 | 546,0 | 19,1 % | 26 sur 40 |

Les colonies de ce modèle varient beaucoup d'une graine à l'autre (certaines s'arrêtent très tôt) : une seule graine ne
prouve rien, la moyenne oui. Les aperçus `apercus/etape-6-chimiotropisme.png` et `apercus/etape-6-sans-chimiotropisme.png`
montrent la graine 7, choisie parmi les 40 parce que les deux colonies y ont à peu près la même taille et que la
différence s'y voit.

## Les limites

- Un virage borné à `force` degrés par pas, sans mémoire, fait tourner la pointe en spirale autour d'un maximum du champ au
  lieu de s'y arrêter : on le voit sur l'aperçu, où les hyphes s'enroulent autour de la tache. Nous ne prétendons pas que de
  vraies hyphes s'enroulent ainsi.
- Le gradient est lu dans la case de la pointe : une tache plus loin que la portée de la diffusion (de l'ordre de six
  cases pour la diffusion de ce scénario après 100 pas, d'après un calcul grossier) ne se sent presque pas.
- Le gradient lu est celui du champ entier, consommation de la colonie comprise : à force positive, une pointe se penche
  aussi vers les cases voisines que la colonie n'a pas encore épuisées, pas seulement vers les taches.
- Le tout est en 2D, sans obstacle autre que les cases bloquées du terrain ; le thigmotropisme est décrit dans la section suivante.
- Non vérifié : les méthodes, figures et valeurs des deux articles ; l'écriture canonique sur une machine gros-boutiste.

# Les obstacles et le thigmotropisme (étape 7)

Comme le chimiotropisme, ce modèle appartient au couplage (`simulation::Simulation`, celui de la vitrine), pas au modèle de
la figure 3. Il ajoute deux choses : **un obstacle n'est jamais touché**, et ce qu'une pointe fait quand son pas la mènerait
dedans (le thigmotropisme : *thigmo* vient du toucher).

## Ce que fait le code

**La règle du plancher.** Chaque point `(x, y)` du plan est dans la case `(⌊x⌋, ⌊y⌋)`, et un segment est *libre* si aucun de
ses points, extrémités comprises, n'est dans une case bloquée (`Substrat::segment_libre`). Cette règle vaut toujours, même
sans thigmotropisme. Si le segment qu'une pointe poserait n'est pas libre, c'est un **contact**.

**À `thigmotropisme 0` (le défaut)**, une pointe qui touche reste où elle est, avec sa nouvelle direction (comme le cas
« apex bloqué » de la V0), sans laisser de segment ni consommer, et retente au pas suivant.

**À `thigmotropisme a > 0`** (`a` en degrés, dans `[0 ; 90]`), on regarde la face touchée (`Substrat::face_de_contact` : la
ligne de la grille franchie pour entrer dans la première case bloquée) et l'angle de contact `α` entre la direction de la
pointe et cette face (0 pour le parallèle, 90 pour la perpendiculaire ; des entiers, aucune trigonométrie) :

- `α < a` : la pointe **longe** l'obstacle. Elle prend celle des deux directions parallèles à la face qui dévie le moins de la
  sienne (`g`), garde en mémoire son cap d'avant (`cap`) et `g`, et refait son pas dans la direction `g`. À chaque pas
  suivant, elle tire un écart `δ` entre -20 et 20 degrés ; si un pas plein dans la direction `cap` est libre (le bout du mur
  est passé) et si son pas réel dans la direction `cap + δ` l'est aussi, elle **retrouve son cap** (`cap + δ`) et la mémoire
  s'efface ; sinon elle continue de longer. Une pointe qui longe n'est pas soumise au chimiotropisme.
- `α ≥ a` : la pointe **s'arrête et se ramifie**. Elle devient inactive et, dans chacune des deux directions parallèles à la
  face (la plus petite d'abord) où un pas plein est libre, une pointe neuve naît à sa position, **sans mémoire**. Chaque
  naissance compte comme une ramification. Dans un coin concave, la direction tournée vers le mur voisin n'a pas la place :
  la pointe n'y naît pas.
- Au bord de la boîte, une pointe qui ne peut plus avancer reste où elle est et perd sa mémoire.

Une anastomose ne se fait pas à travers un obstacle : un candidat que sépare un obstacle est écarté et la recherche continue.
Le scénario règle l'angle par la ligne `thigmotropisme <angle>`. Avec obstacles et `thigmotropisme 0`, l'état change par
rapport à T0 dès qu'une pointe touche un mur (les obstacles sont durs) ; sans contact, ou sans obstacle, il est celui
d'avant, octet pour octet. Avec un angle non nul, l'écriture canonique de l'état se termine par l'angle puis, pour chaque
pointe, la mémoire qu'elle porte (voir `Simulation::ecrire_canonique`).

## La référence, et ce qu'elle ne donne pas

La référence est M. Held, O. Kašpar, C. Edwards et D. V. Nicolau, « Intracellular mechanisms of fungal space searching in
microenvironments », *PNAS* 116(27):13543–13552 (2019), *Neurospora crassa* dans des structures microfluidiques. **Elle a été
lue en entier (texte complet) par le juge des tests**, pas seulement le résumé. Ce que l'article donne, et ce que le code en
reprend :

| Ce que dit l'article | Dans le code |
|---|---|
| Une hyphe qui touche un obstacle sous moins de 35° de sa surface la longe (« nestling », 26 hyphes imagées), « dans la direction de moindre déviation ». | Le seuil `thigmotropisme 35` ; la direction de glissement `g` est la parallèle la plus proche. |
| Au-delà, sa pointe se divise (« hit & split », 37 événements imagés), en T, les deux branches partant en sens opposés le long de l'obstacle ; **la mémoire de direction est perdue**. | L'arrêt, et deux pointes nées sans mémoire dans les deux sens parallèles à la face. |
| Après le bout de l'obstacle, l'hyphe retrouve son cap sur une distance d'environ un diamètre (7 µm), à environ 20° près. | Le retour au cap au plus un pas après le bout du mur, à ±20° ; le « 20° » est cité par l'article d'après les travaux antérieurs du groupe, il n'y est pas mesuré. |
| Quand la place manque (un coin, un obstacle court), une seule branche se forme. | Une pointe ne naît que si un pas plein dans sa direction est libre. |

**Ce que l'article ne donne pas, et que nous avons choisi** : un seuil net à 35° (les 37 collisions imagées sont presque
perpendiculaires : entre 35° et près de 80°, rien n'est montré) ; un glissement exactement selon un axe de la grille, à
la distance du contact ; la loi uniforme de l'écart `δ` ; un arrêt instantané (dans l'article : environ deux minutes) ; le
retour décidé par une sonde. Le 35° est un paramètre repris de la mesure, pas un résultat du modèle. Les « environ 45° » de
l'article sont l'angle des ramifications latérales en milieu ouvert, non du hit & split : ils ne sont pas dans le code.
Les travaux antérieurs que l'article cite (canaux étroits : extension jusqu'à dix fois plus lente, ramifications cinq à
dix fois plus rapprochées) n'ont pas été lus.

## Ce que les tests vérifient

- La règle du plancher et la face d'un contact, **exactement** : 80 000 segments comparés à un oracle écrit dans les tests
  (des fractions d'entiers, sans arrondi), coins et lignes de la grille compris.
- Les trois fonctions pures (`angle_de_contact`, `direction_de_glissement`, `branches_de_contact`) sur les 360 directions et
  les deux faces ; le seuil (`α < a` longe, `α ≥ a` s'arrête) pour sept angles ; le retour au cap (au plus 20°, au plus un
  pas après le bout du mur) ; le bord de la boîte ; le coin concave ; les pas autres que 1.
- **L'état complet, octet pour octet**, de 324 colonies à marche au hasard, suivies pas à pas par un modèle de référence
  écrit à part dans les tests.
- Jamais un segment dans un obstacle, sur 312 colonies, huit dispositifs, quatre angles et trois pas.
- L'anastomose qui ne traverse pas un mur (un dispositif déterministe, et son témoin sans mur) ; les refus d'angle ;
  l'écriture canonique ; la lecture du scénario ; le binaire ; et, sans obstacle ou sans contact, **l'état d'avant, à
  l'octet**.
- En moyenne sur 120 graines du scénario `scenarios/mur.txt`, avec une marge d'au moins cinq écarts-types sur d'autres jeux
  de graines : à 35° la colonie épouse le mur (au moins 3 points de biomasse collée de plus qu'à angle nul) et s'y ramifie
  (au moins 1,3 fois plus de ramifications) ; à 90° elle le contourne (au moins 2 points de biomasse de plus au-delà).
- Les 66 tests ont été jugés avant d'être gelés : 112 fautes volontaires sur 117 sont tuées, les 5 autres n'ont aucun effet
  observable.

## Ce qu'on voit

Sur `scenarios/mur.txt` (une spore en `(20, 50)`, un mur de 4 colonnes sur 61 lignes devant elle, 120 pas), moyenne de 40
graines (`cargo run --release --example mesure_thigmotropisme` refait ce tableau) :

| Angle critique | Biomasse moyenne | Au-delà du mur | Part au-delà | Part collée au mur | Ramifications |
|---|---|---|---|---|---|
| 0 | 738,8 | 140,7 | 19,0 % | 3,5 % | 39,6 |
| 15 | 1 797,8 | 359,9 | 20,0 % | 11,8 % | 138,8 |
| 35 | 1 327,4 | 326,3 | 24,6 % | 11,1 % | 81,3 |
| 60 | 1 410,1 | 416,7 | 29,5 % | 10,6 % | 80,8 |
| 90 | 1 271,5 | 443,3 | 34,9 % | 9,9 % | 69,7 |

À 35°, la colonie **épouse le mur et s'y ramifie** : elle est environ deux fois plus grosse qu'à angle nul, et en passe environ
deux fois plus de biomasse de l'autre côté. Mais la **part** de sa biomasse au-delà du mur n'augmente presque pas (24,6 %
contre 19,0 % sur ces 40 graines ; de 3 points en moyenne sur d'autres jeux de graines) : « elle le contourne » n'est vrai
qu'aux grands angles, où presque tout est longé. À angle nul, une pointe qui touche le mur y reste collée sans laisser
de segment, jusqu'à ce que sa marche au hasard l'en détourne. Les colonies varient beaucoup d'une graine à l'autre (certaines
ne touchent jamais le mur) : une seule graine ne prouve rien, la moyenne oui. Les aperçus `apercus/etape-7-mur.png` et
`apercus/etape-7-sans-thigmotropisme.png` montrent la graine 31 : à 35°, les hyphes s'accumulent le long du mur et s'y
ramifient ; à angle nul, quelques-unes seulement l'effleurent.

## Les limites

- Un seul angle critique, net, pour une grille aux murs droits ; l'article n'image le comportement entre 35° et la
  perpendiculaire que près de la perpendiculaire.
- Le glissement est axial, à la distance du premier contact (moins d'un pas) : la pointe n'est pas avancée jusqu'à la face.
- L'arrêt est instantané, la ramification d'un coin ou d'un obstacle court ne se fait que si la place d'un pas existe ; pas
  de ralentissement en canal étroit, pas de ramification vers une ouverture latérale : non modélisés.
- La mémoire est un cap retrouvé à ±20° (loi uniforme choisie), au plus un pas après le bout du mur ; elle s'efface à chaque
  retour et au bord de la boîte. L'article dit que la précision du retour ne se dégrade pas sur des virages successifs : ici
  les écarts `δ` s'ajoutent d'un contact à l'autre.
- L'échelle (une case, un pas) n'est pas calibrée sur le diamètre d'une hyphe (environ 7 µm).
- Le passage exact par un coin suit la règle du plancher, sans signification physique (la mesure en est nulle).
- Non testé directement : qu'un candidat d'anastomose écarté laisse chercher un autre plus loin (le dispositif de test ne le
  distingue pas de « pas d'anastomose à ce pas »), le comportement à un ULP près d'une ligne de la grille quand les
  coordonnées ne sont pas des flottants exacts, et le contact avec un substrat qui diffuse ou s'épuise comparé à l'octet à un
  modèle (couvert par des propriétés générales et des moyennes).
- Non vérifié : les travaux antérieurs que cite l'article (canaux étroits, mémoire à 20°) ; l'écriture canonique sur une
  machine gros-boutiste.

# La pièce que la colonie remplit (étape 9, M0)

Cette étape **mesure** : elle ne change rien à la simulation (`piece::mesurer` prend `&Simulation`), et les empreintes de la
V0 et de T0 à T4 restent celles du dépôt, à l'octet. Elle ne parle ni de raideur ni de résistance : le banc ne prédit pas la
résistance d'un vrai matériau. Ce sont des définitions et des invariants exacts, sans article de référence ; aucun chiffre de
l'étude du matériau marqué « à vérifier » n'y est employé.

## Ce que fait le code

**La carte de densité** (`piece::carte_de_densite`). Pour chaque case, la longueur d'hyphe qu'elle contient. Chaque segment de
la colonie est coupé aux lignes de la grille qu'il franchit ; chaque morceau appartient à la case qui contient son milieu
(règle du plancher, comme T2) et lui apporte sa longueur. Un segment qui longe le bord haut ou droit de la boîte compte dans la
dernière ligne ou colonne. Un passage exact par un coin laisse zéro aux cases qui ne font que toucher le coin. La somme des
cases est la somme des longueurs des segments, c'est-à-dire la biomasse, à l'arrondi près.

**Un seuil de densité.** Une case est *occupée* à un seuil `s ≥ 0` si sa densité est strictement supérieure à `s`. Au seuil
nul, toute case où passe de l'hyphe est occupée ; or une colonie part d'une seule spore et ses segments se suivent : ses cases
occupées sont d'un seul tenant. Le seuil donne un sens aux mesures qui suivent : à une longueur d'hyphe par case (seuil 1), les
colonies de la vitrine se découpent en plusieurs morceaux.

**Les morceaux et la traversée.** Deux cases occupées sont voisines si elles se touchent par un côté ou un coin (huit
voisins) : un hyphe qui passe exactement par un coin de case ne laisse que des cases en diagonale, qui font un seul morceau.
`piece::morceaux` rend la taille de chaque morceau ; `piece::traversee` le nombre de cases du plus court chemin de cases
occupées d'un bord de la boîte à l'autre, ou rien.

**Le bilan de nourriture.** Ce que la colonie a consommé est `cout × biomasse` ; la nourriture restante plus la nourriture
consommée égale la nourriture de départ, à l'arrondi près : l'écart est d'au plus 7,1·10⁻¹¹ sur une nourriture de 9 756 à
25 921, à chaque pas des six scénarios de la vitrine (un test l'exige à 10⁻⁹ près en relatif). Le substrat diffuse sans perte
et l'hyphe consomme exactement `cout` par unité de longueur : c'est une propriété du modèle que M0 rend visible.

**`piece::mesurer` et `piece::mesurer_au_seuil`** rendent une `MesuresPiece` : cases libres et occupées, remplissage (cases
occupées sur cases libres), densité moyenne et maximale, biomasse, les quatre nombres du bilan, le plus grand morceau, le
nombre de morceaux et les deux traversées (gauche à droite, haut à bas). `mesurer` est le seuil nul. L'exemple
`cargo run --release --example mesure_piece -- <scénario> <graine> [<dossier>]` imprime ces quatorze nombres, un par ligne, et
écrit `densite.png`, la carte de couleurs de la densité (du violet au jaune quand elle monte ; le mur en gris, le fond sombre).
Le binaire `mycelium` et la page ne changent pas.

## Ce que les tests vérifient

- **La carte, exactement** : des cas à la main (un segment dans une case, sur plusieurs, en diagonale par des coins, le long
  d'une ligne de grille, fini sur une ligne ou sur le bord), comparée à des fractions exactes pour des extrémités en huitièmes
  de case et à la méthode des dalles pour des extrémités quelconques ; l'ordre des additions, au bit près ; la nullité exacte
  des cases que le segment ne traverse pas.
- **Sur la simulation** : la somme de la carte égale la biomasse ; la densité est nulle dans les cases bloquées ; le bilan de
  nourriture tient à chaque pas ; `mesurer` ne change pas l'état ; les six empreintes de référence ne bougent pas.
- **Les morceaux et la traversée** : des grilles écrites à la main et des grilles au hasard, comparées à deux calculs
  indépendants (une union de classes, des relaxations successives).
- **Le seuil** : strictement supérieur, la monotonie (quand il monte, les cases occupées se raréfient, le plus grand morceau ne
  grandit pas, une traversée ne naît pas).
- **L'exemple** : sa sortie caractère pour caractère, chaque pixel de l'image, le code de sortie 2 en cas d'erreur.
- 82 tests ; un juge a joué 209 fautes volontaires, 188 sont tuées ; les 21 autres sont sans effet observable, chacune classée
  avec sa raison (trois ne le sont que sur les colonies d'aujourd'hui).

## Ce qu'on voit

Mesures au seuil 0 puis au seuil 1 (une longueur d'hyphe par case), à la fin de la durée de chaque scénario de la vitrine
(`cargo run --release --example mesure_piece` refait le seuil 0 ; le seuil 1 passe par `mesurer_au_seuil`) :

| Scénario (graine, pas) | Cases occupées, seuil 0 | Remplissage | Cases occupées, seuil 1 | Morceaux, seuil 1 | Plus grand morceau, seuil 1 |
|---|---|---|---|---|---|
| libre (1, 80) | 1 129 | 4,4 % | 638 | 80 | 119 |
| terrain (1, 80) | 113 | 1,2 % | 74 | 6 | 51 |
| tache (7, 100) | 753 | 7,5 % | 438 | 39 | 237 |
| tache-sans (7, 100) | 915 | 9,1 % | 535 | 57 | 207 |
| mur (31, 120) | 2 085 | 21,4 % | 1 323 | 98 | 853 |
| mur-sans (31, 120) | 1 177 | 12,1 % | 726 | 59 | 424 |

Au seuil nul, chaque colonie est d'un seul morceau. Sur ces six colonies, seules celles du mur (avec et sans thigmotropisme)
touchent à la fois le haut et le bas de la boîte (la traversée haut-bas vaut 100 cases) ; aucune ne va du bord gauche au bord
droit, et au seuil 1 aucune traversée ne reste. Sur la graine 31, la colonie du mur à 35° est environ deux fois plus dense que
sans thigmotropisme (densité moyenne 0,261 contre 0,141) et plus remplie (21,4 % contre 12,1 %) : c'est l'accumulation le long
du mur que T2 décrit, vue par la carte ; une seule graine ne prouve rien, la moyenne sur 40 graines est dans la partie sur T2.
L'aperçu `apercus/etape-9-densite.png` montre cette carte pour `scenarios/mur.txt`, graine 31.

## Les limites

- La densité est une **longueur d'hyphe par case**, pas un diamètre, une masse volumique ou une porosité mesurée : une case
  traversée par un long hyphe et une case qui contient plusieurs brins courts de même longueur totale ne se distinguent pas.
- Le **seuil** est un choix de M0 (strictement supérieur), sans valeur physique ; les morceaux dépendent de lui.
- Les **huit voisins** sont un choix de modélisation (voir plus haut).
- La **traversée** compte des cases occupées, pas des hyphes continus : deux hyphes voisines qui ne se sont pas anastomosées
  font un chemin de cases occupées ; le calcul de raideur (M3) devra regarder les liaisons réelles.
- Le tout est en 2D, à l'échelle de l'hyphe ; rien n'est calé sur un vrai moule.
- L'image est à 4 pixels par case (2 pour une boîte de 161 × 161, pour rester sous 500 Ko) ; au-delà d'environ 404 × 404 cases,
  même à 1 pixel par case elle dépasse 500 Ko (aucun scénario n'y arrive ; ni testé, ni corrigé).
- Rien n'a été vérifié sous Linux par le juge (le dépôt le fait par sa CI).

# Le moule (étape 10, M1)

Cette étape donne une **forme** à l'espace libre de la boîte et mesure comment la colonie la remplit. Elle ne change rien au
noyau : les empreintes de la V0 et de T0 à T4 restent celles du dépôt, à l'octet, et les invariants de M0 (somme de la
carte = biomasse, densité nulle dans les cases bloquées, bilan de nourriture) tiennent dans tout moule. Elle ne parle ni de
raideur ni de résistance : le banc ne prédit pas la résistance d'un vrai matériau. Un moule est un modèle à nous, sans
article de référence : aucune publication ne valide « la colonie remplit un moule de cette forme ». T3 (le labyrinthe, le
temps de sortie, A* et la profondeur d'abord) est repliée ici : le labyrinthe est une forme de moule.

## Ce que fait le code

**Les formes** (`moule::Forme`, `moule::libres`). Une brique (un rectangle de cases), un L (la barre de gauche et la barre
du bas d'un rectangle, d'une épaisseur donnée), un disque et un anneau (les cases dont le carré de la distance entière au
centre est au plus `rayon²`, et pour l'anneau strictement plus que `rayon_interieur²`), et un labyrinthe. Tout se calcule en
entiers ; une forme hors contrat est refusée (`FormeInvalide`), une cavité qui sort de la boîte aussi (`HorsDeLaBoite`), sans
jamais paniquer, même pour des paramètres énormes.

**La décomposition** (`moule::obstacles`). Le complément de la cavité est découpé en rectangles disjoints, d'une façon fixée
pour que tous écrivent les mêmes lignes : ligne par ligne, les suites de cases bloquées, chacune prolongeant le rectangle de
mêmes bornes de la ligne du dessus s'il existe ; le résultat est trié par `(y0, x0)`.

**Le texte du scénario** (`moule::developper`). Une ligne `moule brique x0 y0 x1 y1`, `moule l …`, `moule disque …`,
`moule anneau …` ou `moule labyrinthe colonnes rangees couloir graine` est remplacée, à sa place, par les lignes
`obstacle x0 y0 x1 y1` de la décomposition ; tout le reste du texte est conservé octet pour octet. Le noyau, le binaire et la
page lisent le texte développé : un scénario de moule est pour eux un scénario ordinaire. La ligne `boite` doit venir avant ;
les erreurs sont lues dans un ordre fixe (syntaxe, doublon, boîte absente, puis la forme).

**Le labyrinthe.** `colonnes × rangees` chambres carrées de `couloir` cases, séparées par des murs d'une case, dans un
contour ; un passage ouvre les `couloir` cases du mur commun. La génération est une recherche en profondeur aléatoire
(voisines dans l'ordre haut, droite, bas, gauche, un tirage de `Alea` à chaque choix, même quand il n'y a qu'une voisine) :
un labyrinthe **parfait**, `colonnes × rangees − 1` passages, un seul chemin entre deux chambres au niveau des chambres,
entièrement déterminé par sa graine. La spore est au centre de la chambre `(0, 0)` ; la sortie est la chambre
`(colonnes − 1, rangees − 1)` entière (`moule::chambre`).

**Les chemins.** Trois recherches sur la grille des cases libres, **à quatre voisins** (par les côtés) : le plus court
chemin par un parcours en largeur, A* avec la distance de Manhattan (admissible et cohérente : même réponse), et la
profondeur d'abord itérative (une pile explicite), qui rend le premier chemin simple qu'elle trouve. La profondeur égale le
plus court chemin seulement quand un seul chemin simple existe : dans un labyrinthe de couloir 1, dont les cases libres
forment un arbre ; avec un couloir plus large, elle tourne dans les chambres et rallonge (92 pas contre 52 sur le scénario).

**La courbe de remplissage** (`moule::courbe_de_remplissage`, `moule::pas_pour_remplir`) : à chaque pas, la part des cases
de la cavité où passe de l'hyphe (`piece::mesurer`, seuil nul) ; elle est croissante au sens large, une case occupée le
reste. `pas_pour_remplir` donne le premier pas où une part est atteinte.

**Le temps de sortie** (`moule::temps_de_sortie`) : le premier pas, au plus `pas_max`, où un segment finit dans un
**rectangle de cases** cible (la case de la spore dans le rectangle vaut 0). La simulation n'avance que ce qu'il faut, et le
résultat ne dépend pas du nombre de pas déjà joués. La cible est un rectangle, pas une case : avec la seule case centre de
la dernière chambre, une colonie qui remplissait 91 % du labyrinthe pouvait être dite « pas sortie » parce qu'aucun segment
ne finissait exactement dans cette case.

**L'exemple** `cargo run --release --example mesure_moule -- <scénario> <graine> [<dossier>]` développe le scénario, joue
sa durée, imprime la taille de la cavité, la courbe tous les 10 pas, les quatorze mesures de M0 et, pour un labyrinthe, le
temps de sortie et le plus court chemin ; avec un dossier, il écrit `densite.png` (le dessin de `mesure_piece`).

## Ce que les tests vérifient

- **Les formes, exactement** : des dessins à la main, les aires par formule (le disque par les comptages de Gauss), les
  contrats à chaque borne, la symétrie, des formes au hasard contre un prédicat écrit à part.
- **La décomposition** : des cas à la main, les propriétés (disjoints, dans la boîte, union exacte, triés), des formes au
  hasard contre une décomposition de référence écrite autrement.
- **Le texte** : le texte rendu au caractère, l'identité octet pour octet sans ligne `moule`, chaque erreur et leur ordre,
  les lignes `boite` mal formées, les blancs, les cinq scénarios contre une référence.
- **Le labyrinthe** : deux labyrinthes dérivés à la main des sorties du générateur, une génération récursive de référence sur
  des centaines de tailles, couloirs et graines, les propriétés d'un labyrinthe parfait, les plus petits labyrinthes.
- **Les chemins** : des grilles à la main, A* contre des relaxations successives sur des milliers de grilles au hasard, la
  profondeur contre une récursion de référence, pas de débordement de pile sur 200 × 200.
- **Dans la simulation** : les invariants de M0 dans chaque moule, la courbe croissante et égale à `mesurer` à chaque pas,
  le temps de sortie égal à un recalcul indépendant, indépendant du nombre de pas déjà joués, minoré par la distance au
  rectangle, chaque bord du rectangle compté ; les six empreintes de référence inchangées ; la sortie de l'exemple au
  caractère et son image au pixel.
- Ils **ne vérifient pas** : que les réglages des scénarios sont les bons (ils figent des planchers de remplissage sous
  le plus mauvais de 30 graines, pas une valeur) ; la biologie d'une pointe contre une paroi ; rien sous Linux (la CI du
  dépôt le fait).
- 106 tests ; un juge a joué 212 fautes volontaires dans `moule.rs` et l'exemple, 201 sont tuées ; les 11 autres sont
  sans effet observable, chacune classée avec sa raison.

## Ce qu'on voit

Les réglages des cinq scénarios sont ceux des scénarios existants (`substrat 1.0 0.2`, `couplage 0.1 0.002`,
`anastomose 0.5 10`) avec deux changements, mesurés sur 30 graines : l'**intervalle de ramification vaut 8** au lieu de 20
(`croissance 1.0 8.0 30 20`) et le **thigmotropisme 35** de `mur.txt` est ajouté. Dans une cavité fermée, chaque pointe finit
par s'anastomoser ou par s'arrêter contre la paroi : la colonie s'éteint toujours (plus aucune pointe), et la question est
ce qu'elle a rempli avant. Avec les réglages existants à la lettre, elle s'éteint avec 20 à 45 % de la cavité ; sans
thigmotropisme, une pointe contre la paroi reste immobile et la colonie ne sort jamais du labyrinthe. À l'intervalle 8, elle
remplit en moyenne 87 % de la brique, 93 % du L, 87 % du disque, 96 % de l'anneau et 99 % du labyrinthe, et elle sort du
labyrinthe pour chacune des 30 graines.

Remplissage final (part des cases libres où passe de l'hyphe, seuil nul, à la fin de la durée), pas pour atteindre 50 % et 90 % (`pas_pour_remplir`
sur la courbe pas à pas ; `—` : jamais atteint dans la durée), et pour le labyrinthe le temps de sortie (`temps_de_sortie` vers la chambre (5, 5), `pas_max` =
la durée) et le plus court chemin (`plus_court_chemin`, 4 voisins, de centre à centre). Graines de simulation 1 à 10 ; l'exemple refait chaque ligne
(`cargo run --release --example mesure_moule -- scenarios/moules/<nom>.txt <graine>`) : `remplissage`, les lignes `courbe`, `sortie` et `chemin`.

| Scénario | Graine | Remplissage final | Pas pour 50 % | Pas pour 90 % | Temps de sortie | Plus court chemin |
|---|---|---|---|---|---|---|
| Brique (1 200 cases, durée 250) | 1 | 92,5 % | 48 | 66 | — | — |
|  | 2 | 85,9 % | 49 | — | — | — |
|  | 3 | 84,8 % | 77 | — | — | — |
|  | 4 | 67,6 % | 66 | — | — | — |
|  | 5 | 92,9 % | 62 | 76 | — | — |
|  | 6 | 81,9 % | 57 | — | — | — |
|  | 7 | 86,2 % | 51 | — | — | — |
|  | 8 | 96,1 % | 47 | 59 | — | — |
|  | 9 | 88,4 % | 59 | — | — | — |
|  | 10 | 90,8 % | 56 | 75 | — | — |
| L (1 575 cases, durée 250) | 1 | 97,2 % | 50 | 74 | — | — |
|  | 2 | 86,9 % | 60 | — | — | — |
|  | 3 | 88,1 % | 133 | — | — | — |
|  | 4 | 92,3 % | 68 | 91 | — | — |
|  | 5 | 93,7 % | 56 | 78 | — | — |
|  | 6 | 97,0 % | 58 | 91 | — | — |
|  | 7 | 86,9 % | 49 | — | — | — |
|  | 8 | 97,5 % | 52 | 79 | — | — |
|  | 9 | 94,6 % | 54 | 78 | — | — |
|  | 10 | 91,7 % | 59 | 94 | — | — |
| Disque (1 961 cases, durée 250) | 1 | 87,9 % | 52 | — | — | — |
|  | 2 | 75,4 % | 65 | — | — | — |
|  | 3 | 82,2 % | 87 | — | — | — |
|  | 4 | 94,4 % | 70 | 88 | — | — |
|  | 5 | 87,8 % | 66 | — | — | — |
|  | 6 | 87,1 % | 56 | — | — | — |
|  | 7 | 90,2 % | 63 | 85 | — | — |
|  | 8 | 94,4 % | 61 | 80 | — | — |
|  | 9 | 76,2 % | 76 | — | — | — |
|  | 10 | 91,6 % | 67 | 89 | — | — |
| Anneau (2 336 cases, durée 250) | 1 | 93,8 % | 77 | 115 | — | — |
|  | 2 | 95,0 % | 70 | 108 | — | — |
|  | 3 | 90,3 % | 85 | 122 | — | — |
|  | 4 | 95,1 % | 71 | 108 | — | — |
|  | 5 | 94,4 % | 81 | 118 | — | — |
|  | 6 | 95,2 % | 77 | 113 | — | — |
|  | 7 | 98,8 % | 69 | 104 | — | — |
|  | 8 | 98,5 % | 68 | 106 | — | — |
|  | 9 | 97,0 % | 98 | 133 | — | — |
|  | 10 | 97,1 % | 69 | 105 | — | — |
| Labyrinthe (429 cases, durée 300) | 1 | 99,3 % | 84 | 134 | 69 | 52 |
|  | 2 | 99,8 % | 79 | 134 | 63 | 52 |
|  | 3 | 100,0 % | 80 | 131 | 65 | 52 |
|  | 4 | 98,1 % | 84 | 135 | 66 | 52 |
|  | 5 | 98,1 % | 82 | 133 | 65 | 52 |
|  | 6 | 100,0 % | 78 | 130 | 63 | 52 |
|  | 7 | 100,0 % | 76 | 128 | 61 | 52 |
|  | 8 | 100,0 % | 77 | 128 | 61 | 52 |
|  | 9 | 97,9 % | 88 | 141 | 70 | 52 |
|  | 10 | 99,8 % | 86 | 136 | 71 | 52 |

Sur les dix graines :

- Brique : moyenne 86,7 %, de 67,6 à 96,1 % ; 50 % atteint 10 fois sur 10, 90 % 4 fois sur 10.
- L : moyenne 92,6 %, de 86,9 à 97,5 % ; 50 % atteint 10 fois sur 10, 90 % 7 fois sur 10.
- Disque : moyenne 86,7 %, de 75,4 à 94,4 % ; 50 % atteint 10 fois sur 10, 90 % 4 fois sur 10.
- Anneau : moyenne 95,5 %, de 90,3 à 98,8 % ; 50 % atteint 10 fois sur 10, 90 % 10 fois sur 10.
- Labyrinthe : moyenne 99,3 %, de 97,9 à 100,0 % ; 50 % atteint 10 fois sur 10, 90 % 10 fois sur 10.

Le labyrinthe du scénario (6 × 6 chambres de couloir 3, graine 5, 429 cases libres) a un plus court chemin de **52 pas**
du centre de la chambre (0, 0) au centre de la chambre (5, 5) (A* : 52 ; profondeur d'abord : 92). Une pointe avance d'au
plus 0,909 par pas (`pas × s / (affinite + s)` avec `s = 1`) : 57 pas au moins ; la colonie sort entre 61 et 71 pas pour les
graines 1 à 10, et de 61 à 71 sur 30 graines. Les aperçus `apercus/etape-10-labyrinthe.png` (graine 1) et
`apercus/etape-10-disque.png` (graine 2) montrent la carte de densité.

## Les limites

- **Un modèle à nous.** Aucune publication ne décrit une colonie qui remplit un moule de ces formes, ni ne donne un temps
  de sortie de labyrinthe à comparer ; les nombres ci-dessus sont ceux du modèle, pas d'une expérience.
- **La règle de T2 contre une paroi de moule.** L'angle critique de 35° (Held et al. 2019) a été mesuré dans des canaux de
  quelques micromètres ; rien ne dit qu'il vaut contre la paroi d'un moule, et il décide pourtant du résultat de chaque
  scénario (sans lui, la colonie reste collée aux parois).
- **Les réglages sont choisis pour montrer quelque chose**, pas calibrés : l'intervalle 8 et le thigmotropisme 35 font
  remplir la cavité ; aux réglages de la vitrine, la colonie s'éteint à moitié chemin.
- **Ce qui reste mauvais.** La colonie n'entre jamais dans une **poche** qu'elle a refermée : une pointe qui touche une
  hyphe s'anastomose et meurt, donc une région entourée d'hyphes sans pointe dedans reste vide pour toujours (les taches
  sombres des aperçus) ; c'est la dynamique du noyau (anastomose, intervalle de ramification), pas un défaut des formes :
  on l'observe aussi en boîte ouverte. Les hyphes **s'accumulent le long des parois** (T2 : une pointe qui longe la paroi y
  reste, et celles qui la frappent de face s'y ramifient) : la densité est la plus forte au bord de la cavité. Le plus
  mauvais remplissage sur 30 graines est de 68 % (brique), 84 % (L), 69 % (disque), 88 % (anneau), 96 % (labyrinthe).
- **Une densité sans limite.** Le noyau ne borne pas la longueur d'hyphe par case : des milliers de pointes vivent un temps dans
  des cases déjà pleines, et la densité moyenne atteint des dizaines à des centaines de longueurs par case (labyrinthe, graine 1 :
  204, pour une biomasse de 87 500 sur 429 cases). Rien de physique là-dedans ; M2 devra mettre une règle de ramification selon la
  place.
- **Quatre voisins, des cases carrées, le 2D.** Les chemins vont de case en case par les côtés : ce n'est pas le plus court
  chemin géométrique ; les formes courbes sont des escaliers de cases ; rien n'est calé sur un vrai moule, une case n'a pas
  d'échelle physique (M2).
- **Les traversées de M0** (`traversee_gauche_droite`, `traversee_haut_bas`) valent toujours `aucune` sur ces cinq
  moules : elles vont d'un bord de la **boîte** à l'autre et aucune de ces cavités ne touche deux bords opposés ; c'est
  normal, les deux dernières lignes de l'exemple n'apportent rien ici.
- Le temps de sortie compte la **fin d'un segment** dans le rectangle : une hyphe qui traverse la chambre sans y finir un
  pas n'est pas comptée ; avec une chambre de 9 cases et un pas de 0,909, le cas ne s'est pas présenté sur 30 graines.
- Rien n'a été vérifié sous Linux par le juge (le dépôt le fait par sa CI).

# La carte de densité sur la page (étape 11)

Cette étape **montre** : elle ne change rien à la simulation ni au calcul de la carte. La vitrine apprend à dessiner la carte de
densité de M0 (`piece::carte_de_densite`) à la place du substrat, quand on coche la case « Densité ». Le noyau, le binaire
`mycelium` et les empreintes de la V0, de T0 à T4, de M0 et de M1 restent ceux du dépôt, à l'octet.

## Ce que fait le code

**Deux exportations de plus** dans `src/vitrine.rs` (18 en tout). `mycelium_densite(x, y)` rend la longueur d'hyphe de la case
`(x, y)` de la simulation en cours, la même au bit près que `piece::carte_de_densite` ; `mycelium_densite_max()` rend la plus
grande case, la même que `densite_maximale` de `piece::mesurer`. Hors de la boîte, et avant tout démarrage, elles rendent
`NaN` ; une carte vide (le temps 0) vaut 0.0 partout et son maximum vaut 0.0.

**La carte en cache.** La carte est gardée dans l'état de la vitrine. Un démarrage ou un pas de temps la rend périmée ; elle se
recalcule à la première lecture qui suit, puis sert à toutes les lectures jusqu'au changement suivant : la page lit jusqu'à
161 × 161 cases par image sans la recalculer, et une page qui ne coche jamais la case ne la calcule jamais. `avancer(0)` et le
choix d'un scénario ne la touchent pas.

**La rampe.** Cochée, la page peint une case par pixel d'une couche qu'elle agrandit sans lissage (des carrés nets, comme
`densite.png`). Une case sans hyphe a la couleur du fond (16, 16, 24) ; une case où passe de l'hyphe a le niveau
`n = ⌊√min(d / dmax, 1) × 255⌋` puis, canal par canal, `violet + (jaune − violet) × n / 255` en entiers arrondis vers zéro, du
violet (70, 20, 110) au jaune (255, 240, 90) : la rampe de `couleur_de_densite` dans `examples/mesure_piece.rs`. La racine
étire les faibles densités : une colonie paraît surtout rose-violet, avec du jaune aux carrefours et le long des murs. Les
obstacles restent dessinés comme sur la page (ardoise et liseré clair, pas le gris de `densite.png`) ; il n'y a ni substrat,
ni vignettage, ni tracé des hyphes ; le cadre ne change pas.

**La légende.** « Densité d'hyphe : peu [une barre du violet au jaune] beaucoup » se montre avec la carte ; les légendes du
substrat et de la tache se cachent, puisque le substrat n'est plus dessiné, et reviennent à la décoche. La barre est un dégradé
linéaire entre les deux bouts de la rampe : linéaire en niveau, pas en densité.

## Ce que les tests vérifient

- **La carte du module est celle de M0**, case par case et bit à bit, en natif (six scénarios, cinq graines, cinq moments, une
  colonie suivie jusqu'à la fin de sa croissance) et sous Node avec le vrai module (six scénarios, trois graines, des pas
  hachés), avec son maximum ; la somme des cases est la biomasse ; les cases des murs valent zéro ; `NaN` hors de la boîte, y
  compris pour une ligne qui, en WebAssembly 32 bits, reviendrait dans la carte si elle n'était pas contrôlée.
- **Le cache** : la carte change après un pas, pas après `avancer(0)` ; un démarrage la vide ; l'ordre des lectures n'y fait rien.
- **Le module** : exactement 18 exportations et leurs signatures, aucune importation.
- **La page**, jouée dans un faux navigateur avec le vrai module : décochée, elle ne lit jamais la densité et dessine exactement
  comme avant ; cochée, sa couche est la carte du module sur la rampe, pixel par pixel (douze couches recalculées en Rust avec
  `piece` et une rampe écrite à part), lue une fois par image, sans lissage, sans hyphe ni vignettage, avec les murs d'avant ;
  elle suit la marche, la pause, le pas de référence, le changement de scénario, « Relancer », une adresse changée et la fin
  de la croissance ; les légendes disent ce qui est dessiné.
- 18 tests ; un juge a joué 158 fautes volontaires dans le code, le module, la page et les scripts : 138 sont tuées ; des 20
  autres, 17 sont sans effet observable (chacune classée avec sa raison, trois ne le sont que parce que les six boîtes sont
  carrées), 2 ne le sont que sur les colonies jouées (la case la plus dense n'est jamais un coin), et 1 affaiblit un script
  de test sans changer ce qu'il écrit.

Ce que les tests **ne** vérifient **pas** : que la carte se calcule à la demande plutôt que tout de suite (les valeurs sont les
mêmes) ; la page dans un vrai navigateur (un faux navigateur seulement : la règle CSS qui cache une légende, les couleurs à
l'écran, le temps d'une image) ; des boîtes non carrées (les six scénarios sont carrés).

## Les limites

- La densité est une **longueur d'hyphe par case**, pas une masse, une épaisseur ni une porosité (voir M0).
- **L'échelle suit le maximum du moment** : le jaune est la case la plus dense de l'image affichée. Deux images (deux pas, deux
  graines, deux scénarios) ne se comparent donc pas entre elles par leurs couleurs : un même jaune peut valoir 3 ou 300
  longueurs d'hyphe.
- La racine de la rampe étire les faibles densités : la carte dit où passe l'hyphe plus qu'elle ne mesure.
- La page n'est éprouvée que dans un **faux navigateur** (le juge l'a aussi rendue une fois dans un vrai moteur, Chromium) ;
  Firefox et Safari n'ont pas été essayés.
- Lire 25 921 cases par image coûte environ 2 ms sous Node (mesure du prototype) ; le temps réel d'une image dans un navigateur
  n'a pas été mesuré.

# Le calage sur des chiffres publiés (étape 12, M2)

Cette étape **met en regard** : elle écrit une échelle, mesure la longueur d'hyphe par pointe de la colonie et ses taux de
croissance, règle deux profils de réglages sur des chiffres publiés, et dit où le banc les retrouve et où il ne les retrouve pas.
Elle ne change rien au noyau : `croissance.rs`, `simulation.rs`, `substrat.rs`, `voisinage.rs` sont ceux d'avant, et les
empreintes de la V0 (figure 3), de T0 à T4, de M0 et de M1 sont celles du dépôt, à l'octet. Elle ne promet ni la ramification
selon la place (un modèle à nous, rangé avec M4), ni une **échelle de temps** (des micromètres par heure : un pas de temps n'a
pas de durée ici, les taux se disent par pas), ni la page de la vitrine, ni la résistance d'un vrai matériau. Le compromis entre
vitesse et densité de Schoder et coll. (2024) n'y est qu'une phrase : leur densité est **qualitative** (une échelle à quatre
niveaux, à l'œil : **aucune densité chiffrée**), et rien de Schoder n'entre dans un test.

## Les sources, et leur statut

Le mot de la colonne « Statut » dit ce que nous en avons lu : **lu à la source** (l'image des pages ou le texte intégral),
**de seconde main** (rapporté par quelqu'un d'autre, ou le résumé seul), **choix** (une valeur que nous écrivons, que la source ne
donne pas comme une mesure).

| Source | Statut | Ce qu'on y prend |
|---|---|---|
| Held, Kašpar, Edwards et Nicolau 2019, *PNAS* 116(27) | **choix** | « 5 à 7 µm », le diamètre d'une hyphe de *Neurospora crassa* (Méthodes), et « ∼7 µm », une valeur de normalisation (légende de la fig. 2), sans écart ni effectif : **une case = 7 µm** est un choix, le haut de la fourchette |
| Trinci 1974, *J. Gen. Microbiol.* 81 | **lu à la source** (l'image des pages : le PDF est un scan) | le tableau I (les taux), le tableau II (l'extension par pointe), la définition de la longueur par pointe (longueur totale ÷ nombre de pointes, p. 226), la courbe de la fig. 4 (*Mucor*) |
| Bull et Trinci 1977, *Adv. Microb. Physiol.* 15, par le tableau de la page de David Moore | **de seconde main** : le chapitre n'est pas lu | la fourchette « 35 à 682 µm » (21 espèces, 25 °C) ; seul le tableau est attribué à Bull et Trinci, la phrase est de Moore ; aucune confirmation indépendante |
| Thykaer et coll. 2009 | **de seconde main** : le résumé seul | *P. chrysogenum*, 47 µm par pointe, qui recoupe les 48 µm du tableau de Moore |
| Schoder et coll. 2024, *Mycobiology* 52(2) | **lu à la source** (texte intégral ; figures non lues) | une phrase : il faut trouver un équilibre entre la densité du mycélium et sa vitesse ; qualitatif, entre espèces |

| Quoi | Valeur | Statut |
|---|---|---|
| Échelle | une case = **7 µm** | **choix** (Held 2019) |
| Taux spécifiques par heure, longueur α_h / pointes α_t (tableau I) | *A. nidulans* 0,25 / 0,23 ; *G. candidum* 0,43 / 0,40 ; *M. hiemalis* 0,60 / 0,56 ; *P. chrysogenum* 0,27 / 0,28 ; *N. crassa* spco 1 0,34 / 0,38 (25 °C) et 0,55 / 0,52 (37 °C) | **lu à la source** (relu sur l'image par deux lecteurs et par le juge) |
| Plus grand écart relatif des deux taux | 0,04 / 0,34 = **0,118** (*N. crassa*, 25 °C), le taux de la longueur au dénominateur ; tolérance des tests : **0,12** | calculé sur le tableau I |
| Longueur par pointe de *M. hiemalis* | palier de la fig. 4 : **354 µm** (trois lectures de la courbe : 350, 354, 355) | **lu à la source**, mais sur une courbe en échelle log : aucune valeur n'est écrite dans l'article |
| Longueur par pointe de *P. chrysogenum* | **47 à 48 µm** | **de seconde main** (Thykaer 47, Moore 48), recoupé |
| Fourchette des longueurs par pointe | **35 à 682 µm** | **de seconde main** : un garde-fou large, jamais une cible |

## Ce que fait le code

**`src/calage.rs`** lit les relevés d'une simulation jouée : `longueur_par_pointe_cases` (`biomasse / pointes`, `None` sans
pointe) et `en_micrometres` (× 7), `taux_de_croissance` (la pente de la droite des moindres carrés de `logarithme(valeur)` en
fonction du pas, entre deux indices inclus), `temps_de_doublement` (`ln 2 / taux`), `ecart_relatif` (`|taux des pointes − taux
de la biomasse| / taux de la biomasse`, le dénominateur de Trinci), `fenetre_de_croissance` et `longueur_par_pointe_moyenne` (la
moyenne des `biomasse / pointes` des relevés de la fenêtre). Sans fonction de `f64` du système : le logarithme est
`mesures::logarithme`.

**La fenêtre de croissance.** Trinci mesure de jeunes mycéliums, pendant que les pointes se forment sans arrêt. La fenêtre va du
**premier relevé qui a au moins 40 pointes** jusqu'au relevé **juste avant le premier qui en a plus de 200**. Entre les deux, le
nombre de pointes peut repasser sous 40 (il monte par à-coups et perd une pointe à chaque anastomose) : la première définition,
« le premier intervalle entre 40 et 400 pointes », coupait ainsi la fenêtre de 4 à 6 graines sur 20 du profil rapide après un ou
deux relevés. **Une colonie qui ne dépasse pas 200 pointes pendant la durée jouée n'a pas de fenêtre** (`None`) : une colonie
encore jeune à la fin, ou éteinte dans une cavité fermée, ne mesure pas une phase de croissance. Le haut est 200 et non 400 : plus
près des mycéliums de 10 à 90 pointes de Trinci, et une boîte de 601 × 601 suffit au profil rapide.

**Les deux profils** sont `couplage.txt` avec un autre `intervalle` de ramification (chaque pointe se ramifie à chaque pas avec la
probabilité `1 / intervalle`) et une autre durée (le rapide a aussi une autre boîte et une autre spore) ; l'anastomose (rayon 0,5, délai 10) est celle de
`couplage.txt`.

| Profil | Ancre | `intervalle` | Boîte | Durée |
|---|---|---|---|---|
| `calage-rapide.txt`, rapide et clairsemé | *M. hiemalis*, 354 µm (50,6 cases) ; bande ± 15 % : 300,9 à 407,1 µm | **32** | 601 × 601, spore au centre | 380 |
| `calage-dense.txt`, lent et dense | *P. chrysogenum*, 47 à 48 µm (6,8 cases) ; bande : 40,0 à 55,2 µm | **7,5** | 161 × 161, spore au centre | 100 |

L'intervalle est réglé sur **cent graines** (1 à 100), pas sur les vingt des tests : le rapide à 32 donne 348,9 µm en moyenne
(−1,4 % de l'ancre) ; le dense à 8 en donnait 52,2 (+10 %, alors que les graines 1 à 20 seules donnaient 49,8), à 7 il en
donne 45,2, à **7,5 il en donne 48,4** (+1,9 % du milieu de l'ancre). La bande est l'ancre à ± 15 %, l'incertitude de lecture
des courbes de Trinci : jamais plus étroite.

**L'exemple** `cargo run --release --example mesure_calage [-- <première graine> <dernière graine> [rapide|dense]]` joue chaque
graine jusqu'à la fermeture de sa fenêtre (la suite ne changerait rien aux mesures) et écrit, par graine, la fenêtre, la longueur
par pointe en µm, les deux taux et leur écart, puis le résumé du profil. Sans argument : les graines 1 à 20 des deux profils,
dix secondes de calcul environ ; c'est le tableau de `tests/etape_12/tableau.txt`.

## Ce qu'on mesure (graines 1 à 20)

| | Rapide (ancre 354 µm) | Dense (ancre 47 à 48 µm) |
|---|---|---|
| Longueur par pointe, moyenne | **348,9 µm** | **46,8 µm** |
| Écart-type d'une graine à l'autre | 47,6 µm | 4,0 µm |
| Plus petite, plus grande | 281,1 ; 429,5 µm | 40,3 ; 57,4 µm |
| Dans le garde-fou de 35 à 682 µm (de seconde main) | 20 sur 20 | 20 sur 20 |
| Fenêtre | 92 à 151 relevés | 11 à 16 relevés |
| Taux moyen par pas : biomasse ; pointes | 0,0190 ; 0,0135 | 0,1287 ; 0,1231 |
| **Écart relatif des taux moyens** | **0,288** | **0,043** |
| Écart de chaque graine : moyenne ; plus grand ; graines au-dessus de 0,12 | 0,283 ; 0,451 ; 18 | 0,075 ; 0,192 ; 4 |

Le rapide est au-dessus du dense pour chaque graine (plus de deux fois). Sur cent graines, les nombres tiennent : le rapide 348,9
µm et 0,236 d'écart des taux moyens (trois graines, dont la 55, n'ont pas de fenêtre en 380 pas, et la plus éloignée arrive à
295 cases du centre pour 300 de demi-boîte), le dense 48,4 µm et 0,029.

## Le résultat que le banc ne reproduit pas

**Trinci écrit que la longueur d'hyphe et le nombre de pointes croissent « à peu près au même taux » : au plus 0,118 d'écart
relatif sur son tableau I. Le profil dense le reproduit en moyenne (0,043 sur les graines 1 à 20, 0,029 sur cent) ; le profil
rapide ne le reproduit pas (0,288 sur les graines 1 à 20, 0,236 sur cent ; 18 graines sur 20 et 87 sur 97 dépassent 0,12).**
André a tranché : l'échec est dit tel quel. La tolérance n'est pas relâchée ; un test fige l'échec et se retournera le jour où
l'écart repassera sous 0,12. Même le dense ne la tient pas graine par graine (4 graines sur 20) : sa fenêtre n'a que 11 à 16
relevés.

**D'où ça vient.** Dans le profil rapide, une ramification sur deux (de 41 à 64 % selon la graine) finit en anastomose : la
pointe meurt, l'hyphe reste. La longueur croît du nombre de pointes vivantes à chaque pas ; elle garde donc la mémoire des pas où
les pointes croissaient plus vite. Or le taux des pointes **baisse** dans la fenêtre (pour 16 graines sur 20, il est plus bas
dans la seconde moitié que dans la première) : plus la colonie se remplit, plus les pointes rencontrent une hyphe. La longueur
par pointe monte alors d'environ 35 à 60 cases d'un bout à l'autre de la fenêtre, et les deux taux s'écartent. Une colonie plane
qui ne grandit plus que par son bord a des pointes qui croissent comme son tour et une longueur comme sa surface : un écart qui
tend vers 0,5. Les jeunes mycéliums de Trinci n'en sont pas là. Dans le dense, l'anastomose ne touche que 0 à 7 % des
ramifications de la fenêtre.

**Deux replis mesurés pour André, non retenus et figés dans aucun test** :

- **compter les pointes formées** (`1 + ramifications`) : 0,023 (rapide) et 0,028 (dense) d'écart des taux moyens. Mais ce
  n'est pas la propriété de Trinci : dans ce modèle, chaque pas de chaque pointe vivante ajoute la même longueur et la même chance
  de ramifier, donc le nombre de ramifications suit la biomasse divisée par l'intervalle **par construction**. L'accord ne dit
  rien des pointes.
- **un profil rapide sans la ligne `anastomose`**, à `intervalle` 55 (boîte 801 × 801, durée 600 : la colonie va jusqu'à 339
  cases du centre) : 359,1 µm, 0,014 d'écart des taux moyens, 0,074 en moyenne par graine, 6 graines sur 20 au-dessus de 0,12 ;
  sur cent graines 355,3 µm, 0,003, 0,079 et 26. Sans anastomose, aucune pointe ne meurt : le modèle devient une ramification
  pure, où l'égalité des taux est attendue.

## Ce que les tests vérifient

- **`etape_12_calage.rs`** (exact, sans simulation) : l'échelle et les constantes ; `biomasse / pointes` ; le taux de suites
  géométriques à 1e-9, sur une plage aux deux bouts inclus, les moindres carrés et non la pente des deux bouts, contre une formule
  écrite à part ; le temps de doublement et les cinq temps de Trinci ; l'écart relatif et les six lignes du tableau I ; la fenêtre à
  la main et sur 4 000 suites au hasard contre une machine à états ; la moyenne d'une fenêtre ; les refus ; ni fonction interdite ni
  `HashMap` ; cette section (les cinq sources et leur statut, les chiffres, les nombres du tableau, l'échec).
- **`etape_12_profils.rs`** (les graines 1 à 20 des deux profils, jouées une fois, quatre secondes sur la VM, dix secondes de
  calcul) : les fichiers ne diffèrent de `couplage.txt` que par l'intervalle et la durée (le rapide aussi par la boîte et la spore) ;
  chaque fenêtre est
  refermée loin du bord ; la moyenne dans l'ancre ± 15 %, chaque graine dans le garde-fou, le rapide au-dessus du dense ; le dense
  dans la tolérance en moyenne ; **l'échec du rapide** et sa cause ; le tableau de l'exemple, au caractère ; les mesures contre
  des oracles ; le déterminisme ; arrêter le jeu à la fermeture ne change rien ; les refus de l'exemple. Les tests appellent les
  fonctions de l'exemple, inclus comme un module : jamais un binaire périmé.
- Ils **ne vérifient pas** : d'autres graines que 1 à 20 (les cent graines ci-dessus sont une mesure du juge) ; que les ancres
  sont justes (elles sont lues sur une courbe ou de seconde main) ; la biologie ; les deux replis.

## Les limites

- **Une case ne se mesure pas** : 7 µm est un choix (le haut de 5 à 7 µm, une hyphe de *Neurospora crassa*), et Trinci mesure
  d'autres espèces et d'autres souches. Aucune échelle de temps : on compare des rapports, pas des « par heure ».
- **Aucune densité chiffrée dans Schoder** : son compromis vitesse/densité reste une phrase.
- **La fourchette 35 à 682 µm est de seconde main** (le chapitre de Bull et Trinci n'est pas lu), **sans confirmation
  indépendante** : les mesures indépendantes lues (90 à 445 µm) y tombent, sans la confirmer. Et 354 µm n'est écrit nulle part :
  il se lit sur une courbe.
  Le garde-fou 35 à 682 µm entre dans un test (chaque graine doit y tomber) bien que de seconde main : au sens strict de la règle de
  `FEUILLE-DE-ROUTE.md` (aucun chiffre « à vérifier » dans un test sans relecture à la source), c'est une exception, que l'humain peut
  retirer. La vérification graine par graine tient en une ligne de `tests/etape_12_profils.rs` ; les deux bornes restent aussi dans
  des constantes de `src/calage.rs` et dans le tableau de référence `tests/etape_12/tableau.txt`.
- **Le chiffre dépend du milieu et de la souche** : pour *Mucor hiemalis*, la courbe de Trinci 1974 (gélose au malt, 25 °C) donne
  environ 354 µm, le tableau de Moore (de seconde main, milieu glucosé, 25 °C) 95 µm. L'ancre du profil rapide est la première, lue
  à la source ; un chiffre de longueur par pointe ne se cite jamais sans son milieu.
- **La longueur par pointe d'une colonie qui sature n'est pas stable** : dans le profil rapide, elle monte tout au long de la
  fenêtre (de 35 à 60 cases environ) ; la moyenne de la fenêtre tombe sur l'ancre de Trinci, qui est, elle, un palier. Elle dépend
  donc du choix de la fenêtre (40 à 200 pointes).
- **Un calage, pas une calibration** : un seul réglage, l'intervalle, est ajusté ; d'une graine à l'autre, la longueur varie de
  14 % (rapide) et de 9 % (dense).
- **Le banc ne prédit pas la résistance d'un vrai matériau.**

# Le calcul de raideur : les barres (étape 13, M3)

Cette étape pose un **calcul de raideur d'un réseau de nœuds et de barres articulées**, dans une couche à part
(`src/systeme.rs`, `src/raideur.rs`), et le vérifie sur des cas d'école dont la réponse est exacte. Elle ne change rien au
noyau : `croissance.rs`, `simulation.rs`, `substrat.rs`, `voisinage.rs` sont ceux d'avant, et les empreintes de la V0 à M2 sont
celles du dépôt, à l'octet. Rien n'est relié à la colonie (ce sera l'étape 15). Le réseau est **abstrait** : des nœuds, des
barres de raideur `EA`, des unités au choix de l'appelant, un calcul linéaire en petits déplacements ; **le banc ne prédit pas la résistance d'un vrai matériau**.

## Les sources, et leur statut

**Lu à la source** : la formule est dans un texte relu. **Dérivé** : calculé à la main, sans source publiée ; chaque valeur
dérivée a été recalculée en fractions exactes (avec `√2` et `√3` à part), à part du dépôt.

| Quoi | Source | Statut |
|---|---|---|
| Raideur d'une barre : `EA/L`, matrice `(EA/L) [[1, −1], [−1, 1]]` | Felippa, *Introduction to Finite Element Methods*, ch. 11, éq. 11.26 ; cours de Kharagpur (NPTEL, *Structural Analysis*, leçon 30, éq. 30.1a) ; MIT 1.050, ch. 5 | **lu à la source** (Kharagpur relu par le juge de l'étape ; les deux autres par ses lecteurs) |
| Treillis triangulaire de barres articulées : `E* = ρ* Es/3`, `ν* = 1/3`, avec `ρ* = 2√3 t/l` : `E* = (2/√3) EA/l` | MIT 3.054 (Gibson), leçon 4, page 25 : « exact calculation: E = 1.15 Es (t/l) for equilateral triangles » ; Omidi et St-Pierre 2022, *Mater. Des.* 213, tableau 1 | **lu à la source** (MIT relu par le juge ; Omidi par ses lecteurs) ; le lien entre `ρ*` et la barre est calculé |
| Série (`1/k = 1/k₁ + 1/k₂`), parallèle (`k = k₁ + k₂`), deux barres symétriques, triangle équilatéral, carrés contreventés | aucune source ouverte : des exercices de statique | **dérivé** |

## Ce que fait le code

- **`raideur`** : des `Noeud`s, des `Barre { a, b, ea }`, des `Appui`s (un déplacement imposé sur un axe d'un nœud : zéro pour
  un appui, non nul pour un bord que l'on pousse), des `Charge`s (des forces aux nœuds). Une barre de longueur `L` et de
  direction `e = (dx/L, dy/L)` s'allonge de `δ = e·(u_b − u_a)` et porte `N = EA δ/L` (**positif en traction**) ; sa matrice
  est `(EA/L) g gᵀ` avec `g = (−e, e)`. `resoudre` rend les déplacements, les **réactions** (ce que l'appui exerce sur la
  structure, `K u − f` aux degrés de liberté imposés), l'effort de chaque barre et l'énergie `½ uᵀ K u`. Une donnée impossible
  (indice hors limites, longueur nulle, `ea` nul, négatif ou non fini, coordonnée ou valeur non finie, appui répété) rend
  `DonneeInvalide`.
- **`systeme`** : une **matrice pleine**, la décomposition de Cholesky, après **mise à l'échelle par la diagonale** (chaque
  inconnue ramenée à une raideur un). `n³/3` opérations : quelques milliers d'inconnues au plus.
- Seulement `+ − × ÷` et `sqrt` : le même résultat, bit à bit, sur toutes les machines.

## Les cas d'école

`cargo run --release --example cas_barres` écrit les 45 valeurs (calculée, exacte, erreur relative, statut). La plus grande
erreur relative est de 1,5e-15 ; les tests demandent 1e-12.

| Cas | Valeurs exactes | Statut |
|---|---|---|
| Une barre (`L = 2`, `EA = 3`, tirée de 5) | déplacement `F L/EA = 10/3`, effort 5, réaction −5, énergie 25/3 | lu à la source |
| Deux barres en série (raideurs 2 et 3/2, tirées de 1) | déplacements 1/2 et 7/6 | dérivé |
| Deux barres en parallèle (`EA` = 2 et 3, `L = 2`, tirées de 1) | déplacement 2/5, efforts 2/5 et 3/5 | dérivé |
| Deux barres symétriques 3-4-5 (pieds en (−3, 0) et (3, 0), sommet (0, 4) chargé de (0, −1), `EA = 1`) | effort **−5/8** dans chaque barre, déplacement vertical **−125/32**, horizontal nul, réactions 3/8 et 1/2 | dérivé |
| Triangle équilatéral de côté 1 (`EA = 1` ; nœud 0 fixe, nœud 1 sur rouleau, sommet tiré de 1 selon `x`) | efforts 1/2 (base), −1, +1 ; réactions −1, −√3/2, +√3/2 ; déplacements 1/2 (rouleau), 9/4 et **−√3/12** (sommet) ; énergie 9/8 | dérivé |
| Carré de côté 1 et sa diagonale 0-2 (`EA = 1` ; nœud 0 fixe, nœud 1 tenu en `y`, nœud 3 tiré de 1 selon `x`) | diagonale √2, côté 1-2 : −1 ; déplacements `1 + 2√2`, −1, `2 + 2√2` ; énergie `1 + √2` | dérivé |
| Le même à deux diagonales, nœuds 0 et 1 fixes (hyperstatique) | diagonales `(−4 + 13√2)/23` et `(−4 − 10√2)/23` ; côtés `(−13 + 2√2)/23`, `(10 + 2√2)/23` ; déplacements `(5 + 24√2)/23`, `(−13 + 2√2)/23`, `(18 + 22√2)/23`, `(10 + 2√2)/23` ; énergie `(9 + 11√2)/23` | dérivé |
| Treillis triangulaire infini (`l = 1`, `EA = 1`) | `E* l/EA = (2/√3)` = 1,1547 ; `ν* = 1/3` | lu à la source |

Le treillis est celui d'un **réseau infini** : on le calcule sur l'étoile d'un nœud libre et de ses six voisins, déplacés de la
déformation moyenne (chaque barre de l'étoile compte pour moitié). Un test à part prend un morceau fini du treillis, déplace
son bord d'un champ affine quelconque `u = G x`, et vérifie que l'intérieur suit ce champ et que chaque barre de direction `e`
porte `EA eᵀ G e` (de 2 à 722 inconnues, à 1e-11 près).

## Le mécanisme : le plus petit mode, pas le plus petit pivot

Un **mécanisme** (un carré sans diagonale, une barre non tenue en travers, trop peu d'appuis, un nœud sans barre dont un déplacement n'est pas
imposé) rend la
matrice singulière : **un système singulier ne rend jamais un nombre**, il rend `Mecanisme`. En `f64`, « singulière » demande
une mesure et un seuil.

**Le plus petit pivot ne convient pas.** Mesuré par le prototype de l'étape et rejoué par son juge, sur 20 000 grilles de
barres au hasard par ligne (de 2 × 2 à 6 × 6 nœuds,
`EA = 10^k`, `k` de 0 au contraste ; valides avec trois appuis, mécanismes avec deux) : le plus petit pivot d'un réseau valide
descend avec le contraste des raideurs (2e-3 sans contraste ; 9e-9 à 1e6 ; 1e-11 à 1e9) pendant que celui d'un mécanisme, qui devrait être nul,
monte avec lui (4e-14 sans contraste ; 3e-9 à 1e6 ; 5e-7 à 1e9). Ils se croisent entre 1e6 et 1e7 : au-delà, aucun seuil sur le pivot ne sépare
un réseau valide d'un mécanisme.

**Le plus petit mode convient.** C'est la plus petite valeur propre de la matrice mise à l'échelle, estimée par deux pas
d'itération inverse (le vecteur de départ pèse chaque inconnue par l'inverse de son pivot). Mesuré sur 2 000 réseaux par ligne
(les mêmes grilles ; un mécanisme : un appui en moins, ou un nœud de plus pendu à une seule barre) :

| Contraste des raideurs | 1 | 1e4 | 1e6 | 1e8 | 1e9 | 1e10 | 1e11 | 1e12 | 1e15 |
|---|---|---|---|---|---|---|---|---|---|
| plus petit mode valide | 1,7e-4 | 1,1e-7 | 3,2e-9 | 2,3e-11 | 6,9e-12 | 7,1e-13 | 2,6e-14 | 8,8e-15 | 0 |
| plus grand mode de mécanisme | 5,0e-16 | 5,6e-16 | 4,5e-16 | 5,3e-16 | 4,7e-16 | 5,6e-16 | 4,4e-16 | 4,4e-16 | 5,2e-16 |

Le mode d'un mécanisme reste un bruit d'arrondi, quel que soit le contraste : au plus 6,2e-16 sur ces grilles (poutres de
l'étape 14 comprises), au plus 9e-17 pour des grilles de 12 × 12 à 28 × 28 nœuds. Un relecteur, avec le générateur des tests
(raideurs de `1,5 ± 0,5` fois `10^k`) et un portage Python du code, a trouvé jusqu'à 5,3e-15 pour un contraste de 1e13 à 1e15
(toujours un appui en moins) : ce qui reste est de l'ordre de 1e-16 à 5e-15. **`SEUIL_SINGULIER` = 1e-12** : de 190 à 1 600 fois
ce bruit. Un réseau valide est
accepté tant que son mode dépasse le seuil, et **l'erreur relative de son résultat vaut au plus 2,5e-16 divisé par son mode**
(mesuré sur deux ressorts en série de raideurs 1 et `r`, `r` de 1 à 1e11, sur des consoles de 1 à 600 poutres et sur le toit
de l'étape 14 ; ce n'est pas un théorème : les tests permettent dix fois plus) : trois à
quatre chiffres justes au seuil, sept au moins pour un contraste de 1e6. Un réseau valide refusé (un contraste de plus de 1e10 environ,
ou plus de 800 poutres alignées bout à bout) est si mal conditionné que le calcul ne le distingue plus d'un mécanisme : le
refus est alors la réponse honnête.

## Ce que les tests vérifient

- **`etape_13_solveur.rs`** : Cholesky contre une élimination de Gauss écrite à part (200 matrices de 1 à 30 inconnues), le
  résidu, l'indifférence aux unités (échelles de 1e-6 à 1e6) ; dix matrices singulières écrites à la main et cent au hasard :
  jamais un nombre ; le plus petit mode (valeurs connues, la mise à l'échelle), le seuil à un facteur 4, l'erreur de deux
  ressorts en série sous `2,2e-15 / mode` ; les degrés de liberté imposés, les réactions, l'énergie, les paniques.
- **`etape_13_reseaux.rs`** (cent réseaux au hasard par test, tolérance 2e-11) : la matrice (une barre à la main, symétrique au
  bit près, assemblée à part, sans force pour une translation ou une rotation d'ensemble) ; `K u = f + R`, l'oracle de Gauss,
  l'équilibre des forces et des moments, l'effort recalculé, l'énergie de trois façons ; la superposition, la réciprocité de
  Maxwell, le corps rigide, l'échelle, l'ordre des nœuds et le sens des barres, deux exécutions égales au bit près ; les
  mécanismes à la main et sur 240 réseaux de contraste 2 à 2e15 (un appui en moins, un nœud pendu) ; les données invalides.
- **`etape_13_cas.rs`** : les 45 valeurs à 1e-12, leurs statuts, cinq valeurs redites en clair ; le morceau de treillis ; ni
  fonction interdite ni `HashMap`, le noyau n'importe pas la raideur ; cette section.

## Ce que les tests ne vérifient pas

- Un réseau de plus de 722 inconnues ; un réseau venu d'une colonie ; le temps de calcul.
- Les valeurs « dérivées » ne sont comparées à aucune publication : elles ont été recalculées en fractions exactes par deux
  calculs indépendants du code (celui du prototype, celui du juge), c'est tout.
- Les deux tableaux de mesure ci-dessus viennent des sondes du prototype et du juge (2 000 et 20 000 réseaux par ligne), qui
  ne sont pas dans le dépôt ; les tests en rejouent 240 réseaux, et les chaînes.
- Le seuil est mesuré sur des grilles et des chaînes : un réseau d'une autre famille peut avoir un mode plus petit pour un
  même contraste (il serait refusé, pas faux).
- Windows : le déterminisme repose sur l'absence de fonction de la bibliothèque mathématique, pas sur un essai des deux machines
  avant la CI.

## Les limites

- **Des grandeurs dans la plage normale de `f64`** : une barre plus courte que 1,5e-154 environ (le carré de sa longueur est sous le
  plus petit nombre normal) peut rendre des efforts faux sans refus (un triangle réduit à 2e-162 : 11 % d'écart) ; une raideur
  `EA/L` qui déborde est classée `Mecanisme` ; une raideur ou une charge sous-normale peut rendre des nombres non finis. Rien
  de réaliste n'approche ces bornes, mais elles ne sont pas contrôlées (mesuré par un relecteur, avec un portage Python).
- **Un réseau abstrait, pas un matériau** : ni section, ni module, ni rupture, ni flambement ; le banc ne prédit pas la
  résistance d'un vrai matériau.
- **Petits déplacements, comportement linéaire** : la raideur est celle de la forme de départ. Un vrai mycélium est humide, mou
  et non linéaire.
- **Des barres articulées** : aucune flexion (c'est l'étape 14) ; un réseau peu connecté est un mécanisme.
- **Une matrice pleine** : mémoire en `n²`, temps en `n³` ; le réseau d'une colonie entière demandera une autre méthode.
- **Le treillis de la littérature est un réseau infini** ; un morceau fini chargé par ses bords s'en écarte.

# Les poutres (étape 14, M3)

Cette étape ajoute au calcul de raideur les **poutres à nœuds rigides** (`src/poutres.rs`) : une poutre s'étire (`EA`) **et
fléchit** (`EI`), et un nœud a une rotation que ses poutres partagent. Le solveur est celui de l'étape 13 ; le noyau ne change
pas, et rien n'est relié à la colonie. C'est le modèle d'**Euler-Bernoulli**, linéaire, en petits déplacements, sur un réseau
abstrait : **le banc ne prédit pas la résistance d'un vrai matériau**.

## Les sources, et leur statut

Les statuts sont ceux de l'étape 13 : **lu à la source**, ou **dérivé** (calculé à la main, recalculé en fractions exactes à
part du dépôt).

| Quoi | Source | Statut |
|---|---|---|
| La matrice 6 × 6 de la poutre (ordre `u₁, v₁, θ₁, u₂, v₂, θ₂`) et sa rotation `K = Tᵀ k T` | cours de Kharagpur (NPTEL, *Structural Analysis*, leçon 30 : éq. 30.1a, 30.2 à 30.4, 30.10, et les nombres de l'exemple 30.1) ; MIT 13.122, notes 36 (le bloc 4 × 4 de flexion) ; Politechnika Warszawska FEM1 10B ; CALFEM `beam1e` | **lu à la source** (Kharagpur et MIT relus par le juge de l'étape ; les deux autres par ses lecteurs) |
| La rotation `θ = dv/dx`, positive dans le sens **anti-horaire** | Kharagpur, leçon 27, § 27.2 : les moments et les rotations sont positifs dans le sens anti-horaire | **lu à la source** (relu par le juge) |
| Console : flèche `P L³/(3 EI)`, rotation `P L²/(2 EI)` ; charge répartie : `q L⁴/(8 EI)`, `q L³/(6 EI)` | MIT 1.050 (Bucciarelli), ch. 10, p. 268 ; Felippa, ex. 12.1 | **lu à la source** (par les lecteurs ; non relu par le juge) |
| Poutre sur deux appuis, charge au milieu : `P L³/(48 EI)` | Roylance, MIT 3.11, éq. 7 | **lu à la source** (par les lecteurs ; non relu par le juge) |
| Poutre encastrée aux deux bouts : moments `P a b²/L²` et `P a² b/L²`, donc `P L/8` pour une charge au milieu | Kharagpur, leçon 27, éq. 27.8 | **lu à la source** (relu par le juge) |
| Poutre encastrée aux deux bouts : flèche `P L³/(192 EI)` | aucun texte ouvert | **dérivé** |
| Nid d'abeille, flexion seule : `E₁* = E₂* = (4/√3) (t/l)³ Es = 2,31 (t/l)³ Es`, `ν* = 1` ; hypothèses : `t/l` petit, étirement et cisaillement des parois négligés | MIT 3.054 (Gibson), leçon 4, pages 8, 11, 12 et 15 | **lu à la source** (relu par le juge, sur le texte du PDF) |
| Nid d'abeille, avec l'étirement des parois : `E* = (4/√3) (t/l)³ Es / (1 + 3 (t/l)²)`, `ν* = (1 − (t/l)²)/(1 + 3 (t/l)²)` | aucune source lue ne l'écrit ainsi (Pham et Hütter 2021 donnent le coefficient 3, de seconde main) | **dérivé** (trois calculs en fractions exactes dans ℚ(√3) : un vérificateur, le prototype, le juge) |
| Portiques, toit en poutres, moment au bout | aucune source | **dérivé** |

## Ce que fait le code

- Trois degrés de liberté par nœud, `[u, v, θ]` : l'axe 2 d'un `Appui` est la rotation, celui d'une `Charge` un **moment**
  (anti-horaire positif). `Poutre { a, b, ea, ei }` : `ea` et `ei` strictement positifs (sans flexion, c'est une barre).
- La matrice de la poutre dans son repère, avec `a = EA/L` et `b = EI/L³` : `a` et `−a` pour l'étirement ; `12b`, `6bL`,
  `4bL²`, `2bL²` pour la flexion (le tableau complet est dans `src/poutres.rs`). Dans le repère du réseau : `K = Tᵀ k T`,
  `T = diag(R, R)`, `R = [[c, s, 0], [−s, c, 0], [0, 0, 1]]`, où `c = dx/L` et `s = dy/L` : aucune fonction trigonométrique.
- `resoudre` rend les déplacements, les réactions (forces et moments), l'énergie, et pour chaque poutre ses six **efforts
  d'extrémité** dans son repère, `[N_a, V_a, M_a, N_b, V_b, M_b]` : ce que les nœuds exercent sur elle ; `N_b` est l'effort
  normal, positif en traction. Une console encastrée en `a` et chargée de `P` en travers au bout a `[0, −P, −P L, 0, P, 0]`.
- **La solution est exacte aux nœuds** pour une rigidité constante par poutre et des charges aux nœuds (la flèche exacte est
  un polynôme de degré trois) : une seule poutre suffit pour une console, mais il faut **un nœud à chaque charge** ; une
  charge répartie se donne par ses charges nodales cohérentes (`q L/2` et `± q L²/12`).

## Les cas d'école

`cargo run --release --example cas_poutres` écrit les 61 valeurs. La plus grande erreur relative est de 3e-15, sauf le module
du nid d'abeille (1,1e-13 à `t/l` = 0,02 : il sort d'une soustraction qui perd un facteur `1/(8 (t/l)²)` environ) ; les tests demandent 2e-12.
Partout `EA = 5` et `EI = 3`, sauf mention.

| Cas | Valeurs exactes | Statut |
|---|---|---|
| Console (`L = 2`, `P = 7` au bout) | flèche `P L³/(3 EI)` = 56/9, rotation `P L²/(2 EI)` = 14/3 | lu à la source |
| | moment d'encastrement `P L` = 14, efforts `[0, −7, −14, 0, 7, 0]`, énergie 196/9 ; dressée vers le haut et poussée vers la gauche : la même, rotation **positive** | dérivé |
| Console étirée de 7 | allongement `F L/EA` = 14/5, effort normal 7 | lu à la source |
| Console, moment 7 au bout | flèche `M L²/(2 EI)` = 14/3, rotation `M L/EI` = 14/3 | dérivé |
| Console, charge répartie `q = 7` | flèche `q L⁴/(8 EI)` = 14/3, rotation `q L³/(6 EI)` = 28/9 | lu à la source |
| Poutre sur deux appuis (`L = 4`, `P = 7` au milieu) | flèche `P L³/(48 EI)` = 28/9 | lu à la source |
| | rotation des appuis `P L²/(16 EI)` = 7/3, moment au milieu `P L/4` = 7 | dérivé |
| Poutre encastrée aux deux bouts (`L = 4`, `P = 7` au milieu) | moments d'encastrement `P L/8` = 7/2 | lu à la source |
| | flèche `P L³/(192 EI)` = 7/9, énergie 49/18 | dérivé |
| La même, la charge au quart (`a = 1`, `b = 3`) | moments `P a b²/L²` = 63/16 et `P a² b/L²` = 21/16 | lu à la source |
| | flèche `P a³ b³/(3 EI L³)` = 21/64, réaction 189/32 | dérivé |
| Poutre sur deux appuis (`L = 3`, `EI = 1`), moment 2 à un bout | rotations `M L/(3 EI)` = 2 et −1 : **ce n'est pas un mécanisme** | dérivé |
| Portique en L (montant de 3, traverse de 4, bout chargé de 7) | coin : 42, −21/5, rotation −28 ; bout : −7469/45, rotation −140/3 ; moment d'encastrement 28 ; énergie 52283/90 | dérivé |
| Portique à deux montants (3, 4, 3 ; pieds encastrés ; poussé de 7) | nœud poussé : 298137/50635, 567/494, −371427/202540 ; moments aux pieds 821121/101270 et 530649/101270 ; énergie 2086959/101270 | dérivé |
| Toit 3-4-5 de l'étape 13, en poutres (`EA = EI = 1`, pieds articulés) | flèche −3125/854, effort −250/427 | dérivé |
| Nid d'abeille infini, `t/l` = 0,02 ; 0,1 ; 0,3 | `E*/Es = (4/√3) (t/l)³ / (1 + 3 (t/l)²)`, `ν* = (1 − (t/l)²)/(1 + 3 (t/l)²)` | dérivé |

**Une poutre très souple en flexion rend les barres ; une poutre très raide ne les rend pas.** Le toit 3-4-5 a, en barres, une
flèche de −125/32 et un effort de −5/8. En poutres, le nœud rigide du sommet y ajoute la flexion : la flèche et l'effort sont
divisés par `1 + 27 EI/(400 EA)`. Quand `EI` tend vers zéro on retrouve les barres (à 7e-8 près pour `EI/EA` = 1e-6) ; quand
`EI` grandit, le toit ne bouge plus : un réseau à nœuds rigides et à poutres très raides n'est pas un treillis articulé.

## Le nid d'abeille

Le réseau de la littérature est un **réseau infini** d'hexagones réguliers, de parois de longueur `l` et d'épaisseur `t`
(`EA = Es t`, `EI = Es t³/12` par unité de profondeur). Sa cellule a deux nœuds et trois parois : on la calcule sur l'étoile
d'un nœud libre et de ses trois voisins, déplacés de la déformation moyenne sans tourner. C'est exact pour le réseau infini
(chaque paroi est un axe de symétrie : aucun nœud ne tourne ; les trois voisins sont les images les uns des autres), et le
calcul du juge en fractions exactes sur la cellule périodique complète (rotations et décalage libres) donne les mêmes constantes.
Le module vient de trois énergies : `E* = C₁₁ − C₁₂²/C₂₂`, `ν* = C₁₂/C₂₂`.

| `t/l` | `E*/Es` calculé | écart à la formule avec étirement | écart à la formule publiée (flexion seule) | `ν*` |
|---|---|---|---|---|
| 0,02 | 1,845306e-5 | 1,1e-13 | 0,12 % | 0,998402 |
| 0,1 | 2,242137e-3 | 2e-16 | 2,9 % | 0,961165 |
| 0,3 | 4,909750e-2 | 9e-16 | 21 % | 0,716535 |

- **La formule publiée est retrouvée dans ses hypothèses** : elle néglige l'étirement des parois, et le calcul s'en écarte de
  `3 (t/l)²/(1 + 3 (t/l)²)`, ni plus ni moins ; avec des parois dix mille fois plus raides en étirement, le calcul la rend à
  `3 (t/l)²/10⁴` près, et `ν* = 1` de même.
- **La formule avec étirement est dérivée, pas lue** : elle est exacte pour des poutres d'Euler-Bernoulli à nœuds ponctuels.
  Les corrections de **cisaillement** des parois (un terme de plus au dénominateur, sur lequel deux sources ne s'accordent
  pas : 5,4 + 1,5 ν ou 5,4 + 2,4 ν) ne sont pas faites, et aucune n'entre dans un test.
- La densité relative `(2/√3) (t/l)` du cours ne compte pas le recouvrement des parois aux nœuds (2,9 % d'écart à `t/l` = 0,1) :
  elle ne sert à aucun test.
- **Un panneau fini n'est pas le réseau infini** : le prototype de l'étape a mesuré un panneau de `k × k` cellules serré
  entre deux plaques : +26 % (3 × 3), +8 % (6 × 6), +5 % (10 × 10) à `t/l` = 0,02. Cette mesure n'est pas rejouée par les tests.

## Ce que les tests vérifient

- **`etape_14_cas.rs`** : la matrice (la poutre horizontale à la main, à l'égalité ; l'inclinée 3-4-5 en fractions ; le montant
  de l'exemple 30.1 de Kharagpur aux trois chiffres imprimés, avec son signe ; symétrique au bit près ; aucune force pour une
  translation ou une rotation d'ensemble) ; les 61 valeurs à 2e-12, neuf redites en clair ; le nid d'abeille pour sept `t/l` de
  0,001 à 0,3 (la formule avec étirement à 1e-9, l'écart à la formule publiée, les parois presque inextensibles, l'isotropie) ;
  ni fonction interdite ni `HashMap` ; cette section.
- **`etape_14_reseaux.rs`** (cent réseaux au hasard par test, tolérance 2e-11) : `K u = f + R`, l'oracle de Gauss, l'équilibre
  des forces **et des moments**, du réseau et de chaque poutre, l'effort normal recalculé, l'énergie de trois façons (dont
  `N² L/(2 EA) + L (m_a² + m_a m_b + m_b²)/(6 EI)`) ; la superposition, Maxwell entre forces et moments, le corps rigide
  (translation et rotation), l'échelle, l'ordre et le sens des poutres, deux exécutions égales au bit près ; les mécanismes
  (trop peu d'appuis, un nœud sans poutre, une console de 1 à 100 poutres sans encastrement, 200 réseaux de contraste 2 à 2e12
  avec un appui en moins) et ce qui n'en est pas (le carré de poutres, la console de 300 poutres, à `2,2e-15 / mode` près) ;
  le toit pour `EI/EA` de 1e-9 à 1e9 ; les données invalides.

## Ce que les tests ne vérifient pas

- Le cisaillement des parois, le flambement, une section qui varie le long d'une poutre, une charge entre deux nœuds.
- Un réseau de plus de 903 inconnues ; un nid d'abeille fini ; le module de cisaillement du nid d'abeille.
- Les formules « lues par les lecteurs » (MIT 1.050, Felippa, Roylance) n'ont pas été relues par le juge ; le calcul les retrouve.

## Les limites

- **Euler-Bernoulli** : pas de déformation de **cisaillement** ; elle croît comme le carré de l'élancement : environ 0,8 `(h/L)²`
  de la flexion pour une console, 3 `(h/L)²` pour une paroi tenue aux deux bouts comme celles du nid d'abeille (2,9 % à `t/l` = 0,1,
  26 % à 0,3).
- **Petits déplacements, comportement linéaire, nœuds ponctuels et parfaitement rigides.** Un vrai mycélium est humide, mou et
  non linéaire.
- **Le nid d'abeille de la littérature est un réseau infini**, et sa formule simple vaut pour `t/l` petit.
- **Une longue file de poutres alignées est mal conditionnée** (le plus petit mode d'une console de `n` poutres décroît comme
  `1/n⁴`) : au-delà de 800 environ, elle est refusée. La solution étant exacte aux nœuds, une poutre droite se maille d'un seul
  élément.
- **Des longueurs dans la plage où `L³` est un nombre normal de `f64`** (de 3e-103 à 5e102 environ) : plus courte, une poutre peut
  rendre une flexion fausse sans refus (8 % à 3e-108) ; plus longue, elle est classée `Mecanisme`. Rien de réaliste n'approche ces
  bornes, mais elles ne sont pas contrôlées (mesuré par un relecteur, avec un portage Python).
- **Une matrice pleine** : quelques milliers d'inconnues au plus.

# La raideur d'une colonie (étape 15, M3)

**Ce nombre dépend du choix des mors.** L'étape tire d'une colonie simulée un **réseau de poutres** (`src/reseau.rs`), tient
les nœuds d'un bord, pousse ceux du bord d'en face et lit la **raideur** `K` : la force qu'il faut pour un déplacement donné. Un
mors est ici **une colonne de cases** ; une bande de deux à cinq colonnes donne un `K` de 1 à 15 fois plus grand (mesuré, voir
plus bas), et rien ne dit qu'une largeur est plus juste qu'une autre. D'une graine à l'autre, le même scénario donne des `K` de
0,0022 à 0,53 µN par case (mesuré sur la colonie de démonstration : graines 1 à 120, de 40 à 100 pas de 10 en 10, soit 840 essais, dont
169 traversent la boîte avec au plus 1 000 nœuds ; 606 ne la traversent pas encore et 65 dépassent le plafond ; d'autres graines ou
d'autres pas peuvent sortir de cette fourchette). Le banc **ne prédit pas la résistance d'un vrai matériau** : il calcule la raideur du réseau qu'il a
simulé, avec des raideurs d'hyphe que l'appelant donne. **Aucune raideur de colonie n'est publiée** à cette échelle
(une colonie seule, poussée d'une spore ; une recherche du 17/12/2026 n'en a trouvé aucune) : il n'y a rien à
reproduire, et aucun nombre de cette étape n'est « lu à la source » en tant que raideur de colonie. Des modules de
**mycélium pur** sont publiés, à une autre échelle : une mousse de 30 à 50 kg/m³, essayée en traction et en
compression, a un module de 600 à 2 000 kPa, qui varie comme le carré de sa densité (Islam et coll. 2017,
*Scientific Reports* 7:13070) ; des films de *Schizophyllum commune*, 0,47 GPa en traction (Appels et coll. 2020,
*Communications Biology* 3:334). Ce sont des matériaux de quelques centimètres, faits de milliers de colonies mêlées
et séchés : le banc ne s'y compare pas. Le solveur est celui des
étapes 13 et 14 ; **le noyau ne change pas** (aucun champ, aucun accesseur : les empreintes sont celles du dépôt).

## Les nombres, et leur statut

**Lu à la source** : le nombre est dans un texte relu. **Calculé** : tiré d'un nombre lu par un calcul écrit, sans mesure
publiée. **Choix** : décidé par ce banc. **Dérivé** : calculé à la main ou en fractions exactes, sans source publiée.

| Quoi | D'où | Statut |
|---|---|---|
| `EI` = 18,3 µN·µm² : la raideur en flexion d'une hyphe d'*A. niger* (22 hyphes, une culture, paroi seule) | Brinkmann et coll. 2024, *Frontiers in Bioengineering and Biotechnology*, §3.3, fig. 9E | **lu à la source** (par un lecteur et un vérificateur du pilote ; ni le prototype ni le juge ne l'ont relu ; le supplément n'est lu par personne) |
| `EA` ≈ 22,9 µN : la raideur axiale | le module de la flexion (10,1 MPa, §4 de l'article) **pris isotrope**, fois l'aire de la paroi `π(1,4² − 1,113²)` µm² ; l'article ne donne **aucune** raideur axiale | **calculé** : une extrapolation, pas une mesure de l'article |
| Une case = 7 µm (donc `EI` = 18,3/49 = 0,3735 µN·case²) | M2 | **choix** |
| La règle de contact : une pointe anastomosée est reliée au point le plus proche du segment visé, par une poutre de mêmes `EA` et `EI` | aucune : le noyau ne crée aucun segment pour une anastomose | **choix** |
| Les mors : une colonne de cases par bord, les trois degrés de liberté de chaque nœud imposés | aucune | **choix** (le nombre en dépend) |
| `COURT` = 0,01 case (0,07 µm) : la longueur sous laquelle une poutre est fondue | la mesure ci-dessous | **choix** (il change `K` de quelques millièmes) |
| `K` de la colonie de démonstration : 0,0752 µN par case, soit 0,0107 N/m | ce banc | **calculé** ; aucune raideur de colonie n'est publiée à cette échelle |
| Les raideurs exactes des neuf colonies faites à la main (voir plus bas) | fractions exactes, calculées à part du dépôt par deux solveurs écrits séparément (le prototype, le juge) ; le Z et le pont qui porte aussi par une autre méthode (les forces, sans matrice de raideur) | **dérivé** |

## Ce que fait le code

- **Le réseau** (`extraire`). Une colonie est un **arbre** : les nœuds sont les extrémités de segments **égales bit à bit**
  (une ramification naît au bout du segment de sa mère), une poutre par segment, `EA` et `EI` **uniformes** (`Hyphe`). Il
  prend des segments, pas une simulation : les tests le nourrissent de colonies faites à la main.
- **Les contacts** (`contacts`). Une anastomose ne crée aucun segment : le noyau arrête l'apex près d'un segment étranger et
  ne dit pas lequel. On **rejoue sa recherche** : le même `Index`, rempli dans le même ordre, interrogé juste après chaque
  segment avec les mêmes réglages et la même règle de l'obstacle (`segment_libre`). Ce sont les mêmes appels sur les mêmes
  données : le rejeu est égal au noyau par construction, et les tests le recomptent. « Inactif » n'est pas « anastomosé » (un
  mur arrête aussi des pointes) : c'est la recherche qui les sépare. **Aucun accesseur du noyau n'est nécessaire.**
- **La coupe et le pont.** Le segment visé est **coupé** au point le plus proche de la pointe (un nœud de plus, deux poutres
  alignées : exact pour un segment droit) et un **pont** relie ce point à la pointe. Une pointe qui se projette au-delà d'un
  bout du segment est reliée à ce bout, sans coupe ; plusieurs coupes d'un segment sont rangées le long du segment.
- **La fonte** (`COURT`). Une poutre plus courte que 0,01 case est fondue : ses deux nœuds n'en font plus qu'un. Pour un
  pont, **la pointe rejoint son point d'arrivée** (l'hyphe visée reste droite) ; ailleurs le nœud le plus récent rejoint le
  plus ancien (un point de coupe rejoint le bout du segment). On recommence tant qu'une poutre est trop courte : le réseau
  rendu n'en a aucune. Une pointe **sur** le segment visé ne laisse pas de pont : c'est le cas limite.
- **L'essai** (`pousser`). Deux **mors** rigides : les nœuds de la colonne (ou de la ligne) de cases du bord `de` sont
  encastrés (un nœud `(x, y)` est dans la case `(⌊x⌋, ⌊y⌋)`, la règle du plancher de M0) ; ceux du bord `vers` sont déplacés
  de `delta` selon l'axe qui joint les deux bords, l'autre translation et la rotation à zéro. `K = F/δ`, où `F` est la somme
  des réactions du mors déplacé selon cet axe ; l'énergie est `½ K δ²` ; chaque poutre a ses efforts et son énergie. **Une
  colonie qui ne traverse pas a `K = 0`**, sans calcul et sans erreur.
- **Les refus** (`ErreurReseau`), jamais un nombre à la place : `DonneeInvalide` (`ea`, `ei` ou `delta` qui n'est pas un
  nombre normal ; une coordonnée de plus de 1e50 ; un segment nul ; un contact hors liste ; deux bords qui ne sont pas
  opposés ; une poutre dont le cube de la longueur sort de la plage normale ; un résultat qui déborde ou s'efface),
  `TropGrand` (plus de `INCONNUES_MAX` = 3 000 degrés de liberté, soit 1 000 nœuds, pour une colonie qui traverse),
  `Mecanisme` (celui de `poutres::resoudre`).
- Seulement `+ − × ÷`, `sqrt`, `floor`, `clamp` : le même résultat, bit à bit, sur toutes les machines.

## Les mesures

Mesuré par le prototype, puis refait par le juge sur d'autres graines (les nombres sont ceux du juge, sauf mention).

**Le rejeu de la recherche du noyau.** Autant de contacts que le compteur `anastomoses()` : 330 colonies sur 330 pour le
prototype (onze scénarios, graines 1 à 30) ; pour le juge, 240 sur 240 (sept scénarios aux graines 31 à 60, cinq moules aux
graines 31 à 36 : 320 000 anastomoses) et 1 080 sur 1 080 sur des boîtes à nous (un mur d'une case ou des piliers, des rayons
de 0,5 à 3,5, des délais de 0, 1 et 10, avec et sans thigmotropisme). **La règle de l'obstacle ne change rien aux réglages de
M2** (un mur d'au moins une case est plus épais que le rayon de 0,5) ; elle compte dès que le rayon dépasse l'épaisseur d'un
mur : sans elle, le compte est faux pour 15 de ces 1 080 colonies, toutes à un rayon d'au moins 1 et un délai de 10.

**La fonte.** 93 colonies de la petite boîte (30 × 20, graines 1 à 120, de 40 à 100 pas) qui traversent avec au plus 1 000
nœuds. Sans fonte, **22 sont refusées** comme mécanismes (une pointe à 1e-16 d'une hyphe : la plus courte poutre) ; avec
`COURT` = 0,001, une ; avec 0,003, aucune ; avec **0,01, aucune, et un plus petit mode d'au moins 1,8e-9** (le seuil
du refus est 1e-12). Le choix compte : `K` change d'au plus 3e-3 entre `COURT` = 0,01 et 0,03, et de 1e-2 à 0,1. La règle
« le plus ancien nœud reste » du prototype pliait l'hyphe visée de moins de 0,01 case sous une pointe trop proche : `K` en
changeait jusqu'à 4e-4 (4,5e-6 plus bas pour la graine 8 à 50 pas) ; la règle retenue garde l'hyphe droite.

**La largeur des mors** (`K` en µN par case pour des mors de 1, 2, 3, 4 et 5 colonnes) : graine 42 à 60 pas, 0,0752 ; 0,1057 ;
0,1328 ; 0,1510 ; 0,1613. Graine 8 à 100 pas : 0,00569 ; 0,00570 ; 0,0512 ; 0,0566 ; 0,0703. Graine 38 à 100 pas : 0,0205 ;
0,144 ; 0,262 ; 0,281 ; 0,310. Graine 59 à 100 pas : 0,00782 ; 0,0143 ; 0,0234 ; 0,0515 ; 0,0775. Une bande plus large tient
des nœuds du corps de la colonie (la spore est à 2,5 cases du bord). **Une colonne** est celle de `piece::traversee` :
`K > 0` exactement quand la colonie traverse.

**« Traverse » et `piece::traversee`.** Au moins un nœud dans chaque mors, contre un chemin de cases occupées d'un bord à
l'autre : aucun désaccord sur 9 960 comparaisons du prototype (les six scénarios de la page, la petite boîte pas à pas) ni sur
les 300 des tests. C'est attendu (la colonie est d'un seul morceau, et un segment qui touche une colonne y a un bout), mais ce
n'est pas un théorème : un nœud posé exactement sur une ligne de la grille, ou déplacé par la fonte, peut faire exception.

**Le solveur plein** (prototype ; une chaîne de poutres, ordre de grandeur) : 100 nœuds, 6 ms et 4 Mo ; 300 nœuds, 0,12 s et
18 Mo ; 1 000 nœuds, 4,2 s et 154 Mo ; 1 500, 14 s et 335 Mo. D'où le plafond de 1 000 nœuds. Une colonie de la petite
boîte le dépasse souvent avant 100 pas (37 états sur 130), et celles de la boîte de la page bien avant de traverser.

**La précision.** Les colonies à la main sont exactes à 4e-15 près. Une colonie simulée est mal conditionnée : son plus petit
mode (voir `systeme`) va de 1,8e-9 à 1e-5 environ (93 colonies) ; la même colonie calculée dans un autre ordre (les bords échangés,
les nœuds à rebours) rend `K` à 2e-7 près au pire (120 graines). **Six à sept chiffres**, pas quinze.

**La raideur d'une colonie qui pousse** (petite boîte, graine 8, `EA` = 22,9 et `EI` = 18,3/49) :

| Pas | 10 à 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|
| Nœuds, contacts, ponts | 33 à 141 | 174, 2, 2 | 178, 4, 3 | 188, 8, 7 | 195, 10, 9 | 196, 10, 9 | 203, 13, 12 | 213, 14, 13 |
| `K` (µN par case) | 0 | 4,812532e-3 | 4,970316e-3 | 5,034065e-3 | 5,049704e-3 | 5,049704e-3 | 5,542710e-3 | 5,685604e-3 |

Zéro tant que la colonie ne touche pas le bord droit (vers le pas 34), puis **croissante** ; sans les ponts elle reste à
3,389775e-3 (+68 % avec eux à 100 pas). Retirer une poutre n'élève jamais `K` : c'est un théorème. Ajouter un contact, ou
dix pas de croissance, ne l'abaisse pas non plus tant que la fonte ne déplace que des pointes : sur 68 états de 120 graines,
la plus forte baisse est de 6e-9, la précision du calcul.

## Les cas exacts

`cargo run --release --example colonie_raideur` écrit les nombres de la colonie de démonstration (graine 42, 60 pas : 79
segments, 85 nœuds, 90 poutres dont 6 ponts, `K` = 0,0752 µN par case) avec le statut de chacun et, avec un dossier,
`etape-15-raideur.png`. Les neuf colonies à la main des tests (`EA` = 5, `EI` = 3, des coordonnées exactes en `f64`) :

| Colonie | `K` exact |
|---|---|
| Une hyphe droite en quatre segments inégaux, de longueur 4 | `EA/L` = 5/4 |
| Deux hyphes droites en parallèle | `2 EA/L` = 5/2 |
| La chaîne et une branche libre (une console de deux poutres) | 5/4 : la branche ne porte rien |
| Une poutre inclinée 3-4-5 d'un mors à l'autre | `EA c²/L + 12 EI s²/L³` = 1701/3125 |
| Une hyphe en Z (traverses de 1, montant de 2 qui fléchit) | 1260/1399 |
| Une boucle fermée par un pont de 0,25 | 5/2, contre 5/4 sans le contact |
| Une échelle : un segment coupé aux 2/5, un pont vertical qui ne porte rien | 5/2 |
| Un pont qui porte (vertical, de 2, en flexion) | 8459601460/5420380133 ≈ 1,5607, contre 5/4 sans le contact |
| La même échelle, la tige finissant sur la première hyphe | 5/2, sans pont |

Et un cadre de 40 × 25 nœuds (le plafond) : 25 rangées de `EA/39`, soit 125/39, les montants ne portant rien.

## Ce que les tests vérifient

- **`etape_15_cas.rs`** : les neuf colonies (nœuds, poutres, ponts comptés sur le dessin ; `K` exact avec et sans contacts ;
  six valeurs redites ; pour la poutre inclinée, les déplacements, les réactions des deux mors, les six efforts et l'énergie) ;
  la coupe au point le plus proche, le pont (de ce point à la pointe, ou du bout visé), deux contacts dans le désordre, les
  nœuds partagés bit à bit ; la fonte (une pointe à 1/256 et à 1/32, une coupe à 1/256 d'un bout, un segment de 1/256, une
  fonte en cascade, la longueur `COURT` tout juste) ; les mors (colonne ou ligne, les deux sens, le dernier nombre avant la
  colonne suivante, les nœuds hors de la boîte) ; une colonie qui ne traverse pas.
- **`etape_15_limites.rs`** : les refus (chaque donnée, à chaque place), les grandeurs hors de la plage normale, le plafond
  (un cadre de 1 000 nœuds passe, 4 s ; 1 001 sont refusés ; il ne compte que si la colonie traverse), ni fonction interdite
  ni `HashMap`, le noyau ne connaît pas le réseau, cette section.
- **`etape_15_invariants.rs`** (les neuf colonies et deux simulées) : la poussée linéaire en `delta` (de −2,5 à 1e6) ;
  `½ K δ²` et la somme des énergies des poutres ; l'équilibre des réactions des mors ; `EA` et `EI` fois 3 donnent `K` fois 3
  et les mêmes déplacements ; `K` ne change ni quand on tient l'autre bord, ni par le miroir, la transposée, l'ordre des
  segments ou leur sens ; **retirer un pont n'élève jamais `K`**, ajouter un contact ne l'abaisse pas ; deux exécutions
  égales au bit près.
- **`etape_15_colonie.rs`** : les contacts rejoués sont les anastomoses du noyau (65 colonies, 39 780 contacts) et, pour les
  six scénarios de la page et un mur d'une case à un rayon de 1,5, exactement ceux d'une recherche refaite sans index (le plus
  proche, le plus ancien à distance égale, aucun obstacle entre les deux) ; « traverse » s'accorde avec `piece::traversee`
  (300 comparaisons) ; la courbe de `K` ne baisse pas ; l'exemple (chaque ligne du rapport avec son statut, l'image).

## Ce que les tests ne vérifient pas

- Que la raideur d'une colonie ressemble à celle d'un vrai mycélium : rien ne la compare à une mesure.
- Une colonie de plus de 1 000 nœuds ; le temps de calcul ; Windows (rien n'y a tourné avant la CI).
- Les **valeurs exactes** ne viennent que de ce banc : aucune n'est comparée à une publication.
- Le rejeu après un changement du noyau : il **copie** la règle du noyau (`Index`, rayon, délai, obstacle) ; il ne lit pas un
  état, il le refait. Les tests le comparent au noyau sur les scénarios cités seulement.
- Les nombres d'une colonie simulée (`K` de la démonstration, de la courbe) sont ceux que ce code rend : ils figent le
  calcul, ils ne le prouvent pas.
- Le binaire de l'exemple (ses arguments, son code de sortie) : les tests appellent ses fonctions.
- Le cisaillement, une section ou des raideurs qui varient d'une hyphe à l'autre.

## Les limites

- **Un modèle à nous, pas une raideur de matériau.** `K` dépend de `EA` et `EI` donnés (**uniformes**, alors que la paroi
  vieillit : Brinkmann et coll., fig. S4), de la règle de contact (un pont de même raideur, alors qu'une vraie anastomose
  fond les parois), des mors et de la fonte.
- **Euler-Bernoulli pour des poutres trapues** : un segment fait 0,76 à 0,91 case, soit 5 à 6 µm, pour une hyphe de 2,8 µm
  de diamètre (un élancement de 2). Le cisaillement n'est pas compté ; son ordre de grandeur (3 (h/L)² de la flexion pour une
  section rectangulaire tenue aux deux bouts, d'après la relecture de l'étape 14, non refait ici ni calculé pour une paroi
  annulaire) est de plusieurs dizaines de pour cent. **Un arbre plus des ponts** : les boucles ne viennent que de la règle de
  contact.
- **De petites colonies** : au plus 1 000 nœuds (`INCONNUES_MAX`) ; au-delà `TropGrand`. Un gradient conjugué est une suite
  possible, pas cette étape. En deux dimensions, petits déplacements, comportement linéaire.
- **Des grandeurs dans la plage normale de `f64`** : `ea`, `ei` et `delta` normaux, des coordonnées de moins de 1e50, des
  longueurs dont le carré (pour `extraire`) et le cube (pour `pousser`) sont normaux. Un résultat qui déborde ou s'efface est
  **refusé** : `delta` = 1e300 avec `EA` = 1e10 rendrait `NaN`, `delta` = 1e-300 avec `EA` = 1e-100 rendrait zéro. C'est aussi
  le sort d'un réseau fait à la main en deux morceaux, un par mors : sa force est nulle. Avec `delta` = 1, de `EA` = 1e-250
  à 1e300, le calcul est juste à 2e-15 près (mesuré par le prototype ; les tests rejouent les deux bouts de la plage).
- **Six à sept chiffres** pour une colonie simulée (voir « La précision ») ; un réseau dont le plus petit mode tombe sous
  1e-12 est refusé comme mécanisme, même valide.

# Les lectures de la page (étape 16)

**Rien de la simulation ne change.** L'étape donne à la page trois lectures de plus, en lecture seule : le pas de
naissance de chaque segment, l'hyphe qui l'a laissé et la position de chaque pointe vivante. La page pourra en tirer
l'âge d'un segment, son flux (le nombre de segments de son sous-arbre, qu'elle refera depuis l'hyphe de chacun) et ses
pointes ; elle ne les emploie pas encore. L'état, l'écriture canonique, les empreintes et le résultat des 18
exportations d'avant sont ceux de l'étape 15.

## Ce qui est exposé

- **Le noyau** : `Simulation::etat_des_pointes(&self)` rend un itérateur (sans allocation) d'`EtatPointe { id, x, y,
  actif }`, un par apex, dans l'ordre des identifiants (0, 1, 2…, sans trou : aucun apex n'est retiré). Un apex
  anastomosé ou arrêté par un obstacle reste, avec `actif` à faux : il y a `1 + ramifications()` états, et les vivants
  sont les `pointes()`. Ni la direction ni la mémoire de glissement d'un apex ne sortent.
- **La vitrine** : `mycelium_segment_temps(i)` (le pas de naissance, à partir de 1), `mycelium_segment_apex(i)`
  (l'identifiant de l'apex, à partir de 0) et `mycelium_pointe(i, k)` (`k` = 0 pour `x`, 1 pour `y` de la `i`-ième
  pointe **vivante**, dans l'ordre des identifiants ; `mycelium_pointes()` en donne le nombre). Hors de portée (`i` trop
  grand, `k` plus grand que 1) et avant tout démarrage : `NaN`, comme `mycelium_segment`.
- **Les deux entiers sont rendus en `f64`** : 0 est un identifiant d'apex valide, aucun entier ne reste libre pour dire
  « hors de portée », et la règle du module est déjà « hors de portée : `NaN` » (`mycelium_obstacle` rend ses entiers de
  même) ; un entier de moins de 2^53 est exact en `f64`.

## La position d'une pointe

Un apex ne bouge qu'en laissant un segment, qui part de là où il était et au bout duquel il arrive. Sa position est donc
le bout `(x1, y1)` de **son dernier segment** ou, s'il n'en a laissé aucun, **le point où il est né** : la spore (au
centre de sa case) pour l'apex 0 ; pour un autre, le bout du segment que sa mère vient de laisser (ramification), ou la
position de sa mère si elle vient de s'arrêter contre un obstacle (naissance de contact, deux branches au plus). Un apex
bloqué (par le bord, par un mur sous `thigmotropisme 0`, ou faute de substrat) garde sa place ; un apex anastomosé reste
au bout de son dernier segment. Les tests le vérifient à chaque pas, en comparant l'état d'après à celui d'avant, contre
les segments et les compteurs du noyau ; sur leurs parcours, chacun des six cas se présente (sur 6 scénarios et 8
graines, le juge en a compté 92 382 pas avancés, 2 001 anastomoses, 42 190 pas bloqués, 69 arrêts, 4 643 naissances par
ramification et 138 de contact).

## Ce que ça coûte

`mycelium_pointe` parcourt les apex à chaque appel : lire toutes les pointes d'une image coûte le produit du nombre de
pointes par celui des apex. Mesuré sous Node 20 (VM partagée, médiane de 200 lectures de toutes les pointes, `x` et `y`) :
4 µs pour `mur` (graine 1, 350 pas : 15 pointes), 50 à 60 µs pour `libre` (graine 1, 130 pas : 227 pointes sur 342
apex), et 0,3 ms au pire trouvé (`libre`, graine 12, 264 pas : 384 pointes sur 1 020 apex, le plus grand produit des six
scénarios pour les graines 1 à 20 et les pas 1 à 400). Lire les coordonnées de tous les segments, ce que la page fait
déjà, coûte davantage. **Aucun cache** : sans mesure qui le demande, le plus simple.

## Ce que les tests vérifient

- **`etape_16_noyau.rs`** : un seul état au départ, sur la spore ; à chaque pas (6 scénarios, 5 graines, jusqu'à 40 pas
  après le pas de référence) le nombre, l'ordre et les vivants, et la règle de position ci-dessus ; la lecture ne change
  ni l'écriture canonique ni l'empreinte (comparées à une simulation jumelle jamais lue).
- **`etape_16_vitrine.rs`** : les trois lectures contre `Simulation`, au bit près (6 scénarios, 2 graines, 6 moments,
  dont le pas 1100, où plus aucune pointe ne vit) ; `NaN` au premier indice de trop, bien au-delà et pour `k` de 2, jamais
  au dernier indice valide ; une lecture complète à chaque pas ne change pas l'empreinte.
- **`etape_16_bornes.rs`** : les bornes que la page atteint (les pas 200 et 3000 en plus, et `terrain`, graine 6, au pas
  1100 : des pointes vivantes d'identifiant au-delà de 1000, des segments nés après le pas 1023) ; après les lectures de
  chaque moment, l'empreinte et la durée inchangées, même sans pointe vivante ; l'accesseur contre le noyau jusqu'au pas
  3000 (`1 + ramifications()` états, chaque apex au bout de son dernier segment).
- **`etape_16_artefact.rs`** et `tests/etape_16/pointes-wasm.mjs` : le module (les 21 exportations, leurs signatures, `NaN`
  avant tout démarrage), puis, sous Node, les trois lectures égales au bit près à celles du code natif ; et, jamais
  ignoré, que le module a les trois lectures si et seulement si `etape-16` est active.
- Trois tests des étapes d'avant changent, et eux seuls : le compte des 18 exportations (`etape_11_artefact.rs`, non
  compilé avec `etape-16`), les exportations que `app.js` doit employer (`etape_4_artefact.rs` : trois noms réservés à la
  page suivante) et l'accesseur du noyau (`etape_15_limites.rs` : il ne refuse plus que celui qui écrirait).

## Ce que les tests ne vérifient pas

- Que la page emploie ces lectures : elle ne le fait pas encore.
- Les octets du module : ils peuvent changer avec une ligne de `src/*.rs` qui déplace un message de panique compilé dans le
  module (son numéro de ligne y est), et changent avec les fonctionnalités de `default`. Ce qui est figé, c'est le nom, la signature et le résultat de chaque
  exportation ; le module se reconstruit après la dernière modification de `src/` et de `Cargo.toml`.
- Les lectures avant tout démarrage en natif (l'état global est déjà posé par les autres tests) : seul le module neuf le
  montre.
- Windows, un navigateur, et des colonies plus grandes que celles mesurées (lire toutes les pointes y coûte le produit du
  nombre de pointes par celui des apex).

# La raideur selon la densité (étape 17, M4)

L'étape 17 lit, pour beaucoup de colonies simulées (des graines, des durées), **deux nombres** : la **densité** des hyphes dans
la cavité et la **raideur** de la colonie (l'essai de poussée de l'étape 15, inchangé). Chaque colonie qui traverse donne un
point ; on trace `log K` contre `log ρ` et on ajuste une droite aux moindres carrés : sa pente dit comment la raideur monte
avec la densité. **C'est un modèle à nous, pas une reproduction** : aucune pente de colonie n'est publiée, et le banc **ne
prédit pas** la raideur d'un vrai matériau. Les puissances de la littérature (1, 2, 3) sont des **repères**, jamais des cibles :
le banc densifie sa colonie par **plus d'hyphes**, pas par des parois plus épaisses, et rien n'est réglé pour les approcher. Le
noyau et les empreintes ne changent pas ; `src/nuage.rs` (la densité, les points, les comptes, l'ajustement) ne calcule aucune
raideur : jouer la colonie, la pousser et classer le résultat est la composition de `examples/nuage_raideur.rs`, comme à
l'étape 15.

## Les nombres, et leur statut

| Quoi | D'où | Statut |
|---|---|---|
| La densité `ρ` : la longueur d'hyphe dans la cavité (la carte de densité de M0, sommée sur les cases libres) divisée par le nombre de cases libres, en cases⁻¹ | cette étape | **choix** (une longueur par surface ; le diamètre d'hyphe la multiplierait par un nombre, sans changer la pente) |
| `K` : l'essai de poussée de l'étape 15 (mors d'une colonne, `EA` = 22,9 µN, `EI` = 18,3/49 µN·case²) | étape 15 | **calculé** ; `EI` **lu à la source** (Brinkmann et coll. 2024), `EA` **calculé** |
| Les trois moules, leurs boîtes, les fenêtres de pas, les graines 1 à 200 | cette étape | **choix** |
| La pente des colonies (voir plus bas) | ce banc | **calculée, à nous** : aucune pente de colonie n'est publiée |
| La puissance 1 de `N` hyphes droites en parallèle d'un mors à l'autre (`K = N EA/L`, `ρ = N L/surface`) | un calcul à la main | **calculée, exacte** : la seule puissance exacte de l'étape |
| La raideur d'un Z fait à la main, `K = 155920/601511` (`EA` = 5, `EI` = 3) | un calcul à part, en fractions exactes | **calculée, exacte** |
| La puissance 3 du nid d'abeille 2D aux parois minces | Gibson et Ashby ; MIT 3.054 (déjà cité à l'étape 14) | **lu à la source**, **repère** : un réseau infini, la flexion seule |
| La pente 3,04 de trois panneaux de nid d'abeille faits à la main | ce banc | **calculée, à nous** : mesurée, figée comme une non-régression |
| La puissance 2 des mousses 3D ouvertes | Roberts et Garboczi 2000, citant Gibson et Ashby | **de seconde main**, **repère** (le banc est en 2D) |

## Ce que fait le code

- **La densité** (`Cavite::densite`) : la carte de densité sommée sur les cases libres, divisée par leur nombre. Ce qui
  passerait dans un mur ne compte pas ; une colonie simulée ne sort pas de sa cavité (sur 7 650 colonies, aucune longueur dans
  une case bloquée, et la densité égale la somme des longueurs des segments sur le nombre de cases libres à 9e-15 près). Sans
  case libre, ou avec un segment hors de la boîte, il n'y a pas de densité : `None`, jamais un nombre ni une panique.
- **Un point, un nuage** (`lire` et `nuage`, dans `examples/nuage_raideur.rs`) : une simulation par graine, avancée pas à
  pas, une colonie lue à chaque pas demandé. Une colonie qui traverse donne un point `(graine, pas, ρ, K, nœuds)`, avec
  `ρ > 0` et `K > 0`. Une colonie écartée est comptée, jamais perdue : elle **ne traverse pas** (pas un nœud dans la colonne
  de chaque mors : `K = 0`, pas de logarithme), elle est **trop grande** (`TropGrande` : elle traverse, avec plus de 1 000
  nœuds, le plafond du solveur plein), ou un autre refus, avec son nom. Ce que donne une graine ne dépend pas des autres
  graines.
- **L'ajustement** (`ajuster`) : les moindres carrés de `logarithme(K)` sur `logarithme(ρ)`, sur des paires triées d'abord
  (l'ordre n'a aucun effet, au bit près) : la pente, l'ordonnée, `R²` (le carré de la corrélation ; 1 par convention si tous
  les `K` sont égaux) et le nombre de points. Une valeur nulle, négative ou non finie, ou moins de deux densités distinctes,
  est une erreur.
- **Le fichier et l'image** : `cargo run --release --example nuage_raideur -- <dossier>` écrit `nuage.txt` (trois lignes
  d'en-tête, une ligne par point, `moule profil graine pas densite raideur noeuds`, puis en commentaire les comptes des
  colonies écartées et les droites ; les nombres se relisent au bit près) et `nuage.png` (le nuage en échelle logarithmique
  et la droite de chaque moule). Le nuage complet (six scénarios, 200 graines) demande de dix à quinze minutes de calcul sur
  un cœur et de 200 à 250 Mo ; les tests ne le calculent pas.

## Les scénarios

Trois moules de M1, une petite boîte chacun, dont la cavité touche les colonnes des deux mors, et les deux profils de M2
(l'intervalle de ramification 7,5 pour le dense, 32 pour le rapide ; les autres lignes sont celles des moules de M1) :

- la **brique** de 30 × 20 : la cavité couvre toute la boîte (aucun mur, la référence), la spore en (2, 10) ;
- l'**anneau** de 29 × 29 (rayons 14 et 8, 416 cases) : un anneau touche le bord de sa boîte en un point, il n'a donc
  qu'**une case** dans la colonne de chaque mors. La spore est dans la première, (0, 14) ; une colonie ne traverse que si
  elle a un nœud dans la seconde, (28, 14), et toute la force passe par ces deux cases ;
- le **L** de 30 × 30 (une barre de 10 colonnes à gauche, une barre de 10 lignes en bas, 500 cases), la spore en (2, 24).

Graines 1 à 200 ; pas 40 à 100 de 10 en 10 pour le profil dense, 60 à 150 pour le rapide. **Ces fenêtres sont un choix de
coût, pas des bornes naturelles.** Sur 40 autres graines (201 à 240) suivies jusqu'au pas 200 : aucune colonie dense ne
traverse avant le pas 40 ; les premières colonies rapides traversent au pas 40 dans le L, 50 dans l'anneau, 70 dans la
brique ; et après la fin de la fenêtre, des colonies croissent et traversent encore (brique dense : 16 colonies sur 40
traversent au pas 100, 22 au pas 160 ; brique rapide : 13 au pas 150, 17 au pas 200).

## Les nombres mesurés (graines 1 à 200)

La plage de densité des points retenus, les deux profils réunis : brique 0,0712 à 1,465 (rapport 20,6), anneau 0,131 à 2,057
(15,7), L 0,0891 à 1,766 (19,8) ; rapport des 95e et 5e centiles : 12,6, 6,28 et 11,6. Le seuil d'arrêt décidé avant la mesure
(un moule dont la densité couvre moins d'un facteur 2) n'a pas joué.

| Moule, profil | colonies lues | retenues | ne traversent pas | trop grandes | autres refus | `ρ` min à max | pente | `R²` |
|---|---|---|---|---|---|---|---|---|
| brique, dense | 1 400 | 313 | 997 | 90 | 0 | 0,0894 à 1,465 | 0,825 | 0,183 |
| brique, rapide | 2 000 | 182 | 1 818 | 0 | 0 | 0,0712 à 0,306 | 0,331 | 0,005 |
| anneau, dense | 1 400 | 48 | 420 | 932 | 0 | 0,413 à 2,057 | 1,06 | 0,240 |
| anneau, rapide | 2 000 | 763 | 1 232 | 5 | 0 | 0,131 à 1,986 | 1,46 | 0,559 |
| L, dense | 1 400 | 302 | 892 | 206 | 0 | 0,104 à 1,766 | 0,640 | 0,026 |
| L, rapide | 2 000 | 377 | 1 623 | 0 | 0 | 0,0891 à 0,562 | 0,444 | 0,006 |
| brique, les deux profils | 3 400 | 495 | | | | 0,0712 à 1,465 | 1,17 | 0,328 |
| anneau, les deux profils | 3 400 | 811 | | | | 0,131 à 2,057 | 1,38 | 0,537 |
| L, les deux profils | 3 400 | 679 | | | | 0,0891 à 1,766 | 1,15 | 0,135 |

**Ce que ces nombres disent.** Par moule, les deux profils réunis, la pente est de 1,15 à 1,38, avec un `R²` de 0,13 à 0,54 :
la raideur monte avec la densité, à peu près en proportion, et une droite n'explique qu'une part de la dispersion (d'un
huitième à la moitié). À densité égale, deux colonies ont des raideurs très différentes : l'une traverse par une seule hyphe,
l'autre par plusieurs.

**Ce qu'ils ne disent pas.**

- **La pente d'un seul profil ne se lit pas** : elle change du tout au tout avec les graines. Sur 150 autres graines (201 à
  350, recalculées à part) : brique rapide −0,31 au lieu de 0,33 ; L rapide 1,75 au lieu de 0,44 ; anneau dense 1,50 au lieu
  de 1,06 ; L dense 0,97 au lieu de 0,64. Les pentes par moule, elles, tiennent mieux : 1,21 (brique), 1,20 (anneau) et 1,24
  (L) sur ces autres graines, avec des `R²` de 0,39, 0,49 et 0,18, et des plages de densité de 22,9, 13,5 et 19,5.
- **Les points d'une même graine sont corrélés** : ils décrivent la même colonie à des âges différents. Les 1 985 points
  viennent de 362 colonies, et 477 répètent exactement un point de la même colonie (elle a cessé de croître : même `ρ`, même
  `K` à un pas suivant). Sans ces répétitions, les pentes par moule sont 1,16 (brique), 1,26 (anneau) et 1,10 (L) ; avec un
  seul point par colonie (son dernier pas), 1,16, 0,92 et 1,30. Le `R²` ne dit donc pas la précision d'une pente.
- **Ces pentes ne sont pas une reproduction** des puissances publiées, et rien ne dit qu'un vrai mycélium les suivrait.

## Le repère du nid d'abeille (puissance 3)

Un nid d'abeille régulier fait à la main (`tests/etape_17/outils.rs` : des hexagones de côté `a`, toutes les parois de
mêmes `EA` et `EI`, sur 40 cases d'un mors à l'autre, des cellules de plus en plus petites) densifie comme le dit le repère :
par des parois plus épaisses **relativement à la cellule**. Le repère parle d'un matériau, son module contre sa densité : on
divise donc la raideur et la densité par la hauteur du panneau, qui change d'un panneau à l'autre.

| Parois | Pente entre deux tailles voisines (8, 16, 24, 32, 40 demi-périodes d'un mors à l'autre) |
|---|---|
| minces, `EA` = 1 000, `EI` = 1 (épaisseur 0,11 case) | 3,05 ; 3,02 ; 2,99 ; 2,96 |
| plus minces, `EI` = 0,1 (0,035 case) | 3,06 ; 3,04 ; 3,03 ; 3,02 |
| plus minces encore, `EI` = 0,01 (0,011 case) | 3,06 ; 3,04 ; 3,03 ; 3,03 |
| épaisses, celles des cas d'école, `EA` = 5, `EI` = 3 (2,7 cases) | 1,77 ; 1,43 ; 1,26 ; 1,17 |

Avec des parois minces, la pente s'approche du **repère** 3 par le haut quand le panneau compte plus de cellules (l'effet des
deux mors s'efface), puis passe dessous quand les cellules deviennent petites devant l'épaisseur des parois ; avec des parois
épaisses elle tombe vers 1 : les parois s'étirent au lieu de fléchir. Le test (`tests/etape_17_exact.rs`) fige la pente
**mesurée** des trois premiers panneaux aux parois minces, **3,042** (`R²` = 0,99999), comme une non-régression : il n'exige
pas 3, et rien n'est réglé pour l'approcher. Les mêmes panneaux construits nœud par nœud, sans l'extraction de l'étape 15,
rendent cette pente à 1e-13 près.

Sans la division par la hauteur du panneau, les mêmes panneaux donnent 2,79 ; 2,88 ; 2,89 ; 2,88 : un panneau plus haut, c'est
plus d'hyphes en parallèle, la puissance 1, qui tire la pente vers le bas. C'est, en petit, ce que fait une colonie : elle
densifie par plus d'hyphes. Un accord avec le repère dans ses hypothèses, pas une reproduction.

## Ce que les tests vérifient

- **Exact, à la main** : `N` hyphes droites parallèles d'un mors à l'autre (`N` = 1 à 5, deux boîtes) : `K = N EA/L` et
  `ρ = N L/surface` à 1e-12 près (la plus grande erreur mesurée est 4e-16), pente 1, ordonnée et `R²` à 1e-12 près ; un Z, son
  miroir gauche-droite, et les mêmes avec une branche libre : `K = 155920/601511` (2e-14 d'erreur au plus) et la densité de
  leur longueur ; le nid d'abeille ci-dessus.
- **L'ajustement** : des points posés sur `K = c ρⁿ` (`n` = 1, 2, 3, 2,5 et −1) rendent `n` et `c` à 1e-12 près ; un nuage
  hors d'une droite dont la pente, l'ordonnée et `R²` (1/4) se calculent à la main ; ni l'échelle, ni l'ordre (au bit près),
  ni le doublement des points ne changent la droite ; les refus sont des erreurs.
- **La lecture et la densité** : un point ou une raison, jamais un nombre à la place (ne traverse pas, trop grande, un autre
  refus avec son nom, une densité qui n'existe pas) ; la densité compte la longueur dans la cavité et divise par les cases
  libres ; la cavité de chaque moule.
- **Un petit nuage simulé** (l'anneau, profil rapide, graines 3 à 11, pas 70 et 110 : 11 points, 7 colonies qui ne traversent
  pas) : ses comptes exacts ; ses points (`ρ` à 1e-12 près, `K` à 1e-6 près : une colonie simulée n'a que six à sept
  chiffres), sa pente 1,0776 et son `R²` 0,4200 à 1e-6 près, figés comme une non-régression, jamais comme une cible ; ses
  points sont exactement ses colonies qui touchent les deux mors (aucune n'y est trop grande) ; chaque graine calculée
  seule rend ce qu'elle rend dans le nuage, au bit près. Les trois raisons se comptent sur un nuage de la brique.
- **L'exemple et l'hygiène** : les six scénarios, les comptes de deux graines dans les six, le fichier (son texte exact sur
  un nuage fait à la main), l'image (les points extrêmes sur le cadre), aucune fonction de `f64` interdite, aucune
  `HashMap`, le noyau ne connaît pas le nuage, et cette section.

## Ce que les tests ne vérifient pas

- Le nuage complet et ses nombres (le tableau ci-dessus) : seul l'exemple le calcule.
- Une pente de colonie « bonne » : aucune n'est publiée. La pente du petit nuage (onze points de six graines) est une
  non-régression ; d'autres graines en donnent une autre.
- Que le nid d'abeille atteigne la puissance 3 : le repère est dit, la valeur mesurée est figée dans ses hypothèses.
- Les fenêtres de pas et les boîtes : ce sont des choix, mesurés une fois.
- Windows : la CI le dira ; rien ici ne dépend de la machine.

## Les limites

- **2D**, à l'échelle de l'hyphe ; la 3D (les mousses de Roberts et Garboczi) n'est pas là.
- **Densifié par plus d'hyphes**, pas par des parois plus épaisses : la puissance 3 du nid d'abeille n'est pas la même
  expérience.
- **Le plafond de 1 000 nœuds** du solveur plein borne la densité par le haut : la plage de densité est d'un facteur 15,7 à 20,6,
  et des colonies denses sont écartées (`TropGrande` : 90, 932 et 206 des 1 400 colonies lues en profil dense). Les colonies
  retenues ne sont donc pas un échantillon neutre : les plus denses manquent.
- **Les mors d'une colonne** : `K` dépend de leur choix (étape 15) ; l'anneau n'a qu'une case par mors, et près de la moitié de ses
  colonies ne traversent pas (1 652 sur 3 400, 48,6 %).
- **Les fenêtres de pas** coupent des colonies qui croissent encore.
- **Les points d'une même graine sont corrélés**, et un quart répètent un point déjà compté.
- **Six à sept chiffres par colonie** : la précision d'un point est celle du solveur de l'étape 15.
- Pas une raideur de matériau : le banc **ne prédit pas** la résistance d'un vrai matériau.

# Le cube de nourriture (étape 18, marche 1 de la 3D)

## Ce que fait le code

Le substrat en volume (`src/substrat3d.rs`) est le substrat du plan (`src/substrat.rs`) avec une troisième coordonnée :
un champ de nutriments sur un pavé de cases, qui diffuse par le schéma explicite à sept points, avec des bords et
des cases bloquées sans flux. Un pas se lit :

`c + r · (gauche + droite + haut + bas - 4.0 · c + (devant - c) + (derriere - c))`

avec `r = D dt / dx²`. Le cube (`src/cube.rs`) lit un scénario (`cube`, `substrat`, `nourriture`, `bloc`, `duree`),
le construit avec `dt = dx = 1` et l'avance pas à pas. Il n'y a pas encore de mycélium dans le cube : il vient à la
marche 2. Le plan 2D, son noyau et ses empreintes ne changent pas.

## La référence

Dérivé : le schéma à sept points est celui à cinq points du plan, avec un axe de plus ; sa borne de stabilité,
`r ≤ 1/6`, est celle du plan (`r ≤ 1/4`) étendue à trois axes (`1 / (2 × nombre d'axes)`). Le code refuse un `r`
plus grand. Aucune mesure publiée n'est refaite ici.

## Ce que les tests vérifient

- un pas fait à la main, exact ;
- une tranche du cube redonne le plan 2D au bit près, parce que l'ordre des opérations est choisi pour cela (quand
  `devant` et `derriere` valent `c`, les deux termes ajoutés valent exactement 0) ;
- la variance d'une goutte croît de `2 D dt` par pas et par axe, à 1e-9 près en relatif ;
- les symétries du cube ;
- la masse conservée à 1e-9 près sur 1 000 pas ;
- un mur ne laisse rien passer ;
- les deux scènes ont leur empreinte dans `references/` (`cube-goutte.empreinte`, `cube-mur.empreinte`).

## Ce qu'on voit

Les trois coupes de `apercus/` (`etape-18-mur-dessus.png`, `-face.png`, `-cote.png`) : la scène `cube-mur` à 400
pas, une goutte de 100 déposée en (16, 16, 8), un mur en `z = 20` et 21 percé d'une fenêtre de 4 × 4 cases ; la
nourriture passe le mur par la fenêtre. La page du cube viendra à la vague suivante.

## Les limites

- les valeurs de la scène (un cube de 32 cases, `D = 0.15`, une goutte de 100) sont un choix pour voir, pas une
  mesure ;
- la diffusion seule, sans colonie ni consommation ;
- le banc ne prédit pas la résistance d'un vrai matériau.

# La direction en volume (étape 19, marche 2 de la 3D)

## Ce que fait le code

Une direction en volume (`src/direction3d.rs`) est un vecteur `(x, y, z)` de norme 1. Dans le plan, une direction est un
degré entier, et ses cosinus et sinus viennent des tables `COS` et `SIN` de l'étape 1. En volume, on garde ces tables : on
fait tourner la direction `d` de `theta` degrés, dans le plan choisi par `phi` degrés autour d'elle, par la formule de
Rodrigues :

`normer(COS[theta] · d + SIN[theta] · (COS[phi] · u + SIN[phi] · v))`

La base `(u, v)` est fixée par le code : l'axe d'appui est l'axe de coordonnées où la composante de `d` est la plus
petite en valeur absolue, `u` est le produit vectoriel de `d` et de cet axe, `v` celui de `d` et de `u`, chacun divisé
par sa norme. Pour `d = (0, 0, 1)`, on trouve `u = (0, 1, 0)` et `v = (-1, 0, 0)`. `theta` et `phi` sont pris modulo 360.

Le tirage au hasard fait deux tirages, dans cet ordre : `z = 2 · alea.suivant_f64() - 1`, puis la longitude, un entier
`alea.suivant() % 360` lu dans les mêmes tables. Avec `r = sqrt(1 - z · z)`, la direction est `(r · COS[p], r · SIN[p], z)`.

Le calcul n'emploie que `+`, `-`, `*`, `/` et `sqrt`. Le plan 2D, son noyau et ses empreintes ne changent pas.

## La référence

C'est un **choix**, pas une référence publiée. Le modèle de Meškauskas, Fricker et Moore (2004) est en 3D (section 9.1 de
ce fichier), mais l'article ne dit pas comment il tire ses angles. Ce choix évite tout fichier de maths copié (règle 2) :
seulement `+`, `-`, `*`, `/` et `sqrt`.

## Ce que les tests vérifient

Onze tests, dans `tests/etape_19_direction3d.rs` :

- `nouvelle` refuse le vecteur nul et les composantes non finies (la non-finitude passe avant la nullité : `(NaN, 0, 0)`
  est non fini, pas nul) ;
- `nouvelle` rend les composantes divisées par la norme, au bit près : `(3, 0, 4)` donne `(0,6 ; 0 ; 0,8)`, et `(1, 2, 3)`
  a ses trois valeurs exactes ;
- `scalaire` : une direction contre elle-même vaut 1 à 4,5e-16 près, deux directions perpendiculaires valent 0
  exactement ;
- `base` de l'axe vertical : `u` et `v` exacts au bit près ;
- `base` sur 1 000 directions tirées au hasard : normes de `u` et `v` égales à 1 à 4,5e-16 près, produits scalaires
  `d · u`, `d · v` et `u · v` nuls à 3e-16 près ;
- `tourner` : des cas exacts au bit près (`haut.tourner(90, 0)`, `haut.tourner(90, 90)`, `d123.tourner(37, 211)` et
  `d123.tourner(180, 0)`, qui rend l'opposée) ;
- `tourner` sur 2 000 directions, pour `theta` de 0 à 180 par pas de 7 et `phi` de 0 à 359 par pas de 23 (832 000 cas) :
  la norme vaut 1 à 4,5e-16 près, et le produit scalaire avec la direction de départ vaut `COS[theta]` à 1e-15 près ;
- `tourner(0, phi)` rend la direction de départ, composante par composante, à 4,5e-16 près ;
- `tourner` prend les angles modulo 360 : `theta + 360`, `phi + 720` et `theta + 720` avec `phi + 360` donnent les mêmes
  bits ;
- `au_hasard` : les trois premières directions de la graine 7, au bit près ;
- `au_hasard` fait exactement deux tirages (le tirage suivant est le troisième de la graine) ;
- `au_hasard` est uniforme sur la sphère : sur 100 000 directions, les moyennes de `x`, `y` et `z` sont nulles à 0,01
  près, et la moyenne de `z · z` vaut 1/3 à 0,005 près.

## Ce qu'on voit

Rien encore. La direction sert à la colonie dans le cube (étape 20) ; la page et les aperçus viendront avec elle.

## Les limites

- la longitude du tirage au hasard est au degré près : 360 valeurs, pas un angle continu ;
- le tour `phi` est au degré près, lui aussi ;
- une colonie du cube ne refait pas, au bit près, une colonie du plan : chaque virage en volume tire un angle de plus ;
- un choix de calcul, pas une mesure : rien ici ne prédit la résistance d'un vrai matériau.

# La colonie en volume (étape 20, marche 2 de la 3D)

## Ce que fait le code

La colonie en volume (`src/colonie3d.rs`) est le portage en 3D du modèle couplé du dépôt (`src/simulation.rs`, étape 2) :
la marche d'un apex, le pas tiré du substrat, la consommation et la ramification, sur un substrat en volume
(`src/substrat3d.rs`) et des directions en volume (`src/direction3d.rs`). Un pas se lit ainsi :

1. le substrat diffuse, puis le temps croît de 1 ;
2. chaque apex actif présent au début du pas, dans l'ordre de son identifiant, agit ; les apex nés pendant le pas
   attendent le suivant :
   1. il tourne, en deux tirages : `theta = alea.suivant() % (amplitude + 1)`, puis
      `phi = alea.suivant() % 360`, et `direction = direction.tourner(theta, phi)` — les deux tirages ont lieu même à
      `amplitude = 0` ;
   2. il lit `s`, le substrat de sa case (coordonnées tronquées vers le bas), et en tire
      `longueur = si s ≤ 0 { 0 } sinon { pas · s / (affinite + s) }`, ramenée à `s / cout` quand `cout > 0` et que
      `cout · longueur > s` ;
   3. il calcule l'arrivée `x + longueur · d.x()`, et de même en `y` et `z` ;
   4. si la longueur est nulle ou si l'arrivée sort du cube, il reste sur place avec sa nouvelle direction, sans
      consommer, sans laisser de segment, sans se ramifier et sans tirer davantage (depuis l'étape 36, une arrivée hors
      du cube n'est plus traitée ainsi qu'à `thigmotropisme 0`, le cas des deux scènes de cette étape) ;
   5. sinon il retire `cout · longueur` de sa case de départ, laisse un segment du départ à l'arrivée et s'y déplace ;
   6. si `intervalle` est fini, il tire un `f64` ; s'il est inférieur à `1 / intervalle`, il tire un `phi` de 0 à 359
      et un apex neuf, actif, d'identifiant suivant, naît à l'arrivée dans la direction `direction.tourner(angle, phi)` ;
      le nombre de ramifications croît de 1.

Aucun apex ne meurt : il y en a toujours `1 + ramifications`. Le chimiotropisme, les obstacles, le thigmotropisme,
l'anastomose et la mémoire de direction ne sont pas encore là ; une ligne `bloc`, quelle que soit sa forme, est refusée
dès sa lecture (`BlocRefuse`, avec son numéro de ligne).

## La référence

La marche et la ramification suivent le modèle couplé du dépôt (`src/simulation.rs`, étape 2) : même longueur tirée du
substrat, même consommation dans la case de départ, même ramification de probabilité `1 / intervalle`. Le virage en volume
est le **choix** de l'étape 19 : deux tirages, `theta` puis `phi`, et la rotation de `Direction3d` ; le plan ne tirait
qu'un angle, dans `-amplitude..=amplitude`. Aucune mesure publiée n'est refaite ici.

## Ce que les tests vérifient

Dix groupes, dans `tests/etape_20_colonie3d.rs` :

- les empreintes : au temps 0, après 1 et après 10 pas pour `colonie-cube` (trois valeurs écrites dans le test), puis à
  la fin de sa durée pour chacune des deux scènes, l'empreinte de son fichier de `references/`
  (`colonie-cube.empreinte`, `colonie-goutte.empreinte`) ;
- les comptes de la fin de chaque scène : 3 996 segments et 694 ramifications pour `colonie-cube`, 3 439 et 603 pour
  `colonie-goutte` ; l'égalité `apex().len() == pointes() == 1 + nb_ramifications()`, et des identifiants d'apex de 0 à
  n - 1 sans trou ;
- le déterminisme : même graine, mêmes octets canoniques ; `avancer_n(n)` rend les mêmes octets que `n` appels à
  `avancer` ; deux graines différentes donnent deux empreintes différentes ;
- la nourriture : la masse du substrat au temps 0 moins `cout · longueur()` des segments vaut la masse finale, à 1e-9
  près en relatif ;
- la géométrie : extrémités de segments et apex dans le cube, longueurs dans `]0, pas]`, et directions de norme 1 à
  1e-15 près ;
- l'ordre des segments par `(temps, apex)` strictement croissant, et le premier segment parti du centre de la spore, par
  l'apex 0, au temps 1 ;
- le temps 0 : un seul apex, d'identifiant 0, actif, au centre de la spore, aucun segment, aucune ramification ;
- un scénario sans ramification ni virage (`intervalle` infini, `amplitude` nulle) : un seul apex, un segment par pas, et
  tous les segments de même direction (produit scalaire 1 à 1e-12 près d'un segment au suivant) ;
- les erreurs de lecture, une par cas, avec leur numéro de ligne (mot inconnu, trop peu de mots, nombre illisible, entier
  signé ou écrit avec un point, `angle` ou `amplitude` à 181, directive unique absente ou en double, spore ou nourriture
  hors du cube) ; les blancs de tête et de queue, les espaces multiples et les lignes `#` sont acceptés, et une ligne
  `bloc` donne `BlocRefuse` ;
- la construction : un pas instable (`6 × 0,2` dépasse 1) est refusé
  (`ErreurColonie3d::Substrat(ErreurSubstrat3d::PasInstable)`), et `0,125` (`6 × 0,125 = 0,75`) est accepté.

## Ce qu'on voit

Les deux scènes, à la graine 1. `scenarios/colonie-cube.txt` : `cube 32 32 32`, `substrat 1.0 0.15`, `spore 16 16 16`,
`croissance 0.4 6 35 20`, `couplage 0.1 0.5`, `duree 44` — la même nourriture partout. `scenarios/colonie-goutte.txt` :
`cube 32 32 32`, `substrat 0.03 0.15`, `nourriture 20 16 16 3000.0`, `spore 10 16 16`, `croissance 0.4 6 35 20`,
`couplage 0.1 0.5`, `duree 85` — peu de substrat partout, une goutte à 10 cases devant la spore.

C'est un **choix**, pas un calage : dans un cube de 32 cases, les réglages des scènes 2D ne conviennent pas — les
premières pointes atteignent les parois avant que la colonie se ramifie. D'où un pas court (0,4 au lieu de 1,0) et une
ramification rapide (un intervalle de 6 au lieu de 20, celui de `scenarios/couplage.txt`).

Les deux aperçus de l'étape 20, un par scène, dans `apercus/` : la colonie de `colonie-cube` à 44 pas et celle de
`colonie-goutte` à 85 pas, à la graine 1. Ce sont des images pour l'œil, pas une preuve ; les empreintes et les comptes
sont ceux des tests.

## Les limites

- dans un si petit cube, une colonie varie beaucoup d'une graine à l'autre : la loterie des premières ramifications décide
  de la forme ;
- les empreintes et les comptes sont ceux de la graine 1 ;
- aucune pointe ne meurt : au bord du cube ou dans une case vide (`s ≤ 0`), elle reste sur place et réessaie au pas
  suivant, avec sa nouvelle direction. Dans une scène qui a un thigmotropisme, le bord du cube est un mur depuis l'étape
  36 : une pointe peut s'y arrêter.

# Le chimiotropisme en volume (étape 22, marche 2 de la 3D)

## Ce que fait le code

Le chimiotropisme en volume (`src/colonie3d.rs`) est le portage du chimiotropisme du plan (étape 6) dans la colonie du
cube (étape 20) : une pointe se penche vers le côté où le substrat est le plus fort. À chaque pas, entre la longueur tirée
du substrat et le calcul de l'arrivée, une pointe dont la force est non nulle lit le gradient de sa case et tourne d'au
plus `force` degrés vers lui.

Le gradient (`gradient_3d`) se lit sur les six voisines de la case, par différences centrées :
`((v(x+1) − v(x−1)) · 0,5, (v(y+1) − v(y−1)) · 0,5, (v(z+1) − v(z−1)) · 0,5)`, la soustraction d'abord, puis le
produit par `0,5`. Une voisine hors du cube vaut la case elle-même, comme au bord de la diffusion : le gradient y est une
demi-différence ; une case bloquée vaut `0,0`. Hors du cube, la fonction rend `None`, sans paniquer.

Le virage (`tourner_chimiotropique_3d`) suit le contrat du plan, dans cet ordre :

- `n = sqrt((gx · gx + gy · gy) + gz · gz)` est la norme du gradient ; si `force ≤ 0` ou si `n = 0`, la direction est
  rendue telle quelle, **sans tirage** ;
- `p = g − (d · g) · d`, composante par composante, est la part du gradient perpendiculaire à la direction ; `m` est sa
  norme ;
- `sinus = m / n` (borné à 1) est le sinus de l'angle entre la pointe et le gradient, et `s = n / (n + G₀)` avec
  `G₀ = 0,01` (`GRADIENT_DE_REFERENCE`, la constante de la 2D) : le virage réel est `force · s · sinus`, en degrés, dans
  `[0 ; force]` ;
- ce virage est arrondi **au sort** comme en 2D : `t = floor(virage)`, puis un tirage `alea.suivant_f64()` — toujours,
  même quand le sinus est nul — fait croître `t` d'un degré avec la probabilité de la partie fractionnaire ; `t` est
  ensuite borné à 180 ;
- si `t = 0` ou si `m = 0`, la direction ne bouge pas ; sinon la pointe tourne de `t` degrés dans le plan qui contient sa
  direction et le gradient, vers le gradient : `Direction3d::nouvelle(COS[t] · d + SIN[t] · a)` avec `a = p / m`, chaque
  produit puis leur somme.

Dans le pas, ce virage prend la place de l'étape 3 : après le virage au hasard et la longueur tirée du substrat, avant
l'arrivée. Il emploie la direction d'après le virage au hasard et la case de départ, et a lieu même quand la longueur
est nulle.

Sans chimiotropisme — la ligne absente, ou `chimiotropisme 0` — rien de tout cela : aucun tirage, aucune lecture du
gradient, et l'écriture canonique reste celle d'avant, octet pour octet. Ce n'est qu'avec une force non nulle que ses
8 derniers octets portent la force.

## La référence

C'est le chimiotropisme du plan (section « Le chimiotropisme (étape 6) », plus haut), avec la source qu'elle cite :
D. Turrà, M. El Ghalid, F. Rossi et A. Di Pietro, *Nature* 527:521–524 (2015), et S. Hopkins et G. P. Boswell, *Fungal
Ecology* 5:124–136 (2012) — dont nous n'avons lu que les résumés. La forme du virage (`force · s · sinus`), la constante
`G₀ = 0,01`, la borne de 45° et l'arrondi au sort sont les choix de modélisation de cette section.

Le passage au volume est un **choix**, dit comme tel : le sinus y est pris comme la part du gradient perpendiculaire à la
direction (`m / n`), et la pointe tourne dans le plan `(d, g)` qui contient sa direction et le gradient, vers le gradient.
Ni la source ni l'article ne décrivent ce passage ; rien ici ne le publie.

## Ce que les tests vérifient

Neuf groupes, dans `tests/etape_22_chimio3d.rs` :

- les empreintes de `colonie-chimio`, graine 1 : au temps 0, après 1 et après 10 pas (trois valeurs écrites dans le
  test), puis à la fin de sa durée, l'empreinte de son fichier de `references/` (`colonie-chimio.empreinte`) ; et les
  comptes de la fin : 14 215 segments, 2 321 ramifications et 2 322 apex (un de plus que de ramifications) ;
- sans chimiotropisme, rien ne change : `colonie-cube` et `colonie-goutte` gardent l'empreinte de leur fichier, une
  ligne `chimiotropisme 0` donne les mêmes octets canoniques qu'aucune ligne (au temps 0 comme à la fin), et
  `colonie-chimio` à force nulle rend l'empreinte de `colonie-goutte` ;
- l'écriture canonique : 8 octets de plus que sans chimiotropisme, les 8 octets petit-boutistes de `10.0` à la fin, le
  reste de l'écriture celui d'avant, et la longueur du contrat, au temps 0 comme après 10 pas ;
- les tirages de `tourner_chimiotropique_3d` : aucun si la force ou le gradient est nul, exactement un si le gradient est
  non nul — y compris quand il est parallèle ou antiparallèle à la direction, où la direction est alors rendue telle
  quelle ;
- le virage refait à la main avec un aléa témoin de même graine : pour un gradient de `0,25` en `x` et une force de 10,
  un virage réel de 9,615… degrés, donc 9 ou 10 au sort, sur 40 graines ; la composante `x` vaut `SIN[t]` et le produit
  scalaire avec la direction `COS[t]`, à 1e-15 près, et la pointe reste dans le plan `(d, g)` (`z` nul) ; trois autres
  cas montrent que c'est le gradient qui décide du côté ;
- `gradient_3d` : différences centrées sur un champ affine exact en binaire (un quart, une demie, un huitième par case),
  demi-différences au bord, `None` hors du cube, sur les 60 cases d'un cube de 5 × 4 × 3 et sur un scénario de lignes
  `nourriture` ;
- la colonie va vers la goutte, pour les graines 1 à 5 : plus de bouts de segments du côté de la goutte (`x1 > 10,5`) et
  une distance moyenne à son centre plus petite que la colonie sans chimiotropisme ;
- le déterminisme et la nourriture : même graine, mêmes octets ; `avancer_n(n)` comme `n` appels à `avancer` ; deux
  graines différentes donnent deux empreintes ; et la masse du départ moins `cout · longueur()` des segments vaut la
  masse finale, à 1e-9 près en relatif ;
- les erreurs de lecture du mot `chimiotropisme`, une par cas, avec leur numéro de ligne (force de 46, force négative,
  `nan`, `inf`, mot illisible, mot manquant, mot en trop) ; `0`, `45` et `2,5` sont acceptés, sans la ligne la force
  vaut `0,0`, et une seconde ligne `chimiotropisme` donne `EnDouble`, même à force nulle.

## Ce qu'on voit

`scenarios/colonie-chimio.txt` est la scène de la goutte (`colonie-goutte.txt`) plus une ligne : `chimiotropisme 10`, la
force de la scène 2D `scenarios/chimiotropisme.txt`. Même cube de 32 cases de côté, même substrat `0.03 0.15`, même
goutte de 3 000 en `(20, 16, 16)`, même spore en `(10, 16, 16)`, même croissance `0.4 6 35 20`, même couplage
`0.1 0.5`, même durée de 85 pas ; seule la dernière ligne change.

L'aperçu de l'étape 22, dans `apercus/`, montre la colonie de `colonie-chimio` à la fin de ses 85 pas, à la graine 1 ;
l'aperçu `etape-20-colonie-goutte.png` montre à côté la même scène sans chimiotropisme. Ce sont des images pour l'œil,
pas une preuve ; les empreintes et les comptes sont ceux des tests.

## Les limites

- la colonie qui atteint la goutte la mange et grandit beaucoup plus : à la graine 1, `colonie-chimio` finit avec 14 215
  segments et 2 321 ramifications, contre 3 439 et 603 pour `colonie-goutte` (les chiffres de l'étape 20) ;
- le gradient ne voit que les six voisines de la case : une nourriture plus loin ne compte pas dans le virage d'un pas ;
- la page de la colonie (`docs/colonie.html`) montre cette scène depuis l'étape 25.

# Les obstacles et le thigmotropisme en volume (étape 23, marche 2 de la 3D)

## Ce que fait le code

Les obstacles d'un scénario de colonie en volume (`src/colonie3d.rs`) sont des pavés de cases bloquées, écrits par les
lignes `obstacle <x0> <y0> <z0> <x1> <y1> <z1>`, bornes comprises et répétables ; une ligne `bloc` est refusée
(`BlocRefuse`), les obstacles d'une colonie s'écrivent `obstacle`. À la construction, chaque pavé est bloqué dans le
substrat en volume (`Substrat3d::bloquer`), qui retire ce que ses cases contenaient ; un obstacle n'est jamais touché par
un segment de la colonie, et le gradient le voit comme un bord sans flux.

Le contact (`src/contact3d.rs`) est le parcours des cases d'Amanatides et Woo, porté en 3D. `traverser_3d` suit le
segment fermé de son départ à son arrivée, case par case, dans l'ordre des axes `x`, `y`, `z` : règle du plancher
(`⌊·⌋`), première case bloquée touchée, et face franchie pour y entrer (l'axe, et le sens du mouvement le long de cet
axe). Un passage exact par une arête ou un coin reste dans la règle du plancher : le point de passage est la case dont
les axes en égalité avancent, et la face d'entrée est le premier axe dont la case voisine du départ est bloquée, sinon le
premier axe. Le départ dans une case bloquée donne `DepartBloque`, une coordonnée non finie ou hors du cube fermé
`Invalide`, et `Libre` dit qu'aucun point du segment n'est dans une case bloquée. En 2D, la face redonne exactement celle
de `Substrat::face_de_contact`.

Quand le segment prévu touche une case bloquée, c'est un **contact** d'axe `n` (la normale à la face, un axe de
coordonnées). L'angle de contact `α` est l'angle entre la direction `d` de la pointe et le plan de la face ; sans
trigonométrie, `α < a` se lit `|d_n| < SIN[a]`, avec `d_n = d · n` la composante de `d` sur l'axe de la face et `SIN` la
table de l'étape 1 :

- `α < a` : la pointe **longe**. Elle prend `g`, la projection de `d` sur le plan de la face (la composante `d_n`
  remplacée par `0.0`, puis normée), garde en mémoire `(cap, g)` (`cap` est sa direction `d` de ce pas), et refait son
  pas dans la direction `g`, avec la même longueur. Si ce pas touche encore (un coin concave : un obstacle ou, depuis
  l'étape 36, le bord du cube), c'est un arrêt contre la seconde face.
- `α ≥ a` : elle **s'arrête et se partage en deux pointes**. Elle devient inactive, perd sa mémoire et ne laisse pas de
  segment ; avec `p` la projection de `d` sur le plan de la face, pour `+p` puis `−p`, une pointe neuve, active et sans
  mémoire, naît à sa position si un pas plein (`pas`) dans cette direction est libre ; chaque naissance est une
  ramification. Si la projection est nulle, les deux directions sont celles du plan de la face dans l'ordre `x`, `y`,
  `z` (`y` pour `n = x`, `x` sinon) et son opposée.

Une pointe qui a une mémoire tire d'abord sa marche au hasard, comme les autres (le résultat est écrasé), puis toujours
un écart de deux tirages : `theta = alea.suivant() % (MEMOIRE_DE_DIRECTION + 1)` (de 0 à 20) et
`phi = alea.suivant() % 360`, et `candidat = cap.tourner(theta, phi)`, le virage de l'étape 19. Si un pas plein dans la
direction `cap` est libre **et** qu'un pas de sa longueur dans la direction `candidat` l'est aussi (un pas est libre si
son arrivée est dans le cube et si `traverser_3d` rend `Libre`), elle prend `candidat` et la mémoire s'efface : elle a
retrouvé son cap, à `MEMOIRE_DE_DIRECTION` degrés près, au bout du mur. Sinon elle reprend `g`. Tant qu'elle a une
mémoire, elle ne subit pas le chimiotropisme.

À `thigmotropisme 0` (le défaut, la ligne absente), rien de tout cela : une pointe dont le pas touche un obstacle reste
où elle est, avec sa nouvelle direction, sans mémoire, sans segment et sans tirage de plus, et retente au pas suivant.
Sans obstacle, et tant qu'aucun pas ne sort du cube, l'étape du contact ne lit rien, aucun apex n'a de mémoire, et le pas
est celui de l'étape 22, bit pour bit. Depuis l'étape 36, le bord du cube est un mur : un pas qui en sort est un contact,
avec ou sans obstacle (sections des étapes 34 et 36).

Le gradient en volume (`gradient_3d`) lit les six voisines de la case par différences centrées,
`((v(x+1) − v(x−1)) · 0,5, …)`, la soustraction d'abord. Une voisine hors du cube vaut la case elle-même ; une voisine
**bloquée** aussi : un mur est un bord sans flux, comme le bord de la diffusion. Le gradient d'une case bloquée est
`(0, 0, 0)`, et la fonction rend `None` hors du cube, sans paniquer. Sans case bloquée, le résultat est celui de l'étape
22, bit pour bit.

L'écriture canonique ne change pas sans obstacle ni thigmotropisme : les empreintes de `colonie-cube`, `colonie-goutte`
et `colonie-chimio` restent celles de leurs fichiers. S'il y a au moins un obstacle **ou** `thigmotropisme ≠ 0`, une
queue s'ajoute après le substrat et le chimiotropisme : le nombre d'obstacles en `u64`, chaque pavé sur 24 octets (`x0`,
`y0`, `z0`, `x1`, `y1`, `z1` en `u32`), le seuil en `u32`, puis, pour chaque apex dans l'ordre de son identifiant, sa
mémoire sur 49 octets (un drapeau, puis les trois composantes de `cap` et les trois de `g`, toutes `0.0` sans mémoire).

## La référence

C'est le thigmotropisme du plan (section « Les obstacles et le thigmotropisme (étape 7) », plus haut), avec la source
qu'elle cite : M. Held, O. Kašpar, C. Edwards et D. V. Nicolau, « Intracellular mechanisms of fungal space searching in
microenvironments », *PNAS* 116(27):13543–13552 (2019), lue en entier par le juge des tests. Le seuil de 35° est celui
de l'article (une hyphe qui touche sous moins de 35° de la surface longe, « nestling » ; au-delà elle se divise,
« hit & split »), et le 35° de `colonie-mur` est ce paramètre repris de la mesure, pas un résultat du modèle. Le
parcours des cases est celui de J. Amanatides et A. Woo, « A Fast Voxel Traversal Algorithm for Ray Tracing »,
*Eurographics '87* (1987), porté de deux à trois axes ; en 2D, il rend la face de `Substrat::face_de_contact`.

Le passage au volume est un **choix**, dit comme tel : glisser par la projection de la direction sur le plan de la face,
se partager en `±p` (les deux sens parallèles à la face), et tirer l'écart de la mémoire par le virage de l'étape 19
(`cap.tourner(theta, phi)`, deux tirages, `theta` de 0 à 20) plutôt que par un écart plan comme en 2D. Ni Held et
collaborateurs ni Amanatides et Woo ne décrivent ce passage ; rien ici ne le publie.

## Ce que les tests vérifient

Dix groupes, dans `tests/etape_23_mur3d.rs` :

- les empreintes de `colonie-mur`, graine 1 : au temps 0, après 1 et après 10 pas (trois valeurs écrites dans le test),
  puis à la fin de sa durée, l'empreinte de son fichier (`colonie-mur.empreinte`) ; et les comptes de la fin : 5 052
  segments, 532 ramifications et 492 pointes actives (3 227, 319 et 298 avant l'étape 36) ;
- sans obstacle ni thigmotropisme, rien ne change : `colonie-cube`, `colonie-goutte` et `colonie-chimio` gardent
  l'empreinte de leur fichier, et une ligne `bloc`, quelle que soit sa forme, reste refusée (`BlocRefuse`, avec son
  numéro de ligne) ;
- le mur n'est jamais traversé, graines 1 à 3 : quatre pavés et `thigmotropisme 35` ; chaque segment est échantillonné en
  64 points, aucun n'est dans une case bloquée et `traverser_3d` rend `Libre` ; aucun apex n'est dans une case bloquée,
  un apex inactif n'a pas de mémoire, et le nombre d'apex vaut `1 + ramifications` ;
- les pointes passent par la fenêtre, graine 1 : au moins un bout de segment est au-delà du mur (`x ≥ 18`), au moins un
  est dans son épaisseur (`16 ≤ x < 18`), et tout bout dans l'épaisseur a `y` et `z` dans `[14 ; 18)` ;
- le déterminisme, la différence des graines et le bilan de la nourriture, sur `colonie-mur` : même graine, mêmes
  octets ; `avancer_n(n)` comme `n` appels à `avancer` ; les graines 1 et 2 donnent deux empreintes ; et la masse du
  départ moins `cout · longueur()` des segments vaut la masse finale, à 1e-9 près en relatif ;
- les cas faits à la main, à la graine 15 : le longement d'un mur plein à `thigmotropisme 90`, avec la mémoire `(cap, g)`
  (`g` la projection de `cap` sur l'axe `x`, `g.x() = 0`), la direction `g`, dix pas de plus sans ramification et un
  segment par pas, tous parallèles à la face (`x0 = x1`) ; la reprise du cap au bout d'un mur étroit d'une case, en un
  pas, à 20° près et vers l'avant (`x > 0`), puis le passage au-delà (`x > 7`, un bout de segment au-delà) ; l'arrêt
  contre une face à `thigmotropisme 1`, qui laisse après un pas trois apex, deux ramifications et deux pointes, l'apex
  touché inactif et sans mémoire, sans segment, avec `|d.x| ≥ SIN[1]`, et deux naissances à sa position, `+p` puis `−p`,
  d'identifiants 1 et 2 ; et l'immobilité à `thigmotropisme 0` dans une cellule entourée de six cases bloquées, dix pas
  sans segment ni naissance, la pointe toujours active, sans mémoire et à la même position ;
- `traverser_3d` sur des cas vérifiés à la main : les deux sens de chaque axe, une arrivée exactement sur une face, un
  départ sur une frontière en descendant, les coins (2D, voisine, triple), `DepartBloque`, `Invalide` (coordonnée NaN,
  infinie, négative, au-delà du cube) et l'absence de lecture hors du cube (une arrivée exactement sur la face haute est
  `Libre`) ;
- les erreurs de lecture des lignes `obstacle` et `thigmotropisme`, avec leur numéro de ligne : boîte inversée, mot
  manquant, mot en trop, nombre illisible, nombre négatif ; obstacle qui déborde du cube (`HorsDuCube`) ; seuil de 91,
  de 35,5 ou négatif refusé, 0, 35 et 90 acceptés ; une seconde ligne `thigmotropisme` en double (`EnDouble`), même à
  zéro ; spore ou nourriture dans un obstacle (`DansUnObstacle`, avec la ligne de l'une ou de l'autre) ; et les obstacles
  valides gardés dans l'ordre du texte ;
- l'écriture canonique de `colonie-mur` à la longueur du contrat, au temps 0 comme après 10 pas :
  `4 + 8 + 56 · segments + 8 + 53 · apex + 8 + 24 + 8 · cases`, plus 8 pour le chimiotropisme et la queue
  `8 + 24 · obstacles + 4 + 49 · apex` ; le seuil de 35 précède les mémoires, et le nombre d'obstacles précède les
  pavés ;
- le gradient près d'un mur, sur un champ affine exact en binaire (`1 + 0,25 x + 0,5 y + 0,125 z`) et une case bloquée :
  la case bloquée rend `(0, 0, 0)`, et chacune des six voisines la voit comme elle-même (par exemple `(1, 2, 2)` rend
  `(0,125 ; 0,5 ; 0,125)`).

## Ce qu'on voit

`scenarios/colonie-mur.txt` écrit `cube 32 32 32`, `substrat 0.1 0.15`, quatre lignes `obstacle` qui font un mur de
deux cases d'épaisseur (`x = 16` et `17`) percé d'une fenêtre de 4 × 4 cases (`y` et `z` de 14 à 17), une
`nourriture 24 16 16 30000.0` de l'autre côté, une `spore 8 16 16`, `croissance 1.0 12 35 20`, `couplage 0.1 0.2`,
`duree 100`, `chimiotropisme 10` et `thigmotropisme 35`. C'est un **choix**, pas un calage : les scènes de l'étape 22
ont un pas de 0,4 et une goutte de 3 000 ; ici le pas de 1,0 laisse la colonie atteindre le mur, à huit cases de la
spore, avant la fin des 100 pas, et la goutte de 30 000, dix fois plus grosse, laisse assez de nourriture diffuser par
la fenêtre pour que la colonie la trouve de l'autre côté ; le chimiotropisme `10`, la force de `colonie-chimio`, mène
vers cette fenêtre. Ces réglages sont un choix pour voir, pas une mesure.

Les deux aperçus de l'étape 23, dans `apercus/`, donnent à voir la colonie de `colonie-mur` à la fin de ses 100 pas, à
la graine 1 : le mur et sa fenêtre, et les hyphes de part et d'autre. Ce sont des images pour l'œil, pas une preuve ;
les empreintes et les comptes sont ceux des tests.

## Les limites

- d'une graine à l'autre, le passage par la fenêtre varie beaucoup : une graine peut ne pas passer du tout ; le test ne
  l'exige qu'à la graine 1 ;
- les empreintes et les comptes sont ceux de la graine 1 ;
- la page de la colonie (`docs/colonie.html`) montre cette scène depuis l'étape 25.

# L'anastomose en volume (étape 24, marche 2 de la 3D)

## Ce que fait le code

La ligne `anastomose <rayon> <delai>` du scénario de colonie en volume (`src/colonie3d.rs`) allume une chose de plus
dans `avancer` : une pointe qui arrive près d'un segment laissé par un autre apex, assez ancien, s'y anastomose. `rayon`
est un nombre fini et positif ou nul, lu comme les autres nombres ; `delai` un entier de `0` à `u32::MAX`, en pas ; la
ligne est facultative et au plus une fois. Absente, l'anastomose est éteinte.

La distance (`src/anastomose3d.rs`) est celle du plan, avec une coordonnée de plus. Le point du segment le plus proche
du point qui cherche est la projection orthogonale bornée aux deux extrémités (`clamp(0.0, 1.0)`, un segment réduit à un
point rendant ce point), et la distance est la racine de la somme des carrés des trois écarts, jamais celle à la droite
qui prolonge le segment.

L'index (`Index3d`) range chaque segment dans la case de côté 1 de son milieu,
`(floor((x0 + x1) / 2), floor((y0 + y1) / 2), floor((z0 + z1) / 2))` ; les cases sont au nombre de
`(largeur + 1) · (hauteur + 1) · (profondeur + 1)`, la dernière de chaque axe ne recevant que les milieux posés sur la
face haute. Il retient la plus grande longueur ajoutée, `longueur_max`. Une recherche visite toutes les cases qu'une
boule de rayon `rayon + longueur_max / 2` autour du point peut toucher : un segment à distance `rayon` au plus a son
milieu à `rayon + longueur / 2` au plus du point, donc la fenêtre le contient.

Un segment examiné est **candidat** si les trois conditions tiennent : il vient d'un autre apex (`s.apex != apex`) ; il a
été déposé au moins `delai` pas plus tôt (`temps >= s.temps + reglage.delai`, la somme faite en `u64`, sans
débordement) ; sa distance au point vaut `rayon` au plus, l'égalité comptant comme dedans. La recherche rend le candidat
le plus proche, et à distance égale le plus petit numéro, c'est-à-dire le plus ancien dans l'ordre des ajouts ; un
segment du même apex n'est jamais candidat.

L'étape 10 de `Colonie3d::avancer` cherche ce candidat **au point d'arrivée du pas**, après que l'apex a consommé,
laissé son segment et s'y est déplacé ; l'index contient donc tous les segments laissés jusqu'ici, celui de ce pas
compris (le sien, jamais candidat, et ceux des apex d'identifiant plus petit, qui ont déjà joué leur pas). S'il y a un
candidat, l'apex s'anastomose : il devient inactif, perd sa mémoire, ne se ramifie pas, et le compteur croît de 1 ; une
anastomose ne crée aucun segment.

S'il y a au moins un obstacle, la recherche est `chercher_si`, avec la règle de l'obstacle : le point le plus proche du
candidat `q` est borné au cube fermé (`clamp(0.0, largeur)`, et de même en `y` et `z`), et si `traverser_3d` de
l'arrivée à `q` ne rend pas `Libre`, le candidat est écarté — la recherche continue, et un candidat plus loin peut être
retenu. Sans obstacle, c'est `chercher`, qui accepte tout.

La queue de l'écriture canonique s'ajoute après le substrat et, s'il y en a, la queue du chimiotropisme, puis celle
des obstacles et du thigmotropisme : seulement si la ligne `anastomose` est là, 20 octets, `rayon.to_bits()` en `u64`,
`delai` en `u32`, le nombre d'anastomoses en `u64`, en petit-boutiste. Sans la ligne, l'index n'est ni construit, ni
rempli, ni interrogé, et l'écriture est celle d'avant, octet pour octet : les empreintes de `colonie-cube`,
`colonie-goutte` et `colonie-chimio` ne changent pas, ni celle de `colonie-mur`.

## La référence

C'est l'anastomose du plan, celle du couplage de l'étape 2 (`src/anastomose.rs`) : le même
`Reglage`, le même choix du plus proche et du plus petit numéro à égalité, la même grille de côté 1 et la même portée.
Le dépôt ne cite **aucune source publiée** pour cette règle, ni en 2D ni en 3D : le rayon, le délai, le plus proche et
le plus petit numéro à égalité sont un **choix** du dépôt. Son passage au volume est **dérivé** : les mêmes conditions,
la même fenêtre, avec une coordonnée de plus ; rien ici ne le publie.

## Ce que les tests vérifient

Dix groupes, dans `tests/etape_24_anastomose3d.rs` :

- les empreintes de `colonie-anastomose`, graine 1 : au temps 0, après 1 et après 10 pas (trois valeurs écrites dans le
  test), puis à la fin de sa durée, l'empreinte de son fichier (`colonie-anastomose.empreinte`) ; et les comptes de la
  fin : 12 510 segments, 2 131 ramifications, 86 anastomoses, 2 046 pointes actives et 2 132 apex ;
- sans la ligne `anastomose`, rien ne change : `colonie-cube`, `colonie-goutte`, `colonie-chimio` et `colonie-mur`
  gardent l'empreinte de leur fichier ; et le témoin de `colonie-anastomose` sans sa ligne diffère seulement de la queue
  de 20 octets, tant qu'aucune anastomose n'a eu lieu (le test s'arrête à la première) ;
- l'écriture canonique de `colonie-anastomose` à la longueur du contrat,
  `4 + 8 + 56 · segments + 8 + 53 · apex + 8 + 24 + 8 · cases + 20`, et sa queue : le rayon sur 8 octets, le délai sur
  4, le nombre d'anastomoses sur 8, en petit-boutiste ;
- le rejeu sans index, graines 1 à 3 : les anastomoses observées pas à pas (un apex actif au début du pas, qui laisse un
  segment et finit inactif) sont celles que redonne un parcours de tous les segments, avec la distance point-segment
  écrite dans le test ; à la graine 1, 86 ;
- le rejeu avec obstacles, graines 1 et 2, sur une forêt de piliers (mille cases bloquées, `anastomose 1.5 10`,
  `thigmotropisme 35`) : le même parcours, avec la règle de l'obstacle, redonne les anastomoses ; à la graine 1, au moins
  une anastomose est empêchée par un obstacle et au moins une est faite avec un candidat plus loin qu'un candidat écarté ;
- les invariants et le déterminisme, graines 1 à 3 : un apex pour la spore, plus un par ramification ; pointes +
  anastomoses = apex (sans obstacle) ; un apex inactif n'a pas de mémoire ; la masse du départ moins `cout · longueur()`
  des segments vaut la masse finale, à 1e-9 près en relatif ; même graine, mêmes octets ; `avancer_n(n)` comme `n`
  appels à `avancer` ; les graines 1 et 2 donnent deux empreintes ;
- les cas faits à la main : le retour d'une branche sur le premier segment de sa mère (une pointe droite d'un pas de 0,5
  qui se ramifie à chaque pas d'un demi-tour ; au pas 2, la branche s'anastomose, ne se ramifie pas, et l'apex inactif
  perd sa mémoire), à cinq graines et pour les délais 0 et 1 ; au délai 2, aucune anastomose au pas 2 ; sans la ligne,
  aucune en six pas. Et la pointe seule, qui ne s'anastomose jamais avec elle-même : dix segments en dix pas, aucune
  anastomose, la pointe active, le dernier segment touchant la pointe ;
- les erreurs de lecture de la ligne `anastomose`, avec leur numéro (mot manquant, mot en trop, rayon négatif, `inf`,
  `NaN`, mot illisible, délai négatif, délai non entier, `+3`, délai de `4294967296`), le doublon (`EnDouble`, même
  quand la seconde est mal formée : c'est alors sa ligne qui est refusée), et les formes acceptées `0 0`, `0.5 10` et
  `1e-3 4294967295` ;
- l'ordre des refus de `Colonie3d::nouvelle` et les réglages limites : un rayon négatif, `NaN` ou infini donne
  `ReglageInvalide("anastomose")`, une spore dans un obstacle passe avant lui, et lui passe avant un substrat instable ;
  un rayon nul et un délai de `u32::MAX` se construisent ;
- `Index3d` seul, et `chercher_si` : la distance et le point le plus proche (au milieu, au-delà de l'arrivée, avant le
  départ, sur le segment, `t = 0,5` sur une diagonale, un segment réduit à un point) ; les bornes du cube fermé et un
  cube plat ; les trois paniques de `ajouter` (extrémité au-delà du cube, négative, non finie) ; les trois conditions du
  candidat (même apex, segment né après le temps courant, délai à un pas près, sommes en `u64` aux plus grandes
  valeurs) ; les bornes du rayon et les points non finis (l'égalité au rayon compte, un rayon nul trouve un point sur le
  segment, un rayon négatif ou `NaN` ne trouve rien, un rayon infini atteint un point hors du cube) ; l'index vide,
  l'égalité de distance (le plus petit numéro), un point hors du cube et un long segment vu près de son départ ;
  `chercher_si` (un candidat écarté laisse trouver le suivant, tous écartés ne donnent rien, `retenu` ne voit que des
  candidats et reçoit leur point le plus proche, une plaque bloquée écarte le plus proche derrière elle).

## Ce qu'on voit

`scenarios/colonie-anastomose.txt` écrit `cube 32 32 32`, `substrat 1.0 0.15`, `spore 16 16 16`,
`croissance 0.4 6 35 20`, `couplage 0.1 0.002`, `duree 50` et `anastomose 0.5 10`. C'est `colonie-cube.txt` plus la
dernière ligne, avec deux réglages changés. Le couplage `0.1 0.002` est celui de `scenarios/couplage.txt`, la scène 2D
qui s'anastomose, au lieu de `0.1 0.5` : le substrat ne s'épuise presque pas, et les pointes avancent partout au même
pas. La durée passe de 44 à 50 pas, et le réglage de l'anastomose, `rayon 0.5` et `délai 10`, est celui de la 2D : une
pointe qui arrive à 0,5 case au plus d'un segment laissé par un autre apex au moins 10 pas plus tôt s'y fusionne et
cesse de croître. Le substrat presque intact et la durée plus longue servent à rendre l'anastomose visible : en volume,
deux hyphes se croisent bien plus rarement que dans le plan, et il faut une colonie plus dense. Ces réglages sont un
choix pour voir, pas une mesure.

Les deux aperçus de l'étape 24, dans `apercus/`, donnent à voir la colonie de `colonie-anastomose` à la fin de ses
50 pas, à la graine 1, chaque segment teinté selon sa profondeur, du bleu au jaune ; chaque soudure y est un carré
magenta. Ce sont des images pour l'œil, pas une preuve ; les empreintes et les comptes sont ceux des tests.

## Les limites

- d'une graine à l'autre, le nombre d'anastomoses varie beaucoup : de zéro à près de neuf cents sur les graines 1 à 40,
  et cinq de ces graines n'en font aucune ; le test n'exige 86 qu'à la graine 1 ;
- à la graine 1, la première anastomose vient tard, quand la colonie est dense : au pas 43 sur 50, et les huit derniers
  pas portent les 86 ;
- les empreintes et les comptes sont ceux de la graine 1 ;
- l'index alloue une `Vec` par case du cube dès sa construction, vide ou non : pour `colonie-anastomose`, 33³ = 35 937
  listes ; c'est à l'appelant de borner le cube ;
- la page de la colonie (`docs/colonie.html`) montre cette scène depuis l'étape 25.

# Les scènes du volume sur la page (étape 25, marche 2 de la 3D)

## Ce que fait le code

La page de la colonie (`docs/colonie.html` et `docs/colonie.js`) passe à cinq scènes, et son module WebAssembly
(`src/vitrine_colonie3d.rs`, embarqué dans `docs/mycelium.wasm` comme celui des autres pages) gagne quatre lectures.
`mycelium_colonie_choisir` prend un numéro de 0 à 4 : 0 pour `colonie-cube` et 1 pour `colonie-goutte` (étape 20),
2 pour `colonie-chimio` (étape 22), 3 pour `colonie-mur` (étape 23), 4 pour `colonie-anastomose` (étape 24). Ces
numéros sont fixes ; choisir ne vaut que pour le démarrage suivant, et tient jusqu'à un autre choix ; ce démarrage
relit le texte embarqué et reconstruit la colonie, soudures comprises, avec la graine donnée.

Les quatre lectures nouvelles sont `mycelium_colonie_nb_obstacles` et `mycelium_colonie_obstacle(i, k)`, qui donnent
les lignes `obstacle` du scénario (leurs deux coins `x0`, `y0`, `z0`, `x1`, `y1`, `z1`, bornes comprises), puis
`mycelium_colonie_anastomoses` et `mycelium_colonie_soudure(i, k)`, qui donnent le nombre d'anastomoses et le lieu de
chacune. Comme les autres, elles ne font que lire ; au-delà du dernier élément, et avant tout démarrage, elles rendent
0 ou `NaN` selon qu'elles rendent un entier ou un flottant.

Une **soudure** est le point où une pointe s'est anastomosée : l'arrivée du segment qu'elle a laissé pendant le pas de
son anastomose. La colonie ne garde que leur nombre ; la vitrine les relève en avançant pas par pas, chaque pas à la
fois (`avancer_n` est `n` appels à `avancer`). Après chaque pas, chaque segment laissé pendant ce pas, dans l'ordre des
segments, dont l'apex est devenu inactif, donne une soudure à son arrivée. La règle est exacte : un apex laisse au plus
un segment par pas ; il n'en laisse aucun quand il s'arrête contre un obstacle ou contre le bord du cube ; après son
segment, seule l'anastomose peut le rendre inactif, et une pointe née pendant le pas n'agit qu'au suivant. Il y a donc
toujours autant de soudures que d'anastomoses, dans l'ordre où elles sont arrivées.

La page dessine chaque obstacle en pavé translucide, de la case `x0` à la case `x1` et de même en `y` et `z`, bornes
comprises ; chaque soudure est un point magenta, qui ne paraît que quand le pas de son anastomose a fini de pousser ;
et la mesure « Soudures » montre leur nombre. La légende du mur et celle de la soudure ne s'affichent que lorsque la
scène en a.

## La référence

Aucune : c'est un affichage. Les scènes 2, 3 et 4 sont celles des étapes 22 à 24, inchangées ; les scènes 0 et 1,
celles de l'étape 20, le sont aussi (la scène 3 pousse autrement depuis l'étape 36, son scénario est le même). La page ne
calcule rien : elle lit le module et dessine.

## Ce que les tests vérifient

Quatre groupes, dans `tests/etape_25_artefact.rs` :

- la forme du module : les quatre exportations nouvelles et leurs signatures (`u32` en `i32`, `f64` en `f64`), aucune
  importation, et `memory` seule exportation qui ne soit pas une fonction ;
- le module lu par Node pour les scènes 2, 3 et 4 : les quatre lectures d'avant tout démarrage, le refus de
  `choisir(5)` et de `choisir(4294967295)` sans rien changer, puis, pour chaque scène, le départ et les morceaux
  `1, 0, 9`, le reste de la durée, et l'état de chacun (temps, durée, comptes, SHA-256 des segments, obstacles,
  SHA-256 des soudures, empreinte), comparés chaîne pour chaîne à `Colonie3d` construit sans passer par la vitrine ;
- la fin de chaque scène : l'empreinte de `references/`, les quatre obstacles de `colonie-mur` dans l'ordre du
  fichier, 86 anastomoses et 86 soudures pour la scène 4, aucune pour les scènes 2 et 3 ;
- la vitrine native : mêmes lignes que `Colonie3d`, mêmes bords pour un obstacle ou une soudure au-delà du dernier, et
  avancer d'un coup toute la durée donne les mêmes soudures que par morceaux.

Cinq groupes, dans `tests/etape_25_page.rs` :

- le `<select id="scene">` a cinq `<option>`, de valeurs `"0"` à `"4"`, dans l'ordre ;
- `colonie.js` emploie les quatre fonctions nouvelles, et chaque nom `mycelium_…` qu'il emploie est une exportation du
  module ;
- les cinq empreintes écrites dans `colonie.js`, lues dans l'ordre du fichier, sont celles des cinq scènes dans
  l'ordre de leurs numéros ;
- `colonie.html` a les éléments d'ids « soudures », « legende-mur » et « legende-soudure », et `colonie.js` les
  demande par `getElementById` ;
- `colonie.js` est du JavaScript valide (`node --check`).

Deux tests de l'étape 21 changent avec elle : dans `tests/etape_21_artefact.rs`, le numéro refusé passe de 2 à 5 ;
dans `tests/etape_21_page.rs`, `colonie.js` écrit cinq empreintes au lieu de deux.

## Ce qu'on voit

La page ouvre sur la scène 0, « Nourriture partout » : la spore au centre d'un cube où la nourriture est partout la
même ; rien n'oriente les filaments, qui marchent au hasard et se ramifient ; partis d'une seule pointe, ils s'ouvrent
en éventail du côté où elle est partie et atteignent la paroi avant de s'ouvrir tout à fait. Ni pavé ni soudure : ni
la légende du mur ni celle de la soudure ne paraissent.

La scène 1, « Peu de nourriture, une goutte », a peu de nourriture partout et une goutte de 3 000 unités à 10 cases de
la spore ; un filament avance d'autant moins qu'il a peu à manger, et la colonie s'étend du côté de la goutte. La
scène 2, « La goutte, sentie par les pointes », garde la même goutte, mais les pointes la sentent : à chaque pas, une
pointe se penche d'au plus 10 degrés vers le côté où il y a plus de nourriture, et la colonie file vers la goutte et
s'y nourrit ; avec la graine 1, elle laisse quatre fois plus de filaments que sans.

La scène 3, « Un mur percé d'une fenêtre », a un mur de deux cases d'épaisseur qui coupe le cube, percé en son centre
d'une fenêtre de 4 × 4 cases ; la spore est d'un côté, une goutte de l'autre, qui ne diffuse que par la fenêtre ; une
pointe qui touche le mur (ou, depuis l'étape 36, le bord du cube) sous moins de 35 degrés le longe, plus de face elle
s'arrête et jusqu'à deux pointes repartent le long. Le mur est le pavé translucide — quatre pavés, en vérité, qui
laissent la fenêtre ouverte — et sa légende paraît ; les soudures restent absentes.

La scène 4, « Des filaments qui se soudent », a la nourriture partout et une règle de plus : une pointe qui arrive à
une demi-case au plus d'un filament laissé par une autre pointe il y a 10 pas ou plus s'y soude et cesse de pousser
(l'anastomose). En volume, deux filaments se croisent rarement : avec la graine 1, la première soudure vient au pas 43
sur 50. Les points magenta paraissent alors, un par soudure, et la mesure « Soudures » les compte.

Dans les cinq scènes, la caméra tourne autour du cube, les filaments sont teintés du bleu au jaune selon le pas de leur
naissance, et le panneau des mesures donne le pas, les filaments, les pointes, les ramifications, les soudures et la
nourriture restante ; à la fin de la scène, l'empreinte s'affiche et le verdict dit si c'est celle du fichier de
`references/` de la scène, à la graine 1.

## Les limites

- le dessin lui-même n'est vérifié par aucun test : seuls les nombres que la page lit le sont ;
- les soudures sont relevées par la vitrine en avançant pas par pas ; la colonie n'en garde que le nombre, pas le
  lieu ;
- à chaque démarrage, la page joue une fois la scène entière sans rien dessiner, pour réserver ses tampons à la taille
  finale, puis repart du pas 0 avec la même graine, donc à l'identique ;
- le passage par la fenêtre et les anastomoses dépendent beaucoup de la graine : scène du mur, graines 1 à 20, de 0,4 %
  (graine 12) à 72,5 % (graine 17) des segments dont l'arrivée est au-delà du mur (`x ≥ 18`), 19,3 % à la graine 1, et
  aucun à la graine 38 (mesuré à l'étape 36, le bord du cube étant un mur ; à l'étape 25, de 0 à 66,5 %, et 7,4 % à la
  graine 1) ; scène de l'anastomose, graines 1 à 10, de 0 (graines 2 et 5) à 235 (graine 8) anastomoses, 86 à la graine 1.
  Les tests ne fixent que la graine 1 ; pour la scène du mur, ceux de l'étape 36 refont aussi les graines 2 à 20 et la 38.

# Le moule en volume (étape 26, marche 3 de la 3D)

## Ce que fait le code

Le module `src/moule3d.rs` est le portage en volume du moule du plan (section « Le moule (étape 10, M1) », plus
haut). Un **moule** est un ensemble de cases libres du cube, la *cavité* ; tout le reste est un obstacle. Comme dans
le plan, c'est un **préprocesseur de scénario** : une ligne `moule …` est remplacée, en texte, par les lignes
`obstacle x0 y0 z0 x1 y1 z1` qui bloquent le complément de la cavité (`developper_3d`). Le noyau de la colonie en
volume (étapes 20 à 24) et la lecture des scénarios ne sont pas touchés : ils lisent le texte développé, et un
scénario de moule est pour eux un scénario ordinaire. Sans ligne `moule`, le texte est rendu octet pour octet. La
ligne `moule` se lit mot à mot : forme inconnue, nombre de mots faux ou mot qui n'est pas un entier décimal non
signé (`u64` pour la graine, `usize` pour le reste) donnent `LigneInvalide` avec son numéro ; une seconde ligne
`moule`, `MoulesEnDouble` ; une ligne `moule` avant toute ligne `cube` bien formée, `CubeAbsent` — la dernière
`cube` bien formée avant elle l'emporte. Les refus se lisent dans cet ordre, puis viennent ceux de `obstacles_3d`.
Une ligne vide ou qui commence par `#` est ignorée et conservée dans le texte rendu.

**Les formes** (`Forme3d`, `libres_3d`). Cinq, chacune avec sa ligne :

- `moule pave x0 y0 z0 x1 y1 z1` : le pavé, bornes comprises ;
- `moule coquille x0 y0 z0 x1 y1 z1 epaisseur` : une brique creuse, les cases du pavé à moins de `epaisseur` cases
  d'une de ses six faces ; quand `2 · epaisseur` atteint le plus petit côté du pavé, c'est le pavé plein ;
- `moule boule cx cy cz rayon` : les cases telles que `(x − cx)² + (y − cy)² + (z − cz)² ≤ rayon²` ;
- `moule tore cx cy cz grand_rayon petit_rayon` : un tore d'axe `z`, les cases telles que
  `(ρ − R)² + (z − cz)² ≤ r²`, avec `ρ² = (x − cx)² + (y − cy)²` ;
- `moule labyrinthe colonnes rangees etages couloir graine` : un labyrinthe parfait en volume (plus bas).

Tout se calcule **en entiers**, comme dans le plan : la boule par ses carrés, sans racine ; le tore avec
`s = (x − cx)² + (y − cy)²`, `d = (z − cz)²` et `A = s + R² + d − r²` : la case est dans le tore si `A ≤ 0`, ou si
`A > 0` et `A² ≤ 4 R² s` — c'est `(√s − R)² + d ≤ r²` élevé au carré, sans racine.

Le **contrat des formes** : un pavé ou une coquille à l'envers, une épaisseur nulle, un tore de petit rayon au moins
égal au grand, un labyrinthe dont un des quatre nombres vaut 0 donnent `FormeInvalide` ; une cavité qui sort du cube
(une case au-delà d'une dimension, ou de coordonnée négative comme un `cx − rayon`), `HorsDuCube`. La forme
invalide l'emporte sur le hors-cube, et un cube de dimension nulle ne contient aucune forme valide. Les contrôles se
font avant toute allocation, sur des entiers qui ne débordent pas : des paramètres énormes donnent une erreur, pas
une panique.

**La découpe** (`obstacles_3d`). Le complément de la cavité est découpé en pavés, de la même façon que dans le plan,
une dimension de plus : chaque tranche `z` est découpée comme la grille du plan, ligne par
ligne, où les suites maximales de cases bloquées d'une ligne prolongent le rectangle de mêmes bornes de la ligne
`y − 1` ; puis, de tranche en tranche, un rectangle de la tranche `z` prolonge le pavé de même rectangle qui
finissait à `z − 1`, et un pavé non prolongé est fermé. Le résultat est trié par `(z0, y0, x0)` croissants ; les
pavés sont dans le cube, deux à deux disjoints, d'union exactement le complément de la cavité ; une cavité qui est
tout le cube donne une liste vide.

**Le labyrinthe.** Pas `q = couloir + 1` ; la chambre `(c, r, e)` est le pavé `x ∈ [c q + 1, c q + couloir]`, de
même en `y` et en `z`, et les murs sont les plans `x = c q`, `y = r q`, `z = e q`, le contour compris. Le labyrinthe
occupe `colonnes q + 1` × `rangees q + 1` × `etages q + 1` cases dans le coin `(0, 0, 0)` du cube ; au-delà, tout
est bloqué. Un passage entre deux chambres voisines ouvre, dans leur mur commun, les `couloir²` cases en face de la
chambre. La génération est celle du plan, une direction de plus : une recherche en profondeur aléatoire, une pile
qui part de la chambre `(0, 0, 0)`, et les voisines non visitées essayées dans un ordre fixe, `(c, r − 1, e)`,
`(c + 1, r, e)`, `(c, r + 1, e)`, `(c − 1, r, e)`, `(c, r, e − 1)`, `(c, r, e + 1)` ; s'il y en a `n ≥ 1`, un tirage
`Alea::suivant() % n` choisit la `i`-ième, même quand `n = 1` — sauter ce tirage décalerait toute la suite. Le
résultat est **parfait au niveau des chambres** : un arbre couvrant de `N` chambres, `N − 1` passages, et
`N couloir³ + (N − 1) couloir²` cases libres.

**Le remplissage.** `cases_atteintes` donne les cases où **finit** au moins un segment de la colonie (son arrivée,
règle du plancher ; une coordonnée sur la face haute compte dans la dernière case) ; `part_remplie` les divise par
les cases non bloquées du substrat, en `f64`, et rend `0.0` pour une cavité vide ; `courbe_de_remplissage_3d` rend
un point au temps présent, puis, tant que la colonie n'a pas atteint `jusqu_au_pas`, un `avancer` et un point, en
l'avançant en place : une colonie déjà à son temps n'a qu'un point.

## La référence

C'est le moule du plan (section « Le moule (étape 10, M1) », plus haut) : des formes données en cases, un
préprocesseur de scénario qui remplace une ligne par des lignes `obstacle`, une découpe en pavés au lieu de
rectangles, et le même labyrinthe parfait engendré par une recherche en profondeur. Le pavé, la boule, le tore et
le labyrinthe correspondent à la brique, au disque, à l'anneau et au labyrinthe du plan ; la coquille (une brique
creuse) n'a pas d'équivalent en 2D, et le L du plan n'a pas d'équivalent en volume.

Le dépôt ne cite **aucune source publiée** pour le moule, ni en 2D ni en 3D : aucune publication ne valide « la
colonie remplit un moule de cette forme ». Le moule est un **choix** du dépôt, et son passage au volume est
**dérivé** : les mêmes formules en entiers avec une coordonnée de plus, la même découpe tranche après tranche, la
même recherche en profondeur ; rien ici ne le publie. Le module ne dit rien non plus de la raideur ni de la
résistance d'un vrai matériau.

## Ce que les tests vérifient

Sept groupes, dans `tests/etape_26_moule3d.rs` :

- les formes recalculées dans le test, case par case en `i128`, sur dix cas (la `boule` de rayon 0, 1 et 2 :
  1, 7 et 33 cases ; le `tore` 2/1 : 36, le 3/2 : 216, le 10/0 : 12 ; la `coquille` d'épaisseur 1 et 2 : 56 et 64 ;
  le `pavé` : 8 et 64), le tore de petit rayon 0 dont les douze cases sont écrites à la main, et les trois formes des
  scènes dans 32³ avec leur nombre de cases et le `sha` de la cavité : la boule de rayon 14 (11 513 cases), le tore
  10/4 (2 992) et la coquille d'épaisseur 3 (11 304, soit 28³ − 22³) ;
- le contrat des formes : `FormeInvalide` sur chaque faute (pavé et coquille à l'envers sur chacun des trois axes,
  épaisseur nulle, tore de petit rayon égal ou plus grand que le grand, labyrinthe dont un des quatre nombres vaut
  0), `HorsDuCube` à chaque bord et sur chaque axe (boule, tore, pavé, labyrinthe trop grand d'une case),
  `FormeInvalide` qui l'emporte sur `HorsDuCube`, les sept formes valides refusées dans sept boîtes de dimension
  nulle, des paramètres énormes (`usize::MAX`) qui donnent une erreur sans panique, et la boule qui touche
  exactement les six faces, acceptée ;
- la découpe, sur dix-huit formes : chaque pavé est dans le cube et à l'endroit, deux pavés sont disjoints, leur
  union est exactement le complément de la cavité, et la liste est triée par `(z0, y0, x0)` ; une cavité qui est
  tout le cube donne une liste vide ; les nombres de pavés des formes des scènes et du labyrinthe (boule 14 : 570,
  tore 10/4 : 291, coquille 3 : 7, labyrinthe 3 × 3 × 3 de couloir 4, graine 4 : 37) ; et le cas exact du pavé 1..=2
  dans 4³, ses six pavés dans l'ordre ;
- le labyrinthe, sur cinq cas : le nombre de cases libres vaut la formule `N couloir³ + (N − 1) couloir²` et le
  nombre écrit (2 144 pour le 3 × 3 × 3 de couloir 4, 16 092 pour le 4 × 4 × 4 de couloir 6) ; chaque chambre est
  libre en entier et `chambre_3d` la donne exactement, `centre_de_la_chambre_3d` aussi sur trois chambres ; chaque
  mur commun est un passage entier ou un mur plein, il y a exactement `N − 1` passages, le graphe des chambres est
  connexe (un arbre) et toutes les cases libres sont reliées par leurs six voisines ; deux `sha` de la cavité
  (graines 1 et 4 du 3 × 3 × 3) et trois nombres de pavés (36, 37 et 79) ;
- `developper_3d` : sans ligne `moule`, le texte est rendu tel quel (les cinq scènes et un texte à fins `\r\n`, à
  commentaire, à lignes vides et sans saut de ligne final) ; avec une ligne, elle est remplacée en place par ses
  lignes `obstacle` (le cas exact du pavé 1..=2 dans 4³, puis les quatre textes de la boule, du tore, de la coquille
  et du labyrinthe, avec leur nombre de lignes — 571, 292, 8 et 38 — et le `sha` des octets) ; l'ordre des refus
  (`LigneInvalide` à sa ligne pour une forme inconnue, un nombre de mots faux, un mot signé, un mot écrit avec un
  point ou une graine au-delà de `u64` ; `MoulesEnDouble` ; `CubeAbsent` quand le `cube` manque, vient après ou est
  mal formé ; puis `FormeInvalide` et `HorsDuCube`) ; et le scénario complet de la boule, développé, lu et construit,
  la spore au centre dans la cavité, et la même spore hors de la cavité refusée par la lecture du texte développé
  (`DansUnObstacle`) ;
- le remplissage : `colonie-cube` à la fin de sa durée atteint 828 cases sur 32 768, et sa part vaut
  0,0252685546875 ; le rejeu des arrivées de tous les segments redonne les cases atteintes pour trois scènes et pour
  la boule (8 705 cases atteintes sur 11 513 libres à la fin) ; la courbe de la boule fait 101 points, ne décroît
  jamais, et finit au pas 100 sur 8 705 atteintes et la part 0,756101797967515 ; le cas fait à la main « DROITE »
  (une pointe droite de pas 0,5 dans un pavé de 64 cases, trois graines, les cases atteintes pas à pas écrites) ; et
  une colonie déjà à son temps n'est pas avancée par la courbe ;
- sans moule, rien ne change : les cinq scènes gardent l'empreinte de leur fichier de `references/`.

## Ce qu'on voit

Rien à l'écran : aucune scène de `scenarios/`, aucun aperçu et aucune page n'emploie encore le moule ; ce qu'on voit,
ce sont les nombres du test. Le scénario de la boule y est écrit en clair (`cube 32 32 32`, `substrat 1.0 0.15`,
`moule boule 16 16 16 14`, `spore 16 16 16`, `croissance 1.0 12 35 20`, `couplage 0.1 0.5`, `thigmotropisme 35`,
`duree 100`) : développé, il porte 570 lignes `obstacle`, sa cavité fait 11 513 cases, et à la graine 1 la colonie en
atteint 8 705 à la fin des 100 pas, soit 75,6 %. Le cas « DROITE » est le pavé 2..=5 dans 8³ : 64 cases libres, une
pointe droite de pas 0,5, sans ramification ; les cases atteintes y valent 0, 1, 2, 2 puis 3 dès le pas 4 (graine 1),
et 0, 1, 2 puis 2 dès le pas 3 (graines 2 et 3).

## Les limites

- une case est dite atteinte quand un segment y **finit** : un segment qui la traverse sans y finir ne la compte
  pas, et la part remplie sous-estime ce que la colonie a occupé — c'est la règle du temps de sortie du plan ;
- une boule ou un tore se découpent en des centaines de pavés : 570 pour la boule de rayon 14, 291 pour le tore
  10/4, contre 7 pour la coquille d'épaisseur 3 ; un scénario développé porte donc des centaines de lignes
  `obstacle` (571 lignes pour la boule, `cube` compris) ;
- le moule est à l'échelle du cube de la colonie, pas d'un objet : les formes se comptent en cases d'un cube de 32
  cases de côté, rien ne leur donne une taille physique, et les formes courbes sont des escaliers de cases ;
- les scènes de l'étape 27 l'emploient, et la page de la colonie (`docs/colonie.html`) le montre depuis l'étape 28.

# Les formes en volume (étape 27, marche 3 de la 3D)

## Ce que fait le code

Rien de neuf dans `src/` : l'étape 27 emploie le moule en volume de l'étape 26 et le noyau de la colonie en volume
(étapes 20 à 24) tels quels. Chacune des quatre scènes de `scenarios/` porte une ligne `moule`, que `developper_3d`
remplace par ses lignes `obstacle` avant la lecture ; le scénario lu par le noyau est un scénario ordinaire. Ce sont
`colonie-boule.txt` (`moule boule 16 16 16 14`, la spore au centre d'un cube de 32), `colonie-coquille.txt`
(`moule coquille 2 2 2 29 29 29 3`, une brique creuse aux parois de 3 cases, la spore dans la paroi `x = 2`),
`colonie-tore.txt` (`moule tore 16 16 16 10 4`, l'anneau d'axe `z`, la spore dans l'anneau à 10 cases du centre sur
l'axe `x`) et `colonie-labyrinthe.txt` (`moule labyrinthe 3 3 3 4 4`, le labyrinthe de graine 4 dans un cube de 16, la
spore au centre de la première chambre et une goutte au centre de la dernière, la sortie).

Les réglages de croissance sont ceux de `colonie-cube`, sauf deux pris à `colonie-mur` : le pas d'une case (au lieu de
0,4) et la ramification tous les 12 pas en moyenne (au lieu de 6), pour que la colonie gagne la paroi avant la fin de sa
durée avec moins de filaments ; `thigmotropisme 35`, le seuil de `colonie-mur` (ligne absente de `colonie-cube`), fait
longer une paroi ou s'y partager une pointe qui la touche. La coquille et le tore reprennent les réglages de la boule, avec leurs durées propres (95 et
130 pas, contre 100 pour la boule). Le labyrinthe change de cube (16 au lieu de 32), prend à `colonie-chimio` sa goutte
de 3 000 et son `chimiotropisme 10`, qui mène les pointes vers la sortie, et dure 120 pas. Ces réglages sont un
**choix pour voir**, pas un calage.

## La référence

Aucune publication ne valide « la colonie remplit un moule de cette forme » : c'est un **choix** du dépôt, pour le
moule du plan comme pour son passage au volume (section « Le moule en volume (étape 26, marche 3 de la 3D) », plus
haut). Les deux mécanismes que ces scènes mettent en jeu ont, eux, leur source : le seuil de 35° du thigmotropisme est
celui de M. Held, O. Kašpar, C. Edwards et D. V. Nicolau, « Intracellular mechanisms of fungal space searching in
microenvironments », *PNAS* 116(27):13543–13552 (2019) (section « Les obstacles et le thigmotropisme en volume (étape
23, marche 2 de la 3D) »), et la force de 10 du chimiotropisme est celle de `colonie-chimio` (D. Turrà, M. El Ghalid,
F. Rossi et A. Di Pietro, *Nature* 527:521–524 (2015) ; S. Hopkins et G. P. Boswell, *Fungal Ecology* 5:124–136
(2012)), section « Le chimiotropisme en volume (étape 22, marche 2 de la 3D) », plus haut. Leur emploi dans ces quatre
formes, les réglages de croissance et les durées ne viennent d'aucune mesure : ce sont des choix de scène.

## Ce que les tests vérifient

La boule (`tests/etape_27_boule.rs`) : les empreintes de la graine 1 au temps 0, après 1 et après 10 pas, puis celle de
`references/colonie-boule.empreinte` à la fin, et l'empreinte de la fin des graines 2 et 3 ; les comptes de la fin,
29 560 segments, 4 241 ramifications, 2 874 pointes actives et 4 242 apex ; les 570 lignes `obstacle` du texte
développé, aucune ligne `moule`, 570 pavés lus, la spore au centre dans une case libre et aucune nourriture ; la cavité
respectée aux graines 1 à 3, chaque segment `Libre` pour `traverser_3d` et ses deux bouts dans le cube ; le remplissage,
11 513 cases libres, 8 705 cases atteintes à la fin de la graine 1 et la part 0,756101797967515, 8 612 et 9 042 cases
aux graines 2 et 3, et le rejeu des arrivées qui redonne 8 705 ; et la propriété de la forme, toute arrivée à moins de
15,5 cases du centre de la case de la spore, aux trois graines.

La coquille (`tests/etape_27_coquille.rs`) : les mêmes empreintes, celles de `references/colonie-coquille.empreinte` à
la fin, et les comptes de la fin, 35 835 segments, 4 730 ramifications, 3 785 pointes et 4 731 apex ; les 7 lignes
`obstacle`, la spore `(3, 16, 16)` et la cavité respectée aux trois graines ; le remplissage, 11 304 cases libres
(28³ − 22³), 7 662 cases atteintes à la fin de la graine 1 et la part 0,6778131634819533, 7 809 et 6 906 aux graines 2
et 3, le rejeu qui redonne 7 662 ; et la propriété de la forme, chacune des six parois avec plus de 1 000 cases
atteintes aux trois graines, et pour la graine 1 les six valeurs [1 593, 1 704, 1 413, 1 858, 1 414, 1 860] dans
l'ordre `x ≤ 4`, `x ≥ 27`, `y ≤ 4`, `y ≥ 27`, `z ≤ 4`, `z ≥ 27`.

Le tore (`tests/etape_27_tore.rs`) : les mêmes empreintes, celle de `references/colonie-tore.empreinte` à la fin, et
les comptes, 22 914 segments, 3 016 ramifications, 2 185 pointes et 3 017 apex ; les 291 lignes `obstacle`, les 2 992
cases libres de la cavité, la spore `(26, 16, 16)` et la cavité respectée aux trois graines ; le remplissage, 2 455
cases atteintes à la fin de la graine 1 et la part 0,8205213903743316, 2 557 et 2 510 aux graines 2 et 3, le rejeu qui
redonne les mêmes cases ; et la propriété de la forme, plus de 500 cases atteintes dans chacun des quatre quarts du plan
de dessus aux trois graines, et la case `(6, 16, 16)`, à l'opposé de la spore, atteinte aux graines 1 et 3.

Le labyrinthe (`tests/etape_27_labyrinthe.rs`) : les mêmes empreintes, celle de `references/colonie-labyrinthe.empreinte`
à la fin, et les comptes, 31 080 segments, 4 591 ramifications, 3 349 pointes et 4 592 apex ; les 37 lignes `obstacle`,
la spore et la goutte dans une case libre, et la cavité respectée aux trois graines ; le remplissage, 2 144 cases
libres, 1 587 cases atteintes à la fin de la graine 1 et la part 0,7402052238805971, 1 236 et 1 240 aux graines 2 et 3,
et le rejeu qui redonne les cases atteintes ; et la propriété de la forme, la chambre de sortie (`chambre_3d(4, 2, 2,
2)` : les cases 11 à 14 sur chaque axe) atteinte pour la première fois au pas 70 à la graine 1, au pas 94 à la graine 2
et au pas 92 à la graine 3, sans aucune arrivée dans cette chambre avant ces pas.

Les quatre ont en commun : les empreintes au temps 0, après 1 et après 10 pas, celle de `references/` à la fin et celle
de la fin des graines 2 et 3 ; le texte développé avec le nombre dit de lignes `obstacle` et plus aucune ligne `moule`,
et la spore comme chaque nourriture dans une case libre (aucune nourriture pour la boule et le tore) ; la cavité
respectée aux graines 1 à 3 ; la courbe de remplissage, un point par pas jusqu'à la durée, le même nombre de cases
libres à chaque point, des cases atteintes qui ne décroissent jamais, et un dernier point que le rejeu des arrivées
redonne (la boule et la coquille vérifient aussi le rejeu aux graines 2 et 3) ; et les invariants, à chaque graine : un
apex pour la spore plus un par ramification, la masse du départ moins `cout · longueur()` des segments égale la masse
finale à 1e-9 près en relatif, `avancer_n(n)` et `n` appels à `avancer` donnent les mêmes octets, une même graine donne
les mêmes octets, et les graines 1 et 2 diffèrent.

## Ce qu'on voit

Les huit aperçus de l'étape 27, dans `apercus/`, donnent à voir chaque scène à la graine 1 et à la fin de sa durée, en
deux vues de 256 × 256 pixels : de dessus (`x` en largeur, `y` en hauteur) et de côté (`x` en largeur, `z` en hauteur,
`z = 0` en haut), à 8 pixels par case (16 pour le cube de 16 du labyrinthe). Une case de la vue dont toute la profondeur
est bloquée est en gris ardoise, une case dont une partie seulement l'est en gris plus sombre ; la couleur de chaque
segment dit sa profondeur, `t = z_milieu / profondeur`, du bleu au jaune, et un carré blanc entoure la goutte quand il y
en a une.

La boule montre, de dessus, un disque en escalier empli de segments bleus et jaunes sur le gris ardoise du dehors, et,
de côté, le même disque avec le bleu en haut et le jaune en bas. La coquille montre un cadre gris ardoise (les parois de
la brique creuse) et, à l'intérieur, des filaments bleus et jaunes jusque sur les bords ; de côté, le même cadre, avec le
bleu en haut et le jaune en bas. Le tore montre, de dessus, un anneau en escalier autour d'un trou sombre, empli de
filaments bleus et jaunes ; de côté, une bande horizontale bleu-vert semée de points sombres, sur le gris ardoise du
dehors. Le labyrinthe montre, dans les deux vues, un quadrillage de murs gris autour de neuf chambres remplies de
filaments bleus et jaunes, et le carré blanc de la goutte dans la chambre du bas à droite.

Ce sont des images pour l'œil, pas une preuve ; les empreintes et les comptes sont ceux des tests.

## Les limites

- la part atteinte plafonne sous 1 : 0,756 pour la boule, 0,678 pour la coquille, 0,821 pour le tore et 0,740 pour le
  labyrinthe à la graine 1, et au mieux 0,855 (le tore à la graine 2). Une case est dite atteinte quand un segment y
  finit, et une case contre une paroi en reçoit rarement l'arrivée : la part sous-estime ce que la colonie a occupé, et
  ne peut guère approcher 1 ;
- d'une graine à l'autre, elle varie : sur les graines 1 à 3, de 0,748 à 0,785 pour la boule (8 612 à 9 042 cases), de
  0,611 à 0,691 pour la coquille (6 906 à 7 809), de 0,821 à 0,855 pour le tore (2 455 à 2 557) et de 0,576 à 0,740
  pour le labyrinthe (1 236 à 1 587) ;
- la colonie part d'une seule pointe : la spore est le seul apex du départ, et les formes ne se remplissent que par les
  ramifications (de 3 016 pour le tore à 4 730 pour la coquille, graine 1) ;
- les empreintes de `references/` et les comptes sont ceux de la graine 1 ; les tests écrivent aussi l'empreinte de la
  fin des graines 2 et 3, sans leurs comptes ;
- la page de la colonie (`docs/colonie.html`) montre ces scènes depuis l'étape 28.

# Les moules sur la page (étape 28, marche 3 de la 3D)

## Ce que fait le code

La page de la colonie (`docs/colonie.html` et `docs/colonie.js`) passe à neuf scènes, et son module WebAssembly
(`src/vitrine_colonie3d.rs`, embarqué dans `docs/mycelium.wasm` comme celui des autres pages) gagne une lecture.
`mycelium_colonie_choisir` prend un numéro de 0 à 8 : 0 pour `colonie-cube` et 1 pour `colonie-goutte` (étape 20), 2
pour `colonie-chimio` (étape 22), 3 pour `colonie-mur` (étape 23), 4 pour `colonie-anastomose` (étape 24), 5 pour
`colonie-boule`, 6 pour `colonie-tore`, 7 pour `colonie-coquille` et 8 pour `colonie-labyrinthe` (étape 27). Le
tableau de la doc du module les donne dans cet ordre, avec le fichier de `scenarios/` et l'étape qui l'a apporté. Ces
numéros sont fixes ; choisir ne vaut que pour le démarrage suivant, et tient jusqu'à un autre choix ; ce démarrage
développe la scène par `developper_3d` (sa ligne `moule`, s'il y en a une, devient des lignes `obstacle`), la lit par
`lire_scenario_colonie3d` et la construit par `Colonie3d::nouvelle` avec la graine donnée.

La lecture nouvelle est `mycelium_colonie_part_remplie`, qui rend `part_remplie` de la colonie en cours : les cases
non bloquées où finit au moins un segment, divisées par les cases non bloquées, en `f64`. Comme les autres, elle ne
fait que lire ; elle rend `NaN` avant tout démarrage, et la page la lit une fois par pas.

La page dessine le moule par **sa surface**, d'un seul tenant, au lieu d'un pavé par obstacle. Pour chaque case libre
et chacune de ses six voisines dans le cube qui est bloquée, elle pose un carré sur leur face commune, teinté selon
l'orientation de la face (les `x` les plus clairs, les `z` les plus sombres) : deux triangles par face, dans un seul
objet `Mesh`, sans lumière, la teinte seule donnant le relief. Les quatre scènes des moules sont marquées dans
`colonie.js` (`MOULES`), et pour elles la page ne pose aucun pavé d'obstacle : la légende « la paroi du moule »
paraît, celle du mur reste cachée. La mesure « Espace atteint » affiche la part en pourcentage, arrondie au dixième.
Enfin, la caméra et le brouillard se règlent sur la taille du cube : l'échelle est le plus grand côté sur 32, et la
distance de la caméra comme le brouillard la suivent.

## La référence

Aucune : c'est un affichage. Les neuf scènes sont celles des étapes 20 à 27, inchangées ; les quatre des moules sont
celles de l'étape 27, avec leur ligne `moule`, leur texte développé et leurs empreintes. La page ne calcule rien :
elle lit le module et dessine.

## Ce que les tests vérifient

Quatre groupes, dans `tests/etape_28_artefact.rs` :

- la forme du module : l'exportation nouvelle `mycelium_colonie_part_remplie` et sa signature (aucun paramètre, `f64`
  en résultat), aucune importation, et `memory` seule exportation qui ne soit pas une fonction ;
- le module lu par Node pour les scènes 5, 6, 7 et 8 : la part d'avant tout démarrage (`NaN`), le refus de
  `choisir(9)` et de `choisir(4294967295)` sans rien changer, puis, pour chaque scène, le départ et les morceaux
  `1, 0, 9`, le reste de la durée, et l'état de chacun (temps, durée, dimensions, comptes, SHA-256 des obstacles, bits
  de la part remplie, empreinte), comparés chaîne pour chaîne à `Colonie3d` construit sans passer par la vitrine ;
- la fin de chaque scène : l'empreinte de `references/`, la part exacte (`8705 / 11513` pour la boule, `2455 / 2992`
  pour le tore, `7662 / 11304` pour la coquille et `1587 / 2144` pour le labyrinthe), le nombre d'obstacles du fichier
  et les dimensions du cube ;
- la vitrine native : mêmes lignes que `Colonie3d` pour les scènes 5 à 8, et, pour les cinq scènes d'avant (0 à 4), à
  la fin de leur durée, la part lue dans la vitrine est celle de la colonie native (828 cases sur 32 768 pour
  `colonie-cube`) ; un refus ne change ni la part ni l'empreinte de la scène en cours.

Cinq groupes, dans `tests/etape_28_page.rs` :

- les quatre dernières `<option>` du `<select id="scene">` ont les valeurs `"5"` à `"8"`, dans l'ordre, et leurs textes
  nomment la boule, l'anneau, la brique creuse et le labyrinthe ;
- `colonie.js` emploie `mycelium_colonie_part_remplie`, et chaque nom `mycelium_…` qu'il emploie est une exportation du
  module ;
- les neuf empreintes écrites dans `colonie.js`, lues dans l'ordre du fichier, sont celles des neuf scènes dans l'ordre
  de leurs numéros ;
- `colonie.html` a les éléments d'ids « part » et « legende-moule », et `colonie.js` les demande par `getElementById` ;
- `colonie.js` est du JavaScript valide (`node --check`).

Quatre tests des étapes 21 et 25 changent avec elle : dans `tests/etape_21_artefact.rs` et `tests/etape_25_artefact.rs`,
le numéro refusé passe de 5 à 9 ; dans `tests/etape_21_page.rs`, `colonie.js` écrit neuf empreintes ; et dans
`tests/etape_25_page.rs`, le `<select>` a neuf `<option>` au lieu de cinq.

## Ce qu'on voit

La page ouvre sur la scène 0, « Nourriture partout », comme avant ; les quatre scènes des moules se choisissent dans le
`<select>`.

La scène 5, « Le moule : une boule », a la colonie dans un moule en boule de 14 cases de rayon, tout le reste du cube
bloqué : partie du centre, elle atteint la paroi et la longe ; avec la graine 1, elle atteint les trois quarts de la
boule en 100 pas. Le moule se voit comme une paroi teintée en escalier autour de la cavité, à la place des pavés.

La scène 6, « Le moule : un anneau », est un anneau couché, de 10 cases de rayon et de section ronde ; la spore est dans
l'anneau, d'un côté : la colonie part dans les deux sens et en fait le tour ; avec la graine 1, elle atteint 82 % de
l'anneau en 130 pas, jusqu'au côté opposé.

La scène 7, « Le moule : une brique creuse », n'a de libres que les parois, de 3 cases d'épaisseur ; le cœur et le
dehors sont bloqués. Partie d'une paroi, la colonie gagne les cinq autres par les arêtes.

La scène 8, « Le moule : un labyrinthe », est un labyrinthe de 3 × 3 × 3 chambres reliées par des passages, un seul
chemin d'une chambre à l'autre, dans un cube de 16 cases de côté. La spore est dans la première chambre, une goutte de
nourriture dans la dernière, que les pointes sentent : avec la graine 1, la colonie atteint la dernière chambre au pas
70.

Dans les neuf scènes, la caméra tourne autour du cube, les filaments sont teintés du bleu au jaune selon le pas de leur
naissance, et le panneau des mesures donne le pas, les filaments, les pointes, les ramifications, les soudures, la
nourriture restante et l'espace atteint ; à la fin de la scène, l'empreinte s'affiche et le verdict dit si c'est celle
du fichier de `references/` de la scène, à la graine 1. Pour les scènes des moules, la légende « la paroi du moule »
paraît, et il n'y a ni pavé d'obstacle ni légende du mur.

## Les limites

- le dessin lui-même — la surface du moule, sa teinte, d'un seul tenant — n'est vérifié par aucun test : seuls les
  nombres que la page lit le sont ;
- l'espace atteint compte les cases où un filament **finit** (la règle de l'étape 26) : un segment qui traverse une
  case sans y finir ne la compte pas, et la part sous-estime ce que la colonie a occupé ;
- les quatre scènes des moules ont des dizaines de milliers de filaments à la fin — 29 560 pour la boule, 22 914 pour
  le tore, 35 835 pour la coquille et 31 080 pour le labyrinthe, à la graine 1 —, plus lourds à dessiner que ceux des
  cinq scènes d'avant.

# Le solveur creux et les poutres en volume (étape 29, marche 4 de la 3D)

La marche 4 de la 3D calcule la **raideur d'une colonie en volume**. Une colonie avait alors jusqu'à 120 000 inconnues
(20 000 nœuds, six degrés de liberté chacun ; plus du double depuis l'étape 36) ; le solveur plein de `systeme` range `n²`
nombres et coûte `n³/3` opérations : il est borné à quelques milliers d'inconnues. Mais une colonie est **un arbre plus
quelques ponts**, et un arbre éliminé feuilles d'abord ne remplit rien : sa factorisation garde les termes de sa matrice.
L'étape ajoute donc deux modules, le **solveur creux** (`src/creux.rs`) et les **poutres en volume** (`src/poutres3d.rs`),
qui posent le calcul sur un réseau abstrait. **Rien n'est relié à la colonie** : le noyau ne connaît ni l'un ni l'autre, et
la page n'en montre rien (à cette étape ; l'étape 30 le relie à la colonie, l'étape 31 le met sur la page). C'est le modèle
d'**Euler-Bernoulli**, linéaire, en petits déplacements : **le banc ne prédit pas la résistance d'un vrai matériau**.

## Les nombres, et leur statut

Les statuts sont ceux des étapes 13 à 15 : **lu à la source** (le nombre est dans un texte relu), **dérivé** (calculé à la
main, recalculé en fractions exactes à part du dépôt), **choix** (décidé par ce banc). **Vérifié par le calcul** : la forme
est la forme classique, qu'aucun texte lu ne donne en entier, et les tests la recomparent à `Tᵀ k T`.

| Quoi | D'où | Statut |
|---|---|---|
| La matrice 12 × 12 de la poutre en volume (six degrés de liberté par nœud, section ronde) | Politechnika Warszawska, *Finite element method 1 – lecture notes : Trusses and frames*, page 10, lue par son texte ; trois termes lus avec réserve | **lu à la source** en partie ; le reste de la forme classique, **vérifié par le calcul** |
| La même matrice, chez McGuire, Gallagher et Ziemian | aucun texte lu | **pas lus** |
| Les algorithmes du creux : l'arbre d'élimination, le motif de `L`, la factorisation ligne par ligne | T. A. Davis, *Direct Methods for Sparse Linear Systems*, SIAM 2006, ch. 4 (`cs_etree`, `cs_ereach`, `cs_chol`) | cités de mémoire, **pas relus** |
| Le degré minimal, le graphe quotient | George et Liu, *Computer Solution of Large Sparse Positive Definite Systems*, 1981, ch. 5 ; George et Liu, « The evolution of the minimum degree ordering algorithm », *SIAM Review* 31 (1989) | cités de mémoire, **pas relus** |
| `GJ = EI/(1 + ν)` avec `ν` = 0,3 (la raideur en torsion d'une hyphe ronde) | aucune source lue | **choix** ; il ne sert qu'à partir de l'étape 30 : `poutres3d` prend `GJ` de l'appelant |
| `TERMES_MAX` = 20 000 000 termes de `L` (240 Mo : un `f64` et un numéro de ligne de quatre octets par terme) | la mesure ci-dessous | **choix** |
| Le seuil du mécanisme, 1e-12 | celui de `systeme` (`SEUIL_SINGULIER`), repris tel quel | le même que celui des étapes 13 à 15 |
| Les 61 valeurs des cas d'école | fractions exactes, calculées à part du dépôt par deux solveurs écrits séparément (le prototype et le juge) ; les formules des consoles de l'étape 14 et `T L/GJ` | **dérivé**, sauf 7 valeurs **lues à la source** |

La matrice de la poutre est donc lue **en partie** : la page 10 est lue par son texte, dont trois termes avec réserve, et
c'est le calcul (`Tᵀ k T` pour 500 poutres et repères au hasard, la 2D, des fractions exactes) qui répond du reste.
McGuire, Gallagher et Ziemian ne sont pas lus : aucun nombre ne s'appuie sur eux.

## Ce que fait le code

**Le solveur creux** (`creux`). Le même service que `systeme::resoudre_avec_imposes`, pour une matrice symétrique définie
positive dont on ne range que les termes non nuls (`MatriceCreuse`, ses deux triangles).

- **Les inconnues libres.** Comme dans `systeme`, les degrés de liberté imposés sortent du système, et leurs valeurs passent
  au second membre (`f_l − K_li u_i`).
- **Le degré minimal** sur le graphe des **nœuds** (l'appelant dit à quel nœud appartient chaque inconnue). Sa définition
  fixe l'ordre, sans rien laisser au code : les sommets sont les nœuds qui ont une inconnue libre ; deux nœuds sont voisins si
  un terme **rangé** (même nul) joint une inconnue libre de l'un à une inconnue libre de l'autre ; le degré est le nombre de
  voisins ; à chaque pas on élimine le nœud de plus petit degré, **le plus petit numéro de nœud à égalité** ; ses voisins
  deviennent voisins deux à deux, et les degrés sont recomptés exactement ; les inconnues du nœud éliminé prennent les rangs
  suivants, dans l'ordre de leurs numéros (pour des poutres, l'ordre de leurs axes). Le code tient le graphe sous la forme
  d'un graphe quotient pour ne pas ranger tout le graphe d'élimination ; un test compare son ordre à la définition écrite en
  clair.
- **La factorisation symbolique.** L'arbre d'élimination (l'algorithme de Liu, avec compression des chemins), puis le motif
  de chaque ligne de `L`. Le nombre de termes de `L` est **connu avant le calcul**, et au-delà du plafond donné (`TERMES_MAX`
  = 20 000 000 pour `poutres3d::resoudre`, diagonale comprise ; à l'égalité, le système est accepté) il est refusé en
  `TropGrand { termes_de_l }` avant que la mémoire de `L` ne soit prise.
- **La factorisation ligne par ligne** de la matrice mise à l'échelle, `Â = L Lᵀ` : la ligne `r` de `L` est la solution d'un
  système triangulaire creux par les colonnes déjà calculées ; `L` est rangée par colonnes, sa diagonale à part.
- **La mise à l'échelle et le mécanisme** sont ceux de `systeme` : on divise la ligne et la colonne `i` par `√A[i][i]`, le
  plus petit mode est estimé par deux pas d'itération inverse, et un système dont le mode est au plus 1e-12 (ou n'est pas un
  nombre), ou dont un pivot n'est pas strictement positif, est refusé en `Mecanisme`. **Un système singulier ne rend jamais
  un nombre.** L'ordre des refus : une diagonale sans raideur (avant tout compte, quel que soit le plafond), puis le plafond,
  puis le pivot et le mode.
- **Les nombres.** Dans l'ordre naturel (`Renumerotation::Aucune`), ce sont **les nombres de `systeme`, au bit près** (les
  déplacements, les réactions, l'énergie, le plus petit mode) : chaque opération en `f64` est celle de `systeme.rs`, dans le
  même ordre, et sauter une soustraction qu'un zéro rendrait ne change rien. Avec le **degré minimal**, ce sont les mêmes
  opérations sur la matrice rangée dans l'ordre de référence : les déplacements, le plus petit mode et le nombre de termes
  de `L` sont, au bit près, ceux de l'ordre naturel appliqué à cette matrice rangée ; les réactions et l'énergie se somment
  toujours dans l'ordre des degrés de liberté. Par rapport à l'ordre naturel de la matrice elle-même, ce sont les mêmes
  nombres **à l'arrondi près**.
- Seulement `+ − × ÷` et `sqrt`, des boucles dans un ordre fixe, un `BTreeSet` et des `Vec`, aucune table de hachage, ni fil
  ni `unsafe` : le même résultat, bit à bit, sur toutes les machines.

**Les poutres en volume** (`poutres3d`).

- **Six degrés de liberté par nœud**, `[u, v, w, θx, θy, θz]` : celui de l'axe `axe` du nœud `i` est `6 i + axe` ; les
  rotations suivent la règle de la main droite, et les `Appui` et `Charge` de `raideur` s'y appliquent (un axe de 3 à 5 est
  un **moment**).
- **Une section ronde** : `EIy = EIz = EI`. La matrice 12 × 12 s'écrit avec `e`, la direction de la poutre, `E = e eᵀ`,
  `P = I − e eᵀ` (le projecteur sur le plan de la section) et `S = [e]×`, par blocs 3 × 3, avec `a = EA/L`, `b = EI/L³` et
  `t = GJ/L` : `a E + 12b P`, `6bL S`, `t E + 4bL² P`, `−t E + 2bL² P`. **Sans trigonométrie ni repère de section** : elle est
  égale à `Tᵀ k T`, la forme des cours, pour n'importe quel repère de section. Une poutre le long d'un axe a exactement les
  termes de la 2D, et la matrice est exactement symétrique.
- **L'assemblage** ajoute à `MatriceCreuse` les 144 termes de chaque poutre, nuls compris, chacun à sa place (depuis
  l'étape 35 ; avant, il en gardait d'abord la liste) : le motif ne dépend pas de la direction des poutres, et le triangle
  inférieur a 21 termes par nœud qui porte une poutre et 36 par poutre.
- **Les efforts** de chaque poutre, dans le repère du réseau : `[F_a, M_a, F_b, M_b]` (ce que les nœuds exercent sur elle),
  l'effort normal `N = e·F_b` (positif en traction), la torsion `T = e·M_b`, les moments de flexion `m_a` et `m_b` au
  bout `a` et au bout `b`, et l'**énergie** `N² L/(2 EA) + T² L/(2 GJ) + L (|m_a|² + m_a·m_b + |m_b|²)/(6 EI)`, égale à
  `½ u_eᵀ K_e u_e` ; la somme des énergies des poutres est l'énergie `½ uᵀ K u` du réseau.
- **La solution est exacte aux nœuds** pour une rigidité constante par poutre et des charges aux nœuds : une seule poutre
  suffit pour une console, mais il faut **un nœud à chaque charge**.
- `resoudre` est `resoudre_avec` en degré minimal sous `TERMES_MAX`. Les refus, jamais un nombre à la place :
  `DonneeInvalide` (contrôlée avant tout calcul), `Mecanisme`, `TropGrand { termes_de_l }`.

## Les cas d'école

`cargo run --release --example cas_poutres3d` écrit le tableau des 61 valeurs : le nom du cas, la valeur calculée, la valeur
exacte et le statut. La plus grande erreur relative **mesurée** est de 7,3e-15 ; les tests demandent 2e-12. Partout
`EA` = 5, `EI` = 3 et `GJ` = 2, sauf mention. Les valeurs exactes sont écrites à la main, en fractions.

| Famille | Valeurs exactes | Statut |
|---|---|---|
| Console oblique, de `(0, 0, 0)` à `(2, 3, 6)` (`L` = 7, `e = (2, 3, 6)/7`, `p = (3, −6, 2)/7`), tirée de 7 | allongement `F L/EA` = 49/5, effort normal 7 | lu à la source |
| | déplacement `(14/5, 21/5, 42/5)`, réaction en `z` −6, énergie 343/10 | dérivé |
| La même, fléchie de 7 selon `p` | flèche `P L³/(3 EI)` = 2401/9, rotation `P L²/(2 EI)` = 343/6 | lu à la source |
| | moment d'encastrement `(−42, −14, 21)`, moment de flexion au pied 49, énergie 16807/18 | dérivé |
| La même, tordue d'un moment de 7 autour de `e` | rotation `T L/GJ` = 49/2 | lu à la source |
| | rotation `(7, 21/2, 21)`, torsion 7, énergie 343/4 | dérivé |
| La même, un moment de 7 autour de `p` | rotation `M L/EI` = 49/3, déplacement `(−49, −49/3, 49/2)`, flèche selon `e × p` −343/6, énergie 343/6 | dérivé |
| Console en L (4 selon `x`, 3 selon `y`, 7 selon `−z` au bout) : **la flexion de l'une passe en torsion dans l'autre** | flèche du coin −448/9, torsion du coin −42, flèche du bout −1771/9, torsion de la première poutre −21, moment de flexion au pied 28, énergie 12397/18 | dérivé |
| Arbre en torsion (deux poutres selon `z`, `L` = 2 et 3, `GJ` = 2 et 6, moment de 6 au bout) | rotations 6 et 9, moment d'encastrement −6, énergie 27 | dérivé |
| Réseau cubique infini de côté `l` = 2, tiré selon `x` | module `E* = EA/l²` = 5/4 (l'étoile d'un nœud libre et de ses six voisins) | dérivé |
| Les portiques de l'étape 14 (console, portique en L, portique à deux montants), tournés dans l'espace par `R = [[2, −1, 2], [2, 2, −1], [−1, 2, 2]]/3` et lus dans leur plan | les nombres de la 2D : flèche 56/9 et rotation 14/3 de la console, 42, −28 et −7469/45 du portique en L, 298137/50635, 567/494 et −371427/202540 du portique | lu à la source (flèche et rotation de la console) ; dérivé (le reste) |

Les 61 valeurs : 32 pour la console oblique, 12 pour la console en L, 5 pour l'arbre, 1 pour le réseau cubique, 11 pour les
portiques tournés. **7 sont lues à la source** : l'allongement `F L/EA` et l'effort normal de la console tirée, la flèche et
la rotation de la console fléchie, `T L/GJ`, la flèche et la rotation de la console tournée ; les 54 autres sont dérivées. Les
deux solveurs écrits à part du dépôt (le prototype et le juge) retrouvent chaque valeur en fractions exactes.

Le terme `T L/GJ` vient du terme `GIs/le` de la page 10 du cours de Politechnika Warszawska, le même cours que la matrice.

## Les mesures

Mesuré par le prototype, puis par le juge, sur un PC Windows, en `--release`, le **temps du processus entier**, une ou deux
fois chaque mesure. Statut : **mesuré**, pas une référence ; d'une machine à l'autre, les temps changent, et les tests ne
les rejouent pas.

- **La plus grosse colonie mesurée** : 20 338 segments, 106 836 inconnues libres. Une fois ses poutres de moins de 0,01 case
  fondues comme à l'étape 15 (`COURT`), elle se factorise **sans aucun remplissage**, en 0,31 s et 167 Mo pour tout le
  processus : la mémoire est surtout l'assemblage (c'était avant l'étape 35, qui l'allège).
- **Une grille cubique** : 18³ nœuds remplissent `L` de 15,9 millions de termes (18 s) ; celle de 20³ en demanderait
  26 569 188, et est **refusée par le plafond** (le refus coûte 2 s). Le plafond de 20 000 000 termes est entre les deux.
- **Le plein** de `systeme` plafonne vers 3 000 inconnues : 3,8 s et 187 Mo pour 2 994.
- **Le seuil du mécanisme** (1e-12) sépare les réseaux valides des mécanismes en volume **jusqu'à un contraste de raideurs de
  2e10 environ** ; au-delà, un réseau valide est refusé. Aucun des mécanismes essayés n'a été accepté.
- **Les nombres des cas d'école** sont les mêmes, octet pour octet, sous Linux et sous Windows (rejoué par le pilote sur la
  VM).

## Ce que les tests vérifient

- **`etape_29_creux.rs`** (le solveur seul, sans les poutres) : l'ordre naturel rend les nombres de `systeme` **au bit près**
  (200 matrices pleines, 200 creuses dont le compte de `L` est celui d'une élimination faite à la main, 100 réseaux de poutres
  de la 2D) ; le degré minimal est celui de sa définition (un modèle en clair, 300 matrices, des nœuds au hasard) et rend les
  nombres de l'ordre naturel de la matrice rangée dans cet ordre, au bit près ; il rend ceux du plein à l'arrondi près (200
  matrices) ; les bits d'un petit système écrits dans le test, recalculés à part du dépôt, et ses comptes (24 termes de `A`,
  26 de `L` en degré minimal, 30 dans l'ordre naturel) ; un système singulier ne rend jamais un nombre (dix matrices écrites,
  cent matrices de rang perdu, une inconnue sans diagonale) ; le remplissage compté avant le calcul et borné par le plafond
  (la flèche : `n (n + 1)/2` dans l'ordre naturel, `2 n − 1` en degré minimal ; la grille plane de 8 × 8, la chaîne de 30
  inconnues ; le plafond refuse en dessous du compte et accepte à l'égalité ; le mécanisme d'une diagonale vient avant le
  plafond, et le plafond avant le mécanisme d'un pivot) ; l'assemblage (des triplets qui s'ajoutent dans l'ordre, un zéro
  rangé, un `NaN` rangé, la matrice vide) ; cinq paniques.
- **`etape_29_cas.rs`** (la matrice et les cas d'école) : la matrice est `Tᵀ k T` pour tout repère de section (500 poutres au
  hasard, un repère construit sans trigonométrie, la symétrie au bit, aucune force pour une translation ou une rotation
  d'ensemble) ; une poutre le long d'un axe a **au bit près** la matrice de la 2D, et une poutre du plan `xy` a celle de la
  2D (300 poutres, les quatre premières au bit, zéro hors du plan) ; la matrice de la console oblique en fractions et au bit ; la console oblique tirée, fléchie,
  tordue et chargée d'un moment (déplacements, réactions, efforts, énergie) ; la console en L, l'arbre en torsion, les six
  charges d'une console selon `x` avec leur signe ; le réseau cubique `E* = EA/l²`, qui ne dépend ni de `EI` ni de `GJ` ; les
  portiques de l'étape 14 tournés dans l'espace.
- **`etape_29_reseaux.rs`** (les réseaux en volume, des réseaux au hasard) : dans l'ordre naturel, les nombres du solveur
  plein, au bit près ; le degré minimal à l'arrondi près, avec au plus autant de termes de `L` ;
  deux exécutions égales au bit près ; les dix portiques de l'étape 14 posés dans les trois plans, dans les deux ordres (neuf
  comparés au bit à la 2D) ; un morceau du réseau cubique qui suit un champ affine ; l'équilibre des forces et des moments, de
  chaque poutre et du réseau, les efforts et l'énergie de trois façons ; la superposition, Maxwell-Betti, le corps rigide,
  l'échelle, l'ordre et le sens des poutres ; une branche pendante qui ne porte rien ; les mécanismes (onze à la main, cent
  vingt au hasard, jamais un nombre) ; le seuil, sur deux cents réseaux : valides au-dessus de 1e-9, mécanismes sous 1e-14 ;
  une poutre bien trop courte, qui fait **refuser** le réseau au lieu de rendre un nombre faux ; le remplissage nul d'un arbre
  de 60 nœuds, celui de deux grilles cubiques (`L` de 20 619 et de 62 136 termes) ; le plafond (`TERMES_MAX` = 20 000 000, une
  grille de 5³ refusée sous 20 619 termes et acceptée à 20 619, une grille de 20³ refusée avec le compte 26 569 188) ; les
  données invalides ; le noyau qui ne connaît ni `creux` ni `poutres3d`, et aucune dépendance Cargo.
- **`etape_29_exemple.rs`** (l'exemple `cas_poutres3d`) : les 61 valeurs à 2e-12, dont 7 lues à la source ; neuf valeurs
  redites en clair ; le tableau de 62 lignes à cinq colonnes ; les portiques tournés qui ne sortent pas de leur plan.
- **`etape_29_modele.rs`** : cette section.

## Ce que les tests ne vérifient pas

- Une colonie : rien ne relie ces modules à la colonie, et aucun test ne résout un réseau tiré d'une simulation.
- Les mesures de temps et de mémoire : elles viennent du prototype et du juge, et ne sont pas rejouées.
- La page (wasm) : ces modules n'y sont pas, et rien n'y est mesuré.
- Que la matrice de la poutre en volume soit celle du texte de la page 10 : les tests la comparent à `Tᵀ k T`, à la 2D et à
  des fractions exactes, pas au PDF ; la forme classique est vérifiée par le calcul, pas relue.
- Les algorithmes du creux ne sont comparés à aucune publication : le degré minimal l'est à sa définition écrite dans le
  test, la factorisation au solveur plein.

## Les limites

- **Une colonie brute est refusée comme mécanisme** : sans fonte des poutres trop courtes ni élagage des branches pendantes,
  le noyau dépose des segments de quelques millionièmes de case, et la matrice est trop mal conditionnée. **C'est le réseau
  de l'étape 30 qui la rend calculable, pas le solveur.**
- **Le plafond ne borne pas la mémoire de l'assemblage** : il compte les termes de `L`, avant qu'elle soit prise, mais la
  matrice est prise avant (36 termes par nœud et 72 par poutre, nuls compris). Jusqu'à l'étape 35, la liste des 144 termes
  de chaque poutre l'était aussi ; c'est elle qui pèse sur la colonie de la mesure ci-dessus.
- **Un contraste de raideurs au-delà de 2e10 environ** rend un réseau valide indiscernable d'un mécanisme : il est refusé,
  jamais calculé. De même une poutre bien trop courte devant ses voisines : dans le test, de raideurs d'hyphe, une poutre de
  1e-4 devant des poutres de 1 est refusée.
- **`GJ = EI/(1 + ν)` est un choix**, sans source lue ; la raideur en torsion d'une hyphe n'est pas mesurée. Il compte à
  partir de l'étape 30, pas dans cette étape.
- **Euler-Bernoulli, section ronde** : pas de cisaillement de la poutre ni de gauchissement de la section, `EI` la même dans
  les deux plans, petits déplacements, comportement linéaire. Un vrai mycélium est humide, mou et non linéaire.
- **Les mesures** viennent d'un PC Windows, en `--release`, une ou deux fois : elles donnent un ordre de grandeur, pas une
  référence. **La page (wasm) n'est pas mesurée**, et **la page ne montre encore rien de cette étape.**

# La pièce écrasée et le nuage en volume (étape 30, marche 4 de la 3D)

**Ce nombre dépend du choix des plaques et de la règle de contact.** L'étape relie enfin la colonie en volume au solveur de
l'étape 29. Elle tire d'une colonie simulée (`Colonie3d`) un **réseau de poutres en volume** (`src/ecrasement.rs`), pose la
colonie **entre deux plaques** (une couche de cases au plancher, une au plafond), pousse celle du haut vers le bas et lit la
**raideur** `K` : la force qu'il faut pour un déplacement donné. Puis (`src/nuage3d.rs`) elle lit, pour beaucoup de
colonies, la **densité** et la **raideur**, et ajuste une droite en log-log, comme l'étape 17. **C'est un modèle à nous, pas
une reproduction** : **aucune raideur de colonie n'est publiée** à cette échelle (une colonie seule ; voir l'étape 15), il
n'y a rien à reproduire, et le banc **ne prédit pas la résistance d'un vrai matériau**. Les raideurs d'hyphe sont celles que
l'appelant donne (`HYPHE`), les mêmes pour toutes les poutres. Le noyau ne change pas : il ne connaît ni l'écrasement ni le
nuage en volume. À cette étape, la page ne montrait pas la pièce.

## Les nombres, et leur statut

Les statuts sont ceux des étapes 15 et 29 : **lu à la source** (le nombre est dans un texte relu), **calculé** (tiré d'un
nombre lu par un calcul écrit, sans mesure publiée), **choix** (décidé par ce banc), **dérivé** (calculé à la main ou en
fractions exactes, sans source publiée), **mesuré** (une mesure du pilote, un ordre de grandeur).

| Quoi | D'où | Statut |
|---|---|---|
| `EI` = 18,3 µN·µm² : la raideur en flexion d'une hyphe d'*A. niger* ; une case = 7 µm, donc `EI` = 18,3/49 µN·case² | Brinkmann et coll. 2024, *Frontiers in Bioengineering and Biotechnology* (lu à l'étape 15) ; la case est celle de M2 | **lu à la source** (`EI`) ; **choix** (la case) |
| `EA` = 22,9 µN : la raideur axiale | le calcul de l'étape 15 (le module de la flexion pris isotrope, fois l'aire de la paroi) ; l'article ne donne aucune raideur axiale | **calculé** |
| `GJ = EI / (1 + ν)` avec `ν` = 0,3 : la raideur en torsion (un tube mince, `J = 2I`) | aucune source lue | **choix** |
| La règle de contact : une pointe anastomosée est reliée au point le plus proche du segment visé par un pont de mêmes raideurs que l'hyphe | aucune : le noyau ne crée aucun segment pour une anastomose ; c'est la règle de l'étape 15 | **choix** |
| `COURT` = 0,01 case (0,07 µm) : la longueur sous laquelle une poutre est fondue | celui de l'étape 15, repris tel quel | **choix** |
| Les plaques : une couche de cases chacune (celle du plancher, celle du plafond) | aucune | **choix** (le nombre en dépend) |
| La règle d'héritage des plaques : l'appartenance se lit avant la fonte, un nœud qui en absorbe un autre prend sa plaque | aucune | **choix** |
| La durée de la scène : 100 pas | aucune | **choix** |
| Les raideurs exactes des colonies faites à la main (dix dessins, la torsion de la manivelle) | fractions exactes, recalculées à part du dépôt par le prototype (en deux méthodes) et par le juge (en trois écritures) | **dérivé** |
| `K` des colonies simulées, la pente et le `R²` du nuage | ce banc | **mesuré**, puis figé comme une non-régression ; **aucune raideur de colonie n'est publiée** à cette échelle |

## Ce que fait le code

**Le réseau** (`ecrasement`).

- **Les nœuds et les poutres.** Comme à l'étape 15, une colonie est un arbre : un nœud par bout de segment, **égal bit à bit**
  (`-0.0` compté comme `0.0`), une poutre par segment, `EA`, `EI` et `GJ` uniformes (`Hyphe3d`).
- **Les contacts** (`contacts`). Une anastomose ne crée aucun segment : on **rejoue** la recherche du noyau, le même
  `Index3d`, rempli dans le même ordre et interrogé juste après chaque segment, avec la même règle de l'obstacle. Le rejeu a
  autant de contacts que `nb_anastomoses()`, et les tests le recomptent.
- **La coupe et le pont.** Le segment visé est coupé au point le plus proche de la pointe (un nœud de plus) et un pont va de
  ce point à la pointe ; une pointe qui se projette au-delà d'un bout est reliée à ce bout, sans coupe.
- **La fonte.** Une poutre de moins de `COURT` est fondue : ses deux nœuds n'en font plus qu'un (pour un pont, la pointe
  rejoint son point d'arrivée ; ailleurs, le nœud le plus récent rejoint le plus ancien), tant qu'une poutre est trop
  courte. Sans elle, la colonie est un mécanisme pour le solveur.
- **Les plaques** (`Plaques`). La plaque du bas est faite des `epaisseur` premières couches de cases (`0 ≤ ⌊z⌋ < epaisseur`),
  celle du haut des `epaisseur` dernières. **L'appartenance à une plaque se lit sur la position d'origine du nœud, avant la
  fonte** ; un nœud qui en absorbe un autre **prend sa plaque** s'il n'en a pas, donc **un nœud de plaque n'est jamais perdu**.
  Si les deux nœuds sont dans deux plaques différentes, la fonte est refusée. Lue après la fonte, la plaque du haut d'une
  hyphe qui la touche à peine pourrait disparaître : un test le montre.
- **L'élagage** (`elaguer`). Une branche pendante ne porte rien : la retirer ne change ni la raideur, ni les réactions, ni
  l'énergie. L'élagage est **exact**, et il rend le calcul **bien posé** : le plus petit mode du système remonte de plus de
  deux ordres de grandeur. Tout nœud hors des plaques qui n'a qu'une poutre (ou aucune) est retiré, tant qu'il en reste ; un
  nœud de plaque ne l'est jamais.
- **L'essai** (`pousser`). Les nœuds de la plaque du bas sont **encastrés** (leurs six degrés de liberté à zéro), ceux de la
  plaque du haut descendent de `delta` (`w = −delta`, les cinq autres degrés de liberté à zéro). `F` est la somme des forces
  que la plaque du haut exerce vers le bas, et **`K = F / delta`**. L'énergie est `½ K delta²`. **Une colonie qui ne relie
  pas les deux plaques a `K = 0`, sans calcul** et sans erreur : une plaque vide, ou aucun chemin de poutres de l'une à
  l'autre.
- **Les refus** (`ErreurReseau3d`), jamais un nombre à la place : `DonneeInvalide` (une raideur, `delta` ou `court` qui n'est
  pas un nombre valide ; des plaques qui se chevauchent ; une coordonnée de plus de 1e50 ; un segment nul ; un contact hors
  liste ; un nœud fondu dans deux plaques), `TropGrand` (le plafond du solveur creux, `TERMES_MAX`) et `Mecanisme` (celui du
  solveur de l'étape 29).
- **La chaîne** (`ecraser`) : `contacts`, `extraire`, `elaguer`, `pousser`, avec `COURT`. Elle rend la taille du réseau entier,
  le réseau élagué et l'essai.
- **Les unités** : `K` sort en µN par case, et `K / 7` en N/m (`en_newtons_par_metre`).
- Seulement `+ − × ÷`, `sqrt`, `floor`, `clamp`, des boucles dans un ordre fixe, une `BTreeMap` et des `Vec` : le même
  résultat, bit à bit, sur toutes les machines.

**Le nuage** (`nuage3d`).

- **La densité** (`Cavite3d::densite`) : la longueur d'hyphe dans la cavité, divisée par le nombre de cases libres (une
  longueur par volume). Sans case libre, ou avec un segment hors de la boîte ou dans une case bloquée, il n'y a pas de
  densité : `None`.
- **Un point ou une raison, par colonie** (`Nuage3d::ranger`). Une colonie qui traverse, avec `ρ > 0` et `K > 0`, est un point
  `(graine, pas, ρ, K, nœuds)`. Une autre est **écartée avec sa raison** (`NeTraversePas`, `TropGrande`, `Mecanisme`, ou
  `Refus` avec son texte), et `comptes` les compte : leur somme est le nombre de colonies rangées, aucune n'est perdue.
- **La droite** (`droite`) : celle de l'étape 17 (`nuage::ajuster`, réemployée telle quelle), les moindres carrés de `log K`
  sur `log ρ`. Ce module ne calcule aucune raideur : il la reçoit comme un nombre.

## La scène colonie-piece

`scenarios/colonie-piece.txt`, lignes telles que le fichier les écrit :

```
cube 16 16 16
substrat 1.0 0.15
spore 8 8 0
croissance 0.4 6 35 20
couplage 0.1 0.5
thigmotropisme 35
anastomose 0.5 10
duree 100
```

- **`cube 16 16 16`** : une pièce de 16 cases de côté ; les plaques sont la couche `z = 0` et la couche `z = 15`.
- **`spore 8 8 0`** : la spore est posée **au plancher**, au milieu : la colonie pousse vers le plafond, et c'est ce qui lui
  permet de relier les deux plaques.
- **`substrat`, `croissance`, `couplage`** : la croissance et le couplage de `colonie-cube`.
- **`thigmotropisme 35`** : celui de `colonie-mur`. Depuis l'étape 36, le bord du cube est un mur, et une pointe qui le touche
  le longe, ou s'y arrête et se partage ; avant, sans obstacle, cette ligne ne changeait pas la croissance.
- **`anastomose 0.5 10`** : celle de `colonie-anastomose` ; **l'anastomose ferme des boucles** dans le réseau : ses ponts
  sont les seules boucles du réseau de poutres, et la règle de contact pèse sur `K` (voir les mesures).
- **`duree 100`** : 100 pas, un **choix**.

À la graine 1, au pas 100 : 41 656 segments, 7 228 ramifications, 5 149 anastomoses (comptés par les tests ; 25 548, 3 947 et
2 008 avant l'étape 36).

## Les mesures

**Refaites à l'étape 36**, le 25/12/2026, avec le bord du cube pour mur et le calcul de l'étape 35 ; entre parenthèses,
celles de l'étape 30, où une pointe attendait au bord. Sur un PC Windows, en `--release`. Statut : **mesuré**, pas une
référence ; le temps et la mémoire sont des **ordres de grandeur**.

- **La traversée.** Graines 1 à 40, au pas 100 : les 40 colonies traversent, chacune par au moins 1 534 nœuds dans la plaque du
  haut et 2 193 dans celle du bas (33 colonies ; 338 et 30) ; **aucune n'est refusée**.
- **La raideur.** `K` va de 12,0 à 44,2 µN par case, de médiane 27,6 µN par case, soit 3,95 N/m (de 0,150 à 19,8 ; 12,9). La
  graine 1 : `K` = 28,252724483 µN par case, **rejoué identique sous Linux** (8,288874017) ; les tests la figent à 1e-6
  près, avec les bits de la solution. Pour cette colonie : 40 818 nœuds au réseau entier, 37 799 après l'élagage, 4 759
  ponts, 3 861 nœuds tenus et 2 995 poussés.
- **Le temps et la mémoire.** Pour les graines 1 à 4, la chaîne entière (simulation, réseau, calcul) prend de 1,0 à 1,2 s et de
  150 à 177 Mo (de 0,7 à 1,6 s, et de 170 à 250 Mo).
- **La précision.** Le plus petit mode du système est d'au moins 8,5e-11 au pas 100 (85 fois le seuil de 1e-12 ; 1,6e-10). Deux
  ordres d'élimination rendent `K` à 1,2e-9 près au plus, sur ces 40 colonies (huit chiffres).
- **Les sensibilités** (médiane des colonies, au pas 100) :
  - `ν` de 0 à 0,5 change `K` de +2,2 % à −1,2 % (+2,7 et −1,5) ;
  - des plaques de deux couches l'élèvent de 32 % (30) ;
  - **les ponts d'anastomose le multiplient par 13** (de 4,5 à 47 selon la colonie ; de 1,9 à 32) : **la règle de contact pèse
    plus que tout le reste.**
- **Le nuage** (graines 1 à 40, pas 60 à 140 : 350 points, 10 colonies qui ne traversent pas) : en log-log, **une pente de
  1,66 et un `R²` de 0,712 avec les ponts** ; **0,82 et 0,191 sans eux** (2,32 et 0,934 ; 1,25 et 0,595, sur 282 points). À
  partir du pas 110, les colonies finissent toutes à peu près à la même densité : la pente dit moins qu'avant. La pente 2
  des mousses ouvertes (Gibson et Ashby, de seconde main à l'étape 17) est un **repère**, pas une cible : rien n'est réglé
  pour l'approcher. Les points d'une même graine sont corrélés (la même colonie à des âges différents), et le `R²` ne dit
  donc pas la précision d'une pente.

## Les cas exacts

Dix colonies faites à la main (`EA` = 5, `EI` = 3, `GJ` = 2, des coordonnées exactes en `f64`), dont chacune a son réseau
entier et élagué, ses ponts et sa raideur comptés sur le dessin, avec et sans contacts :

| Colonie | `K` exact |
|---|---|
| Une hyphe verticale en quatre segments inégaux, de longueur 4 | `EA/L` = 5/4 |
| Une poutre inclinée, deux segments, encastrée aux deux plaques | 9288/16807 |
| Deux hyphes en parallèle | 185/108 |
| Deux poutres en série par un coude à 90° | 223340/401541 |
| Une manivelle (quatre poutres dans trois directions : la torsion compte) | 126828222300/2000051806547 |
| Une boucle fermée par un pont, contre 5/4 sans le contact | 5/2 |
| Une hyphe qui ne touche que le plancher | 0 : elle ne traverse pas |
| La poutre inclinée et une branche pendante, que l'élagage retire | 9288/16807 |
| Un segment de 1/256 de case dans une ligne droite, fondu | 5/4 |
| Un pont qui porte (il fléchit), contre 5/4 sans le contact | 7855/4898 |

La torsion ne compte que dans la manivelle : à `GJ` = 3, 30/13, 2 et 6, ses raideurs sont celles des fractions écrites dans le
test, et la verticale, l'inclinée et le coude, qui ne tordent rien, ont la même raideur à `GJ` = 1e-3 et à `GJ` = 1e3.

## Ce qu'on voit

L'aperçu `apercus/etape-30-piece-cote.png` (`cargo run --release --example apercus_etape_30`) montre la pièce de la graine 1 au
pas 100, écrasée entre ses deux plaques (une couche chacune, déplacement 1), vue de côté (256 × 256 pixels). Les deux
plaques sont en gris clair, le plancher en bas et le plafond en haut ; entre elles, le réseau élagué, chaque poutre colorée
selon son effort normal : du gris au bleu si elle est comprimée, du gris au rouge si elle est tirée. Presque toutes les
poutres restent grises. Les bleues, comprimées, sont longues, verticales ou penchées, d'une plaque à l'autre, les plus chargées
au-dessus de la spore et le long des faces du cube ; les rouges, tirées, se voient à peine : **l'effort passe par quelques
chemins**.

Pour les mesures, `examples/mesure_ecrasement.rs` : `cargo run --release --example mesure_ecrasement -- une 1 100` écrit les
nombres d'une graine à un pas (les autres commandes de l'exemple sont `campagne`, `regles`, `poisson`, `nuage` et
`simulation`). Le temps se mesure de l'extérieur, jamais dans l'exemple.

## Ce que les tests vérifient

- **`etape_30_cas.rs`** (des colonies en volume faites à la main) : les dix colonies (nœuds, poutres, ponts ; `K` exact avec et
  sans contacts, l'énergie `½ K` ; une colonie qui ne traverse pas a `K = 0` et aucune solution) ; la torsion de la manivelle
  pour quatre `GJ`, et son absence ailleurs ; **la fonte au plafond et au plancher garde la plaque du nœud fondu**, par un
  pont aussi, et lue après la fonte la colonie ne traverserait plus ; la coupe au point le plus proche et le pont (de ce
  point à la pointe, ou du bout visé ; deux contacts donnés dans le désordre ; une pointe sur le segment, sans pont) ; la
  fonte (la cascade, deux passages, le seuil tout juste, deux colonies simulées dont aucune poutre n'est plus courte que
  `COURT`) ; les plaques (neuf cotes, des plaques de deux couches, deux plaques refusées) ; deux plaques pour un même nœud
  fondu, refusées ; l'hyphe du banc (`HYPHE` au bit près) et les unités.
- **`etape_30_colonie.rs`** (la pièce) : la scène (ses lignes, l'empreinte de `references/`, les comptes de la graine 1) ; la
  raideur de la graine 1 (`K` = 28,252724483 à 1e-6 près, le plus petit mode) et **les bits** de son réseau et de sa solution,
  par une empreinte ; les contacts rejoués sont les anastomoses du noyau (graines 1 à 12, trois pas chacune), **et les
  cibles celles d'un parcours de tous les segments** ; la règle de l'obstacle (mille obstacles : sans elle, le rejeu diffère
  du noyau pour 3 graines sur 4) ; sans fonte, une colonie de 3 015 nœuds est un mécanisme, fondue elle se résout (3 011 nœuds,
  un arbre sans remplissage, huit ponts qui la raidissent) ; l'élagage ne change pas la raideur et relève le plus petit mode
  (17 251 nœuds, 4 722 après) ; `ecraser` est la chaîne à la main, selon l'épaisseur des plaques (une et deux couches), et une
  traction rend la même raideur. Ces trois derniers jugent le calcul, pas la scène : ils gardent la colonie de l'étape 30, celle
  de la même scène à `thigmotropisme 0`.
- **`etape_30_invariants.rs`** (deux dessins à la main, trois colonies simulées) : l'équilibre des forces et des moments, un
  nœud libre sans réaction, l'énergie `½ K` et la somme de celle des poutres ; `K` ne dépend pas de `delta` (une traction
  comprise) ; `EA`, `EI` et `GJ` fois 3 donnent `K` fois 3 ; l'élagage ne change ni la raideur ni les plaques et se fait
  d'un coup ; un pont n'abaisse pas `K`, et retirer une poutre ne l'élève jamais ; deux exécutions égales au bit près ; les
  données invalides, refusées, jamais un nombre ; une boucle flottante est un mécanisme ; deux morceaux, un par plaque, que
  rien ne relie, ont `K = 0` ; les raisons du nuage ; le noyau qui ne connaît ni `ecrasement` ni `nuage3d`.
- **`etape_30_nuage.rs`** : la densité par case libre (les cas limites : une case bloquée, hors de la boîte, la face haute),
  l'ordre des cases de la cavité (`x` puis `y` puis `z`), un point ou une raison, **jamais rien** (seize colonies écartées,
  leurs raisons et leurs comptes, dont la somme est le nombre de colonies) ; la droite d'un nuage fait à la main
  (`K = 3 ρ²` : pente 2, `R²` = 1, dans les deux ordres) ; un petit nuage simulé (les colonies de l'étape 30, à
  `thigmotropisme 0`, graines 1 à 8, pas 70 et 90 : 14 points, 2 colonies qui ne traversent pas, pente 2,0611 et `R²` 0,9194
  à 1e-6 près, **figés comme une non-régression, jamais comme une cible**) ; les paires sont les points dans leur ordre.
- **`etape_30_modele.rs`** : cette section.

## Ce que les tests ne vérifient pas

- Que la raideur de la pièce ressemble à celle d'un vrai mycélium : rien ne la compare à une mesure.
- Les mesures du pilote (les 40 graines, le nuage de 350 points, les sensibilités, les temps et les mémoires) : elles ne sont
  pas rejouées ; seul l'exemple les calcule.
- Linux et Windows, au-delà de la graine 1 : pour elle, `K` et les bits de toute la solution y sont les mêmes (la suite passe
  sur les deux).
- La page : à cette étape, rien n'y était, et la pièce n'y était pas montrée.
- Le rejeu des contacts après un changement du noyau : il **copie** la règle du noyau ; les tests le comparent au noyau sur
  les scénarios cités seulement.
- Les nombres d'une colonie simulée (`K` de la graine 1, la pente du petit nuage) : ce sont ceux que ce code rend, ils figent
  le calcul, ils ne le prouvent pas.

## Les limites

- **La règle de contact décide de `K`, et n'est pas une mesure.** Les ponts d'anastomose multiplient `K` par 13 : une vraie
  anastomose fond les parois, et rien ne dit qu'elle est aussi raide qu'une poutre de mêmes `EA`, `EI` et `GJ`. Un nombre
  de cette étape dit ce que fait cette règle, pas ce que fait un mycélium.
- **Le nombre dépend de l'épaisseur des plaques** (une couche : un choix) : deux couches élèvent `K` de 32 % (médiane).
- **Un modèle à nous, pas une raideur de matériau.** `EA`, `EI` et `GJ` sont uniformes ; `GJ` est un choix sans source lue ;
  Euler-Bernoulli pour des poutres trapues, sans cisaillement ; petits déplacements, comportement linéaire.
- **Le plafond du solveur creux.** Au pas 100, 37 graines sur 40 demandent plus de 4 millions de termes de `L` (jusqu'à 5,63
  millions ; à l'étape 30, 14 graines, jusqu'à 4,67) : la page en tient compte (étapes 31 et 35). Le plafond est de 20 000 000.
- **La mémoire est surtout l'assemblage des poutres**, pas la factorisation (étape 29) : c'était vrai jusqu'à l'étape 35,
  qui n'en garde plus la liste des termes.
- À l'étape 30, deux graines (21 et 34) gardaient une pointe posée au plancher qui n'avançait plus : elle attendait au bord du
  cube. Depuis qu'il est un mur, elles traversent.
- **Les points d'une même graine sont corrélés** : une pente de nuage n'a pas la précision que son `R²` laisse croire ; la
  pente 2 est un repère, pas une cible.
- **Les mesures** viennent d'un PC Windows, en `--release`, une fois chacune : un ordre de grandeur.
- **À cette étape, la page ne montrait pas la pièce** : elle la montre depuis l'étape 31.

# La pièce écrasée sur la page (étape 31, marche 4 de la 3D)

## Ce que fait le code

La page de la colonie (`docs/colonie.html` et `docs/colonie.js`) passe à dix scènes, et son module WebAssembly
(`src/vitrine_colonie3d.rs`, embarqué dans `docs/mycelium.wasm` comme celui des autres pages) gagne l'essai de l'étape
30 et le nuage de la pièce. `mycelium_colonie_choisir` prend un numéro de 0 à 9 : le 9 est `colonie-piece`, la scène de
`scenarios/colonie-piece.txt`, un cube de 16 cases dont la spore est posée au plancher, avec deux plaques d'une couche de
cases — le plancher (`z = 0`) et le plafond (`z = 15`) — et 100 pas. Les dix scènes sont embarquées dans le module par
`include_str!`, dans l'ordre du tableau de la doc du module ; ces numéros sont fixes, et choisir ne vaut que pour le
prochain démarrage.

L'essai. `mycelium_colonie_ecraser` fait l'essai de l'étape 30 sur la colonie **en cours**, telle qu'elle est à cet
instant : `ecraser(&colonie, HYPHE, EPAISSEUR, DELTA)`, avec `EPAISSEUR` = 1 (une couche de cases par plaque) et
`DELTA` = 1,0 (la plaque du haut descend d'une case). Il garde son résultat jusqu'au prochain démarrage, au prochain pas
ou au prochain essai, et rend un **code d'issue** : 1 si la colonie relie les deux plaques (sa raideur est un nombre
strictement positif), 2 si elle ne les relie pas (raideur nulle, sans calcul), 3 pour un mécanisme, 4 pour un réseau trop
grand, 5 pour un autre refus. Une mémoire qui manque dans le module arrêterait le module entier ; c'est pourquoi l'essai
part dans un **fil à part**, un Worker (`docs/ecrasement.js`) qui reçoit le module déjà compilé, l'instancie avec sa
propre mémoire, **rejoue la même colonie** (même scène, même graine, même pas), **vérifie son empreinte**, appelle
`mycelium_colonie_ecraser` et renvoie les nombres du moteur tels quels, dans des tableaux. La page pose une **garde de
60 s** (`GARDE`) et arrête le fil ; elle l'arrête aussi dès qu'il a répondu, et sa mémoire est rendue.

La page dessine la **pièce élaguée** : une ligne par poutre du réseau élagué, de la couleur de son effort normal (bleu
si elle est comprimée, rouge si elle est tirée, gris si elle est peu chargée, sur trois ordres de grandeur). La plaque du
haut descend d'une case pendant que le dessin interpole de 0 à 1 : chaque nœud est à sa position plus cette part de son
déplacement calculé, à sa vraie taille. La page écrit la raideur en µN par case et en N/m (une case de 7 µm, le choix de
M2), les comptes (nœuds tenus et poussés, poutres et nœuds, ponts) et le plus grand effort.

Le nuage. La page lit un nuage **calculé d'avance** : `examples/nuage_piece.rs`
(`cargo run --release --example nuage_piece`) joue les 40 colonies des graines 1 à 40 jusqu'à leur durée (le pas 100),
écrase chacune entre les deux plaques et écrit `references/nuage-piece.txt`. Le fichier est embarqué dans le module par
`include_str!` ; le module le lit (`lire_nuage_piece`), en tire la **droite** (`nuage::ajuster`, les moindres carrés de
`log K` sur `log ρ`) et la **médiane des ponts** (la raideur avec les ponts divisée par la raideur sans eux). Les tests
refont ses 40 lignes sans passer par l'exemple.

Les fonctions exportées nouvelles, par familles :

- la pièce et l'essai : `mycelium_colonie_ecraser`, `mycelium_colonie_issue`, `mycelium_colonie_raideur`,
  `mycelium_colonie_raideur_newtons_par_metre`, `mycelium_colonie_piece_epaisseur`, `mycelium_colonie_piece_delta` ;
- le réseau élagué et sa solution : `mycelium_colonie_piece_noeuds`, `mycelium_colonie_piece_noeud`,
  `mycelium_colonie_piece_plaque`, `mycelium_colonie_piece_poutres`, `mycelium_colonie_piece_bout`,
  `mycelium_colonie_piece_deplacement`, `mycelium_colonie_piece_effort`, `mycelium_colonie_piece_effort_max`,
  `mycelium_colonie_piece_tenus`, `mycelium_colonie_piece_pousses`, `mycelium_colonie_piece_ponts`,
  `mycelium_colonie_piece_termes` ;
- les plaques et la densité : `mycelium_colonie_plaques_touchees`, `mycelium_colonie_densite` ;
- le nuage : `mycelium_nuage_colonies`, `mycelium_nuage_points`, `mycelium_nuage_point`, `mycelium_nuage_ecartees`,
  `mycelium_nuage_ecartee`, `mycelium_nuage_droite`, `mycelium_nuage_facteur_des_ponts`.

## La référence

Aucune raideur de colonie n'est publiée à cette échelle (une colonie seule ; voir l'étape 15) : il n'y a rien à
reproduire, et la page ne calcule rien — elle lit le module et
dessine. La scène est celle de l'étape 30, et l'essai est celui de l'étape 30, avec ses deux choix (`EPAISSEUR` = 1,
`DELTA` = 1,0). Chaque nombre affiché a son statut, ceux de l'étape 30 : **calculé** (tiré d'un nombre lu par un calcul
écrit, sans mesure publiée), **mesuré** (une mesure du pilote, un ordre de grandeur), et, pour ce qu'aucun test ne
vérifie, **un dessin**.

| Quoi | D'où | Statut |
|---|---|---|
| La raideur (µN par case et N/m), les comptes (nœuds tenus et poussés, poutres, ponts), le plus grand effort, les déplacements et les efforts du dessin | le module, au bit près des tests natifs et sous Node | **calculé** |
| Le nuage (ses 40 lignes), sa pente, son `R²`, le facteur des ponts | le module, refait par les tests | **calculé** |
| « pas 65 », « une case », « une couche », « 7 µm » | les textes de la page (et la couche que la page lit par `mycelium_colonie_piece_epaisseur`), prouvés par les tests | **textes de la page** |
| La teinte des poutres et la descente de la plaque | un dessin, sans test | **dessin** |
| Le temps et la mémoire de l'essai | mesurés par la page, dans le navigateur | **mesuré par la page**, pas par le banc |

## Ce que les tests vérifient

Vingt et un tests dans les quatre fichiers de l'étape, et celui de cette section.

- **`etape_31_pont.rs`** (quatre tests) : la suite commune, jouée par les fonctions du pont, est celle que le côté
  natif recalcule sans `vitrine_colonie3d` (ligne à ligne puis en entier), avec les nombres figés de la graine 1
  (états, essais, premier contact au pas 65) ; les six codes d'issue et les deux choix de l'essai (`EPAISSEUR`,
  `DELTA`) sur deux hyphes verticaux faits à la main ; le premier contact des graines 1 à 40, et une graine sans contact
  (5 014 372) ; et `toucher_les_deux_plaques_annonce_l_essai` : `touchees == 3` si et seulement si l'essai a des nœuds
  tenus et des nœuds poussés, graines 1 à 4 aux pas 55, 66 et 80, et aux premiers contacts 65 (graine 1), 68 (14), 55 (18)
  et 53 (33).
- **`etape_31_nuage.rs`** (huit tests) : l'en-tête et une ligne par graine (40) ; les graines 1 à 40 redonnent leur ligne
  au bit près, sans l'exemple (quatre tests de dix graines) ; l'exemple écrit les mêmes lignes pour les graines 1, 5, 18
  et 39, et une ligne `ecartee` pour la graine 5 014 372, qui ne relie pas ses plaques ; le pont lit le nuage du fichier
  et en tire la droite et le facteur — 40 colonies, 40 points, aucune écartée, chaque champ au bit de celui du fichier, la
  pente 4,442680360879946, l'ordonnée 0,4908068729024433, le `R²` 0,3708926367792754, le facteur 12,623782367911414, du
  plus petit rapport 4,492673705494534 au plus grand 46,63289314255802, et ce que la page en écrit (4,44 ; 0,37 ; 13 ; 4 ;
  47) ; une ligne mal écrite est refusée à son numéro, et le facteur est la médiane (des rapports 2, 4 et 10, puis 4 et
  7).
- **`etape_31_artefact.rs`** (trois tests) : la forme du module — il n'importe rien, toute exportation de fonction
  commence par `mycelium`, et les 27 fonctions nouvelles sont exportées avec leur signature ; la suite de l'étape, lue
  par Node, est chaîne pour chaîne celle du calcul natif **sans passer par `vitrine_colonie3d.rs`** (la colonie par
  `Colonie3d`, la densité par `Cavite3d`, les plaques par `Plaques`, l'essai par `ecraser`, le nuage par une lecture
  du fichier faite dans le test) ; le fil (`tests/etape_31/fil-wasm.mjs`) exécute `docs/ecrasement.js` et rend, aux
  pas 10 et 100, les nombres du calcul natif, avec ses quatre tampons transférés, ses deux textes d'erreur et ses
  quatre messages.
- **`etape_31_page.rs`** (six tests) : le `<select id="scene">` a dix `<option>` de `"0"` à `"9"`, la dixième
  « La pièce écrasée », et le code porte l'empreinte de `references/colonie-piece.empreinte` ; les seize éléments de
  la pièce existent et sont demandés par `getElementById` ; la page dit ce que le chiffre est et n'est pas (le réseau
  simulé, pas un vrai champignon ; une case de 7 µm ; les ponts qui la multiplient par 4 à 47) ; le fil est le seul
  `new Worker(`, c'est `new Worker("ecrasement.js")`, il n'emploie ni `fetch`, ni `import`, ni `.wasm`, et chaque nom
  `mycelium_…` qu'il emploie est une exportation du module ; la page lit ses nombres dans le module et n'écrit aucune
  valeur du prototype en dur ; les deux scripts sont du JavaScript valide (`node --check`).
- **`etape_31_modele.rs`** : cette section.

Les tests des étapes 21, 25 et 28 passent de neuf à dix scènes : les empreintes de référence écrites dans `colonie.js`
gagnent celle de la pièce, le `<select>` a dix `<option>`, le numéro refusé par `mycelium_colonie_choisir` passe de 9 à
10, et les quatre `<option>` des moules sont lues à leur rang (6 à 9) au lieu d'être les dernières.

## Ce qu'on voit

La dixième scène, « La pièce écrasée », se choisit dans le `<select>` ; la page ouvre toujours sur la scène 0. Elle
montre les **deux plaques** en pavés translucides, la colonie qui pousse depuis le plancher, et le bouton
« Écraser », d'abord éteint : il s'allume quand un bout de filament touche chaque plaque — avec la graine 1, au pas 65.
Appuyer dessus arrête la croissance et lance l'essai ; le bloc dit le pas écrasé, puis la raideur en µN par case et en
N/m, les nœuds tenus et poussés, les poutres et les nœuds, les ponts, le plus grand effort, et le temps et la mémoire
de l'essai. La pièce élaguée remplace la colonie : chaque poutre est teintée selon son effort normal — bleu comprimée,
rouge tirée, gris peu chargée —, la plaque du haut descend d'une case, et chaque nœud suit son déplacement calculé,
à sa vraie taille.

Le **nuage** de la page est celui de `references/nuage-piece.txt`, refait à l'étape 36 avec le bord du cube pour mur :
graines 1 à 40 au pas 100 ; **les 40 colonies relient les deux plaques** ; la pente est **4,443** et le `R²` **0,371** ; les
ponts multiplient la raideur par **12,62** en médiane, de **4,49 à 46,6** selon la colonie. Ces densités vont de 1,53 à 1,94 :
elles se ressemblent trop, la droite suit mal les points, et la page le dit. (À l'étape 31, 33 colonies reliaient leurs
plaques, 7 non ; sur des densités de 0,36 à 1,82, la pente était 2,546, le `R²` 0,909, et le facteur 13,16, de 1,88 à 32,0.)
Ce sont les nombres que figent les tests de `tests/etape_31_nuage.rs`, et la page les lit dans le module : le nuage se
dessine en échelle logarithmique, avec ses points, sa droite et, cerclé, le point de la colonie écrasée — celui de sa graine
dans le nuage au bit près, ou un point calculé ici si sa graine ou son pas n'y est pas.

**Les mesures** : du prototype, statut **mesuré**, pas une référence. Le module passe de **268 991 octets** à la taille que
la tâche `vitrine` de cette vague a mesurée, **418 915 octets** (`wc -c` de `docs/mycelium.wasm`). En wasm, sous Bun (le
moteur JavaScriptCore), l'essai prenait de **0,03 à 1,23 s** et la mémoire du fil montait de **24 à 263 Mo** pour les 33
colonies qui traversaient au pas 100 (graine 1 : **1,0 s** et **178 Mo**) ; depuis l'étape 36, pour les 40, de **0,37 à
1,97 s** et de **65 à 162 Mo** (graine 1, jouée la première : **1,97 s**, la plus lente, et **149 Mo**) ; Chrome et Firefox
ne sont pas mesurés (Edge l'est, aux étapes 35 et 36). Le bouton s'allume quand un bout de filament touche chaque plaque :
sur **120 graines × 81 pas** (9 720 états) et **601 essais**, cela a toujours coïncidé avec un essai qui relie les plaques —
**mesuré, pas prouvé** ; sinon la page dirait « ne relie pas les deux plaques », sans chiffre faux. Depuis l'étape 36, les
4 926 essais au pas 100 de `references/recherche-piece.txt` et de `references/choix-piece.txt` relient tous leurs plaques :
aucune colonie qui ne les touche pas n'est parmi eux.

## Les limites

- **La raideur est celle du réseau simulé, avec des raideurs d'hyphe choisies ; aucune raideur de colonie n'est publiée
  à cette échelle.** Des mousses et des films de mycélium pur, de quelques centimètres, ont des modules publiés
  (voir l'étape 15).
  Rien ne la compare à une mesure d'un vrai mycélium.
- **La règle de contact pèse sur `K`** : un pont par soudure d'anastomose, de mêmes raideurs qu'une hyphe, la multiplie
  de 4 à 47 (médiane 12,62). Une vraie anastomose fond les parois, et rien ne dit qu'elle est aussi raide.
- **Le nuage est celui d'une durée**, 100 pas : les points d'une même graine sont corrélés, et le `R²` ne dit pas la
  précision d'une pente.
- **La page n'est pas essayée par les tests dans un vrai navigateur** : le dessin, WebGL et la mise en page ne sont
  vérifiés par aucun test ; seuls les nombres que la page lit le sont.
- **Un téléphone peut manquer de mémoire** au-delà de 200 Mo : le fil s'arrête et la page le dit, sans chiffre faux.
- La teinte des poutres et la descente de la plaque sont un dessin, sans test ; les mesures du pilote (le temps, la
  mémoire, les 601 essais) ne sont pas rejouées.

# La recherche de variantes de la pièce (étape 32, marche 5 de la 3D)

`src/recherche.rs` décrit une **variante** de la scène `colonie-piece` (la pièce écrasée de l'étape 30) : on ne change
que la spore, la nourriture et le moule ; le reste est la scène (le cube de 16 cases, les deux plaques d'une couche,
100 pas, la croissance, le couplage, le thigmotropisme et l'anastomose de la pièce). Une variante s'écrit en scénario,
se tire au hasard, se mesure sur une graine, et des variantes se classent par la médiane d'un critère. **Une
recherche, pas une optimisation prouvée** ; le banc **ne prédit pas** la résistance d'un vrai matériau ; « la
meilleure » est la meilleure de ce tirage, sur ces graines, pour ce critère. Le noyau ne change pas.

## La variante

- **La spore** : une case de la cavité.
- **La nourriture** : la quantité déposée dans chaque case (de 0,50 à 2,00, contre 1 dans la pièce) et 0, 1 ou 2
  gouttes (de 100 à 1 000).
- **Le moule** : plein (pas de moule), une colonne (un pavé vertical), une brique creuse fermée ou un tube (la même
  brique, ouverte en haut et en bas), toujours du plancher au plafond.

La variante 0, `Variante::ordinaire()`, est la pièce, au bit près (son empreinte est celle de
`references/colonie-piece.empreinte`). **Le tirage n'allume jamais le chimiotropisme** : la recherche garde le champignon de
la pièce. Pourquoi, statut **mesuré** (par le pilote, 10 graines par cas, sur Windows, avant que le bord du cube soit un
mur ; ces mesures ne sont pas gardées dans le dépôt) : une goutte seule ne changeait presque rien (`K` 14,0 contre 13,7) ;
c'est le chimiotropisme qui agissait (18 à 19), même avec une goutte vide ; tiré avec les gouttes, il aurait fait attribuer
aux gouttes ce qui vient d'un comportement du champignon.

## La mesure

Pour une variante et une graine, la colonie est regardée du pas 0 au pas 100 :

- **le premier contact** : le premier pas où des bouts de filament touchent les deux plaques (la règle du bouton
  « Écraser » de la page) ;
- **le mi-remplissage** : le premier pas où la colonie a atteint la moitié des cases de son moule ;
- à la fin, la longueur totale de filament `L`, la densité, l'essai de l'étape 30 et sa raideur `K` (nulle si la
  colonie ne relie pas les plaques ; un refus garde son code).

## Les critères

- **La raideur** `K` ;
- **la raideur pour son poids** `K / L` (à filament uniforme, `L` est le poids de la pièce) ;
- **le temps de remplissage** (le mi-remplissage, plus petit = meilleur ; jamais atteint : le pire).

Un refus compte 0, le pire, pour les deux raideurs. Ce sont des **choix** du banc, comme le seuil de la moitié.

## Le bilan

Le bilan d'une variante sur ses graines donne la médiane, les quartiles (les charnières de **Tukey**), le minimum et
le maximum. Le classement se fait par la médiane, à égalité le plus petit numéro. **La supériorité** d'une variante
sur une autre est la part des paires (une graine de chacune) où la première l'emporte, une égalité comptant pour
moitié : la statistique de **Mann** et Whitney divisée par le nombre de paires. Elle se dit : « si l'on tire une
colonie de chaque, elle l'emporte X fois sur 10 ».

## La recherche

La recherche est gardée dans `references/recherche-piece.txt` (des tests en refont des lignes au bit près, sans l'exemple)
et jouée par `examples/recherche_piece.rs` (`variantes`, `mesurer`, `bilan`, `confirmer`, `rendre` et, depuis l'étape 36,
`contact` ; une tranche de colonies par processus, en `--release`) : la variante 0 et 240 variantes tirées d'un seul `Alea`
de graine 2026 ; chacune sur les graines 1 à 6 ; pour chaque critère, les 5 meilleures par la médiane ; puis la variante 0
et ces variantes sur les graines neuves 101 à 140, qu'elles n'avaient jamais vues. Ce protocole est un **choix**. Calculée
d'abord le 17/12/2026 ; **refaite le 25/12/2026** avec le moteur de l'étape 36, où le bord du cube est un mur : 1 926
colonies, aucun refus du calcul, et **toutes relient leurs deux plaques** (avant, 356 sur 1 966 ne les reliaient pas).

## Ce que la recherche donne

Statut **mesuré** (ce sont les nombres de ce fichier, avec le bord du cube pour mur ; les tests les figent, ils ne les
prouvent pas) :

- **la raideur** : le classement des graines 1 à 6 est 43, 195, 101, 49, 125 ; la meilleure des cinq sur les graines
  neuves est la variante 101 (un tube de 11 × 13 cases, paroi de 5, 1,89 fois la nourriture), médiane 71,6 µN par case
  contre 29,2 pour la pièce ; elle l'emporte 9,99 fois sur 10 ;
- **la raideur pour son poids** : la variante 18 (une colonne de 4 × 3 cases, 1,59 fois la nourriture), médiane 0,0203
  contre 0,0037 (µN par case et par case de filament) ; 10 fois sur 10 ;
- **le temps de remplissage** : la variante 18 encore, 30 pas contre 63,5 ; 10 fois sur 10 ;
- **les 15 places des trois sélections** (11 variantes) battent toutes la pièce, de 9,91 à 10 fois sur 10 ; mais la
  meilleure ne bat la deuxième que 5,7, 6,8 et 6,5 fois sur 10 : pour la raideur, **presque à pile ou face**. Ce que la
  recherche trouve, ce sont des familles (pour la raideur, plus de nourriture ; pour les deux autres critères, des
  colonnes étroites), pas une gagnante ;
- **le bruit** : l'écart interquartile des médianes des variantes vaut 3,41, 2,38 et 1,33 fois la médiane des écarts
  interquartiles entre les graines d'une même variante ; avec les mêmes valeurs mélangées au hasard entre les
  variantes, ce rapport vaut environ 0,5 et n'a pas dépassé 0,69 en 2 000 mélanges (calculé hors du dépôt) : les
  variantes diffèrent bien plus que le hasard des graines.

Avant l'étape 36, le classement de la raideur était 101, 48, 141, 215 et 77 : des tubes, dont les premiers ne reliaient pas
leurs plaques avec 4 à 8 graines neuves sur 40, et la 77, choisie pour les relier à chaque fois (section suivante).

## Ce que les tests vérifient

- **`etape_32_variante.rs`** : la variante de la pièce et son texte contre le contrat, les formes de moule et leur
  cavité, l'écriture et la relecture au bit près, les refus de `lire`, les bornes du tirage, et le noyau qui ne
  connaît pas la recherche.
- **`etape_32_tirage.rs`** : les constantes et les bornes, le tirage reproductible et figé de la graine 2026, le
  nombre fixe d'appels à l'aléa, et les tirages dans les bornes, lisibles et constructibles dans leur cavité.
- **`etape_32_mesure.rs`** : la variante 0 redonne la pièce au bit près, `mesurer` est la chaîne faite à la main, les
  mesures figées se refont au bit près, le dernier pas et la moitié exacte comptent, la ligne de mesure se relit.
- **`etape_32_classement.rs`** : les critères, la médiane, les quartiles de Tukey, l'écart interquartile, le bilan,
  le classement et la supériorité de Mann-Whitney, sans tolérance.
- **`etape_32_reference.rs`** : les parties du fichier, la variante 0 et les variantes tirées de 2026, les mesures
  relues et ordonnées, les sélections, les mesures neuves sur 101 à 140 et des lignes refaites au bit près.
- **`etape_32_modele.rs`** : cette section.

## Les limites

- **La meilleure du simulateur**, pour ses choix (la règle des ponts d'anastomose, les plaques d'une couche, les
  raideurs d'hyphe).
- **Les gagnantes prennent les pentes faciles** : plus de nourriture rend plus raide, et la meilleure de la raideur
  est près du plafond de 2,00 ; un plafond plus haut donnerait sans doute plus ; un petit moule se remplit vite et
  serre le filament.
- **Le temps de remplissage se compte dans le moule** et récompense les petits moules.
- **Un tirage au hasard** dans un espace choisi, pas une optimisation de forme.
- **La spore n'est au plancher que dans peu de variantes** ; le chimiotropisme n'est pas tiré.
- **De la recherche, la page ne montre pas le classement** : seulement la pièce choisie, et comment elle l'a été (sections
  des étapes 33 et 36).

# La pièce choisie sur la page (étape 33, marche 5 de la 3D)

**Depuis l'étape 36, la scène 10 montre une autre pièce, la 9850, et le classement a quitté la page** (voir sa section).
Cette section dit ce que la page montrait de l'étape 33 à l'étape 35 : ses nombres sont ceux du moteur d'alors, où une
pointe attendait au bord du cube. En restent : les deux cubes côte à côte, la seconde instance, et les deux essais l'un
après l'autre.

Pour la recherche de l'étape 32, André avait choisi le critère « la raideur », et une pièce qui tienne à chaque fois. La
page de la colonie (`docs/colonie.html` et `docs/colonie.js`) a gagné une onzième scène : la pièce choisie par la
recherche, à côté de la pièce ordinaire, qu'on fait pousser et qu'on écrase, avec le classement de la recherche pour la
raideur. Le noyau ne change pas, ni l'essai, ni la recherche ; la page ne calcule rien : elle lit le module et dessine.

## La scène 10

`mycelium_colonie_choisir` prend un numéro de 0 à 10. Le 10 était `colonie-piece-77`, la scène de
`scenarios/colonie-piece-77.txt` (retiré à l'étape 36), embarquée dans le module par `include_str!` comme les dix autres.
C'était la variante 77 de `references/recherche-piece.txt`, écrite telle que `recherche::texte` l'écrit : un tube de 5 × 9
cases, de paroi 2, ouvert sur les deux plaques (640 cases libres, sur les 4 096 du cube) ; 1,74 fois la nourriture de la
pièce dans chaque case, et deux gouttes de 850 et 750 ; la spore au-dessus du plancher, en (4, 9, 5). Le reste est la
pièce : le cube de 16 cases, la croissance, le couplage, le thigmotropisme, l'anastomose et les 100 pas. La scène 9 est la
pièce, la variante 0, au bit près.

**Pourquoi la 77**, un choix fait sur les nombres d'alors de l'étape 32 : la ligne `selection raideur` rangeait les cinq
meilleures variantes par la médiane de `K` sur les graines 1 à 6 : 101, 48, 141, 215 et 77. Sur les 40 graines neuves
(101 à 140), la 77 était la seule des cinq qui reliait ses deux plaques à chaque fois : 40 sur 40, contre 32, 32, 35 et 36.
Sa médiane y était de 41,7 µN par case, son plus petit `K` de 27,7, et elle était plus raide que la pièce ordinaire sur
toutes les paires de graines. La 101, la première, avait la plus grande médiane (47,2) mais ne reliait pas ses plaques avec
8 graines sur 40 ; elle ne battait la 77 que sur 58 % des paires : entre les cinq, rien de net. « Tenir » voulait dire
relier ses deux plaques, sur ces 40 graines neuves ; ce n'était pas une promesse pour toute graine.

## Le classement dans le module

`src/vitrine_recherche.rs`, un fichier à part (le noyau, `vitrine_colonie3d` compris, ne connaît pas la recherche),
embarquait `references/recherche-raideur.txt`, un extrait du fichier de la recherche : les lignes de la variante 0 et des
cinq variantes de la ligne `selection raideur`, leurs 276 mesures et cette ligne. Six fonctions exportées
(`mycelium_recherche_*`) donnaient à la page les bilans et les supériorités, calculés par `src/recherche.rs`. **L'étape 36
a retiré le fichier, l'extrait et les six fonctions** : la page ne montre plus ce classement, qui reste dans
`references/recherche-piece.txt`. Le pont garde `texte_de_la_scene`, qui n'est pas exportée.

## La page

La scène 10 montre **deux cubes côte à côte** : à gauche la pièce choisie, à droite la pièce ordinaire, poussées avec
la même graine, pas pour pas. La pièce ordinaire est la scène 9, calculée par une **seconde instance** du même module
compilé, créée au chargement : sa propre mémoire, sa propre colonie. Chaque cube est un groupe three.js qui tourne sur
lui-même, du même angle. Le bouton « Écraser les deux » s'allume quand la pièce choisie touche ses deux plaques (la 77,
avec la graine 1, au pas 37) ; il fait l'essai de l'étape 30 sur les deux colonies **l'une après l'autre**, la choisie puis
l'ordinaire, chacune dans le fil de l'étape 31 (`docs/ecrasement.js`, inchangé), qui rejoue la colonie, vérifie son
empreinte et l'écrase. Le bloc « La pièce choisie » écrit leurs nombres côte à côte ; une pièce qui ne relie pas ses
plaques a une raideur nulle. À la fin de la scène, la page vérifie aussi l'empreinte de la pièce ordinaire, celle de la
scène 9.

Le bloc du classement, sous le cube, était un tableau de six lignes, les cinq puis l'ordinaire : le moule, la nourriture
et les gouttes ; les médianes de `K` ; les graines neuves où la pièce relie ses plaques ; et « bat l'ordinaire X fois sur
10 » (la supériorité de l'étape 32). Il disait pourquoi la 77, ce que « tenir » veut dire (et que la pièce montrée ne
tenait pas avec la graine 150), que les cinq étaient une famille et non une gagnante nette, et que c'étaient les meilleures
de 240 tirages du simulateur, pas d'un vrai matériau.

## La référence

Aucune : comme à l'étape 32, « la meilleure » est la meilleure de ce tirage, sur ces graines, pour ce critère, et le
banc ne prédit pas la résistance d'un vrai matériau. Le statut de ce que la page affiche encore :

| Quoi | D'où | Statut |
|---|---|---|
| La raideur des deux pièces (µN par case et N/m), leurs comptes, le plus grand effort | le module, `ecraser` lu tel quel (étape 31) ; pour la scène 10, le même `K` que `recherche::mesurer`, au bit | **calculé** |
| Le temps et la mémoire des deux essais | mesurés par la page, dans le navigateur | **mesuré par la page**, pas par le banc |
| Les deux cubes côte à côte, leurs teintes | un dessin, sans test | **dessin** |

## Ce que les tests vérifient

Depuis l'étape 36, ces tests jugent la 9850 :

- **`etape_33_scene.rs`** (quatre tests) : le fichier de la scène 10 est `recherche::texte` de la variante 9850 (hors
  commentaires, au caractère près) et se relit en elle ; le pont l'embarque ; la scène 9 se relit en la variante 0 et les
  scènes 0 à 8 ne sont pas des variantes ; ce que la page dit de la pièce est dans la variante ; sa référence de la graine
  1 ; la scène 10 jouée par le pont est, pas pour pas, la colonie de `recherche::colonie`, et rend, écrasée au pas 100,
  les nombres de deux mesures figées, au bit près ; la scène 9 aussi ; et une graine où la pièce ne touche ses deux
  plaques à aucun de ses 100 pas (5 032 440).
- **`etape_33_artefact.rs`** (trois tests) : la forme du module, sans les six fonctions du classement ;
  `tests/etape_33/piece-wasm.mjs` sous Node rend, chaîne pour chaîne, la suite calculée en natif sans le pont : la scène 10
  aux graines 1, 244 et 5 032 440 (premier contact, état, essai) ; `tests/etape_33/fil-wasm.mjs` joue le fil sur les deux
  pièces, graines 244 et 5 014 372.
- **`etape_33_page.rs`** (six tests) : onze options, la onzième « La pièce choisie et l'ordinaire » ; l'empreinte de la
  scène 10 ; les dix-huit éléments de la scène 10 ; les phrases de la page et la description de la scène ; ce que la page
  lit dans le module, et n'écrit pas en dur (le bloc « Pourquoi cette pièce » écrit ses nombres, que `etape_36_page.rs`
  refait) ; `node --check` ; et la page jouée sans navigateur
  (`tests/etape_33/page-wasm.mjs` : `colonie.js` lui-même, le vrai module, le texte du fil, un faux document), qui
  affiche au long d'un parcours ce que dit `tests/etape_33/page-attendue.txt`.
- **`etape_33_modele.rs`** : cette section, et la doc de `src/lib.rs`.

Quinze tests gelés avaient changé avec elle : le numéro refusé par `mycelium_colonie_choisir` passe de 10 à 11 (étapes 21,
25, 28 et 31, leurs scripts compris) ; les empreintes écrites dans `colonie.js` sont onze, la dernière celle de la
scène 10 (étapes 21, 25 et 28) ; le `<select>` a onze options, la pièce écrasée à la dixième place (étapes 25 et 31) ; le
fil reçoit l'empreinte de la colonie de l'étage qu'il écrase, `empreinte(e.m)` (étape 31) ; `src/lib.rs` dit « parmi
onze » (étape 31).

## Ce qu'on voit

La onzième scène, « La pièce choisie et l'ordinaire », se choisit dans le `<select>`. Deux cubes de 16 cases côte à
côte : à gauche, la pièce choisie, sa paroi en teinte bleutée, ses deux gouttes ; à droite, la pièce ordinaire, tout le
cube, sa spore au plancher ; leurs plaques au plancher et au plafond. Les deux colonies poussent ensemble. « Écraser les
deux » arrête la croissance : les deux pièces élaguées remplacent les colonies, teintées selon leurs efforts, et chaque
plaque du haut descend d'une case. Le bloc « Les mesures » suit la pièce choisie. Du temps de la 77, avec la graine 1 : la
choisie touchait ses deux plaques au pas 37, l'ordinaire au pas 66 ; écrasées au pas 100, 35,6 µN par case (5,09 N/m)
contre 8,29 (1,18 N/m).

## Les mesures

Celles de l'étape 33, avec la 77 et le moteur d'alors (celles d'aujourd'hui sont dans la section de l'étape 36). Du
prototype, statut **mesuré**, pas une référence. Le module passe de **418 915 octets** à la taille que la tâche
`vitrine` de cette vague a mesurée (`wc -c` de `docs/mycelium.wasm` ; le prototype, construit sous Windows : 508 985) :
l'extrait de la recherche, le code de lecture et de bilan de la recherche, et la scène. La page, hors module et
bibliothèques, passe de 148 013 à 174 703 octets, sous le plafond de 200 Ko. En wasm, sous Bun (le moteur
JavaScriptCore), sur les graines 1 à 40 et 101 à 140 au pas 100 : l'essai de la pièce choisie prend de 0,37 à 1,31 s et
monte la mémoire de son fil de 75 à 102 Mo ; celui de l'ordinaire, jusqu'à 2,0 s et 208 Mo ; les deux, l'un après
l'autre, jusqu'à 2,7 s et 208 Mo au plus (en même temps, ils auraient pris jusqu'à 297 Mo) ; la simulation des deux
colonies, de 0,01 à 0,06 s. Sur ces 80 graines, la 77 relie toujours ses plaques, et les 92 essais des graines de
l'extrait redonnent son `K` au bit près. Sur les graines 141 à 260, mesurées par le juge de l'étape : elle les relie 119
fois sur 120 ; avec la graine 150 elle ne les relie pas, et son plus petit `K` est 9,67 µN par case (graine 173).
Chrome et Firefox ne sont pas mesurés.

## Les limites

- **Les meilleures de 240 tirages du simulateur, pas d'un vrai matériau** : les raideurs sont celles du réseau simulé,
  avec les choix du banc (les raideurs d'hyphe, les ponts d'anastomose, des plaques d'une couche).
- **« Tenir » était mesuré sur 40 graines neuves**, pas prouvé, et faux pour une graine au moins : avec la graine 150, la
  77 ne reliait pas ses plaques. L'étape 34 l'a comptée ensuite : 1 349 échecs sur 100 000 graines, et aucun sur les mêmes
  quand le bord du cube est un mur ; elle échoue encore 8 fois sur 300 000 autres (étape 36).
- **Un petit moule** : la 77 ne remplit qu'un tube de 640 cases, que le filament serre ; sa raideur pour son poids est un
  autre critère (étape 32), et la recherche dit déjà que les gagnantes prennent les pentes faciles.
- **Une seconde instance du module** vit avec la page dès son chargement, même hors de la scène 10 ; sa mémoire ne
  rétrécit pas : 1,1 Mo neuve, de 7 à 18 Mo après les 100 pas de la pièce (graines 1, 2, 22 et 140, mesuré sous
  Bun) ; depuis l'étape 36, de 18 à 32 Mo (graines 1 à 40).
- **La page n'est pas essayée par les tests dans un vrai navigateur** : les deux cubes, leur rotation, WebGL et la mise en
  page du tableau ne sont vérifiés par aucun test ; les nombres que la page lit et les textes qu'elle écrit le sont,
  sous Node, avec un faux document.

# Le bord du cube est un mur (étape 34)

De l'étape 20 à l'étape 36, une pointe dont le pas sortait du cube restait où elle était et retentait au pas suivant. La
première pointe d'une colonie pouvait y rester des dizaines de pas, et la colonie ne poussait pas. L'étape 34 a permis de
faire du bord du cube un mur, où une pointe se conduit comme contre un obstacle (étape 23) : une ligne **provisoire** du
scénario, `bord mur`, allumait cette conduite, une scène à la fois. **Depuis l'étape 36, c'est la conduite de toutes les
colonies : la ligne n'existe plus**, et la lecture la refuse.

## Ce que fait le code

- **Le contact.** Le dehors du cube compte comme bloqué. Un pas qui en sort touche la première face que son segment
  rencontre, d'un obstacle ou du bord (`face_touchee_3d`) ; à égalité exacte, une face haute avant une face basse, puis
  `x`, `y`, `z`.
- **Ensuite, la règle de l'étape 23, sans exception** : longer sous l'angle critique, sinon s'arrêter et se partager en
  `+p` et `−p`, là où un pas plein est libre. Un second contact dans le même pas, obstacle ou bord, est un coin
  concave : un arrêt.
- **La mémoire** est gardée, mais une face du cube n'a pas de bout : la pointe la suit tout droit jusqu'à une autre
  face, une soudure, ou une case sans nourriture, où elle oublie.
- **À `thigmotropisme 0`**, la pointe reste où elle est, comme devant un obstacle : c'est l'attente d'avant, bit pour bit.
- **Les tirages.** Un contact n'en fait aucun. Tant qu'aucun pas ne sort du cube, la colonie est la même qu'avant, bit
  pour bit ; l'écriture canonique n'a rien de plus.

## La référence

La conduite contre un mur est celle de l'étape 23, avec sa source (Held et coll. 2019). Que le bord du cube soit un mur
est un **choix** du banc, celui que le substrat fait déjà : aucun flux ne passe par le bord.

## Les mesures

Statut **mesuré**, le 23/12/2026, sur les graines 2 000 001 à 2 100 000, que personne n'avait regardées, contre un
critère écrit d'avance ; Windows et Linux ont rendu les mêmes nombres. Aucun test ne rejoue ce tableau.

| | L'attente au bord (sans la ligne) | Le bord est un mur (avec) |
|---|---|---|
| la 77 ne touche pas ses deux plaques, sur 100 000 graines | 1 349 fois | 0 fois |
| la pièce ne touche pas ses deux plaques, sur 100 000 graines | 24 667 fois | 2 fois |
| `K` médian de la 77, puis de la pièce (µN par case), sur les 40 premières ; 0 quand elle ne relie pas | 39,8 ; 9,2 | 40,3 ; 27,7 |
| densité de filament dans la couche de cases du bord, sur celle du reste : la 77, puis la pièce, médianes sur ces 40 | 1,02 ; 1,00 | 1,76 ; 1,36 |

Ce que cela prouve, au risque de 0,1 % : avec le mur, la 77 échoue moins d'une fois sur 2 000, la pièce moins d'une fois
sur 700. Cela arrive encore : sur les graines 3 000 001 à 3 100 000, la 77 échoue 3 fois. Et la règle fait parfois
échouer une colonie qui tenait sans elle : avec la graine 3 025 821, la 77 s'éteint (un test le fige) ; avec la graine
2 028 555, la pièce pousse, mais ne touche pas ses deux plaques en 100 pas.

## Ce que les tests vérifient

- **`etape_34_bord.rs`** (quatorze tests) : la colonie est celle du même cube entouré de cases bloquées, que joue la règle
  de l'étape 23 (substrat et directions au bit près) ; des pointes suivies à la main ; la ligne `bord mur`, refusée ;
  trois empreintes, qu'un second moteur, écrit hors du dépôt, redonne, et six autres, celles que la ligne donnait ; et les
  empreintes du moteur d'avant, tant qu'aucun pas ne sort du cube, et à `thigmotropisme 0`.
- **`etape_34_contact.rs`** (sept tests) : `face_touchee_3d` contre `traverser_3d`, et contre un calcul en entiers qui ne
  suit pas les cases.
- **`etape_34_modele.rs`** : cette section, et la doc du bord dans `src/colonie3d.rs`.

## Les limites

- **L'attente au bord reste** à `thigmotropisme 0`, et dans le plan (étape 7).
- **Une pointe meurt au bord**, comme contre un moule, si aucune de ses deux branches n'a la place.
- **Le filament s'accumule contre les faces**, et des filaments droits les suivent, comme le long d'un moule. La pièce
  grossit (39 687 nœuds élagués en médiane sur ces 40 graines, contre 27 378 pour celles qui relient sans la ligne) et
  coûte plus cher à écraser.

# Le calcul plus léger (étape 35)

Deux corrections du calcul de la raideur (étapes 29 et 30), pour la page. **Ce sont les mêmes opérations, dans le même
ordre : aucun nombre ne change, bit pour bit.** Quand le bord du cube est un mur (étape 34), la pièce pousse plus dru, et
son réseau grossit : l'essai de la page aurait demandé jusqu'à plus de 300 Mo avec le calcul d'avant, quand un téléphone
peut manquer de mémoire au-delà de 200 (étape 31).

## Ce que fait le code

- **La mémoire** (`MatriceCreuse::depuis_blocs`, dans `src/creux.rs`, et `matrice_de_raideur`, dans `src/poutres3d.rs`).
  L'étape 29 rangeait d'abord dans une liste les 144 termes de chaque poutre, puis la triait pour en faire la matrice :
  la liste pesait bien plus que la matrice. Le motif vient maintenant le premier (pour chaque nœud qui porte une poutre,
  lui-même et les nœuds qu'une poutre lui joint), puis chaque terme s'ajoute à sa place, poutre après poutre, dans l'ordre
  d'avant.
- **L'attente** (`retrancher`, dans `src/creux.rs`). La factorisation retranche chaque colonne dans une fonction à part. Le
  moteur d'Edge ne passe à la version optimisée d'une fonction WebAssembly qu'à un nouvel appel (Chrome a le même moteur ;
  il n'est pas mesuré), et la factorisation entière n'en était qu'un, long de plusieurs secondes.

## Les mesures

Statut **mesuré**, le 25/12/2026, dans Edge 159 sur un PC Windows : ce que la page dit elle-même de ses deux essais, le
bord du cube étant un mur, avec une graine qui donne de gros réseaux (5 025 990). Une fois chacun ; aucun test ne les
rejoue.

| | Avant | Avec la première correction | Avec les deux |
|---|---|---|---|
| un réseau de 42 135 nœuds (une boîte creuse) | 308 Mo, 7,8 s | 179 Mo, 7,6 s | 179 Mo, 4,2 s |
| un réseau de 41 514 nœuds (la pièce de l'étape 30) | 299 Mo, 1,8 s | 155 Mo, 1,3 s | 155 Mo, 1,3 s |

## Ce que les tests vérifient

- **`etape_35_assemblage.rs`** (cinq tests) : la matrice faite par blocs est celle de la liste des mêmes termes, au bit
  près, sur des motifs et des réseaux au hasard et sur celui d'une colonie ; un ajout hors du motif panique.
- **`etape_35_memoire.rs`** : les octets demandés pendant l'assemblage d'un arbre de 20 000 nœuds, comptés : au plus
  1,25 fois la matrice, contre plus de 3 fois avec la liste (relevé à la main : 1,04 et 4,85).
- **`etape_35_factorisation.rs`** (trois tests) : la pièce de l'étape 30, une grille qui se remplit et des réseaux au
  hasard rendent les bits du moteur d'avant ; `retrancher` est toujours une fonction à part.
- **`etape_35_modele.rs`** : cette section.

## Les limites

- **Le gain d'attente n'est mesuré que dans Edge.** Un autre moteur que le sien peut n'y rien gagner.
- **Le module de la page a été reconstruit à l'étape 36**, avec la règle du bord pour toutes les colonies : les deux sont
  arrivés ensemble sur la page, pour que l'essai le plus lourd n'y monte pas à plus de 300 Mo.

# La règle du bord partout, et la 9850 sur la page (étape 36)

Deux changements, posés d'un seul coup : **le bord du cube est un mur pour toutes les colonies**, et la ligne provisoire de
l'étape 34 n'existe plus ; **la page montre une autre pièce, la 9850**, choisie dans une recherche cent fois plus grande que
celle de l'étape 32. Elle dit pourquoi elle, ce qu'elle vaut, et combien de fois elle échoue. Le module de la page,
reconstruit, prend en même temps le calcul plus léger de l'étape 35. Le banc ne prédit pas la résistance d'un vrai matériau.

## La règle partout

C'est la conduite de l'étape 34, sans rien de neuf : l'attente au bord ne reste qu'à `thigmotropisme 0`. Des onze scènes de
la page, huit ne changent pas à la graine 1, bit pour bit : quatre n'ont pas de thigmotropisme, et rien ne sort du cube dans
les quatre moules. La dixième, la pièce, et la quatrième, le mur percé, changent ; la onzième montre une autre pièce.

| À la graine 1, au pas 100 | L'attente au bord | Le bord est un mur |
|---|---|---|
| `colonie-mur` : segments ; part de l'autre côté du mur | 3 227 ; 7,4 % | 5 052 ; 19,3 % |
| `colonie-piece` : segments ; premier contact des deux plaques ; `K` | 25 548 ; pas 66 ; 8,29 µN par case | 41 656 ; pas 65 ; 28,3 µN par case |

## La recherche

Jouée le 24/12/2026 par un outil hors du dépôt, sur le moteur de l'étape 34 avec sa ligne. Le plan, les seuils et les
graines étaient écrits et figés avant la première mesure.

- **Le tirage** : 24 000 variantes, tirées par `recherche::tirer` d'un seul `Alea` de graine 2026 ; les 240 de l'étape 32 en
  sont les premières, la 9850 est la 9 850ᵉ.
- **Le tri.** Les graines qui classent (à partir de 11 001) n'ont servi à rien d'autre. La 77, déjà connue, est mise à part :
  23 999 pièces ont poussé, et 19 749 ont touché leurs plaques avec deux graines sans dépasser 45 000 nœuds. Une formule,
  calée sur les 240, en a désigné 4 800, qu'on a écrasées ; les 200 plus raides sont restées (18 se sont révélées trop
  grosses). Les 20 premières sans un échec de 0 à 9 999 ont été départagées par leur raideur, sur 40 graines de plus : les
  trois plus raides sont allées en finale, avec la 101, celle de l'étape 32. Un seul échec de 0 à 9 999 écartait une pièce :
  le 0 de la 9850 dans la première colonne du tableau plus bas était exigé, il ne la juge pas.
- **Le jugement**, une pièce après l'autre dans l'ordre du classement. La 9850, la première, a passé toutes les conditions :
  aucun échec de 0 à 9 999 (déjà compté au tri) ; puis, sur des graines que personne n'avait regardées, à partir de
  5 000 001 : 37 échecs au plus sur 300 000 (4) ; au moins 1,10 fois la raideur de la 77, sûr à 99 % (1,82) ; pas battue par
  l'ordinaire plus souvent que la 77, à graine égale (0 fois sur 1 000, contre 40) ; sur ces 1 000, 10 réseaux au plus de
  plus de 45 000 nœuds (aucun), et 10 refus du calcul au plus (aucun). **Les trois autres (10443, 19869 et 101) n'ont donc
  pas été jugées.**

`references/choix-piece.txt` garde les comptes du tri, recopiés de cet outil, et de quoi refaire la suite : les échecs des
trois pièces de la page, et leurs 3 000 raideurs. `examples/recherche_piece.rs` les refait : `variantes 2026 24000`, puis
`contact` et `mesurer`.

## La 9850

Une **boîte fermée et creuse** de 14 × 16 cases, haute de 16, aux parois de 2 cases : 2 144 cases libres, toutes dans
l'épaisseur des parois. Dans chacune, 1,94 fois la nourriture de la pièce ordinaire, et deux gouttes de 300 et de 750 ; la
spore est au plancher ; le reste est la pièce. Statut **mesuré** ; les tests refont chaque nombre depuis le fichier.

| | Raideur médiane, 1 000 graines | Échecs, graines 0 à 9 999 | Échecs, 300 000 autres |
|---|---|---|---|
| la 9850 | 85,6 µN par case | 0 | 4 |
| la 77 | 44,5 µN par case | 1 | 8 |
| l'ordinaire | 28,0 µN par case | 0 | 13 |

- **Échouer**, c'est ne pas toucher ses deux plaques au bout des 100 pas. La 9850 échoue avec les graines 5 032 440,
  5 033 764, 5 079 341 et 5 209 390 : laissée pousser, elle les toucherait entre les pas 102 et 105. Avec la 244, elle ne
  les touche qu'au pas 98, et sa raideur tombe à 3,11 µN par case, sous celle de l'ordinaire (18,3). Entre 4, 8 et 13 échecs,
  on ne peut pas dire, à 99 %, laquelle échoue le moins.
- **Sa raideur médiane dépasse celle de la 77 d'au moins 82 %, sûr à 99 %** ; environ 92 % à la mesure. La borne compare
  la 451ᵉ de ses mille raideurs à la 550ᵉ de celles de la 77 : chacun des deux rangs se trompe moins d'une fois sur 1 000.
- **C'est une plus grosse pièce** : son filament est environ 2,3 fois plus long que celui de la 77. Rapportée à cette
  longueur, sa raideur est même plus basse, d'environ 18 % : mesuré, pas prouvé. Le critère, écrit d'avance, demandait la
  raideur tout court.

## La page

- **La scène 10** montre la 9850 (`scenarios/colonie-piece-9850.txt`) à côté de la pièce ordinaire. À la graine 1, elle
  touche ses plaques au pas 59, et vaut 88,7 µN par case au pas 100.
- **Le bloc « Pourquoi cette pièce »** remplace le classement des 240 : le tableau ci-dessus, et cinq notes. Ses nombres
  sont écrits dans `docs/colonie.html` ; un test refait chacun, récrit le texte autour, phrase par phrase, et refuse un mot
  de plus.
- **Retirés** : `src/vitrine_recherche.rs` et ses six fonctions exportées, `references/recherche-raideur.txt`, la scène de
  la 77, son empreinte et son aperçu. La recherche des 240 reste dans `references/recherche-piece.txt` et `src/recherche.rs`.
- **Les textes des scènes 3 et 9 et du nuage** suivent la règle.

## Les mesures

Statut **mesuré**, le 25/12/2026, sur un PC Windows, dans Edge 159 sauf mention ; aucun test ne rejoue les durées.

- **L'attente.** « Écraser les deux » a pris de 3,8 à 6,5 s (huit mesures avant la mise en ligne, huit sur la page en
  ligne) ; avant, par exemple 4,7 s (3,3 puis 1,4) avec la graine 1, et 4,9 s (3,7 puis 1,2) avec la 5 025 990, qui donne le plus gros réseau vu de la 9850 (42 135 nœuds, sur 110 000
  graines).
- **La mémoire de l'essai** : 179 Mo au plus, à cette même graine ; la pièce ordinaire, à son plus gros réseau vu (42 947
  nœuds, graine 5 000 697), 163 Mo sous Bun. Selon la graine, c'est plus ou moins qu'avec la page d'avant. Sur les graines 1 à
  200 (mesuré sous Bun, et dans Edge aux deux écarts extrêmes), les deux pages écrasent 196 fois ; la neuve demande plus 90
  fois, au pire 143 Mo de plus (graine 173 : 22 puis 165, parce que la colonie d'avant poussait à peine), et moins 106 fois.
  Celle d'avant allait de 22 à 281 Mo (graine 98), et dépassait 200 Mo 15 fois ; la neuve va de 92 à 175 Mo. À la graine 1,
  celle qui s'ouvre d'abord : 161 Mo au lieu de 152.
- **La page entière**, lue de l'extérieur sur son processus, monte à 273 Mo au lieu de 235 à la graine 1, et à 289 au lieu de
  496 à la graine 98.
- **Le module** passe de 508 982 à environ 412 600 octets (d'une machine à l'autre, sa taille change de quelques octets).

Rien n'est mesuré sur un téléphone.

Quatre aperçus sont refaits (`etape-23-mur-dessus.png`, `etape-23-mur-cote.png`, `etape-30-piece-cote.png` et
`etape-33-piece-0-cote.png`), et un neuf, `etape-36-piece-9850-cote.png`, montre la 9850 écrasée, à comparer à l'ordinaire.

## Ce que les tests vérifient

- **`etape_36_regle.rs`** : aucun des onze scénarios ne règle le bord ; dans les sept qui ont un thigmotropisme, une pointe
  qui a de quoi manger avance ou s'arrête ; les arrêts de la pièce contre le bord ; la 9850 ne quitte pas l'épaisseur de ses
  parois ; une colonie écartée du nuage se lit encore.
- **`etape_36_choix.rs`** : le fichier, entier ; les trois pièces, au tirage de 2026 ; les conditions ; les nombres figés,
  dont la borne et sa chance de se tromper ; les 26 échecs rejoués, et une raideur par pièce. **`etape_36_exemple.rs`** : le
  mode `contact`.
- **`etape_36_page.rs`** : chaque nombre du bloc et son texte, les deux graines qu'il donne, les descriptions des scènes 3, 9
  et 10, les mots trop forts, la 9850 à gauche et l'ordinaire à droite partout, l'attente annoncée contre les durées
  ci-dessus, et la page ouverte par ses liens, sans navigateur.
- **`etape_36_artefact.rs`** : l'essai de la 9850 au plus gros réseau vu (graine 5 025 990) demande moins de 200 Mo ; le
  module a le calcul de l'étape 35, et il est bâti avec `--release`. **`etape_36_modele.rs`** : cette section, et les
  nombres que les précédentes tirent des fichiers de `references/`.

## Les limites

- **Rien ne dit que c'est la plus raide des 24 000** : le tri a pu en manquer une, il a écarté les pièces de plus de 45 000
  nœuds et celles qui échouaient, même une seule fois, de 0 à 9 999, et trois des quatre finalistes n'ont pas été jugées.
- **Elle ne tient pas avec toute graine** : quatre échecs connus, et d'autres sans doute, hors des graines essayées.
- **Les nombres du fichier viennent d'un outil hors du dépôt** ; les tests n'en rejouent que quelques-uns. Hors des tests, les
  930 000 colonies des échecs et les 3 000 raideurs ont été refaites avec le moteur de cette étape, sous Windows et sous
  Linux : les mêmes échecs, un par un, et les mêmes raideurs, au bit près.
- **Une raideur de réseau simulé**, avec les choix du banc : les raideurs d'hyphe, les ponts d'anastomose, des plaques d'une
  couche. La page n'est essayée par aucun test dans un vrai navigateur.

# L'objet déposé, découpé en cases (étape 37, marche 6 de la 3D)

On donne au moteur un objet dessiné ailleurs, dans un fichier STL ; il le change en cases, et la colonie pousse dedans. C'est
un moule de plus (étape 26), donné par la liste de ses cases : le noyau de la colonie, les onze scènes de la page et leurs
empreintes ne changent pas. Le code est `src/objet3d.rs`. Le banc ne prédit pas la résistance d'un vrai matériau.

## Le fichier

Le STL (3D Systems, 1989) décrit une surface par des triangles, en binaire ou en texte ; la description suivie est celle de
M. Burns, *Automated Fabrication*, 1993, section 6.5. Les deux écritures d'un même objet donnent les mêmes cases, si le
texte a assez de chiffres (neuf suffisent). La normale écrite est ignorée : l'ordre des sommets dit le côté du dehors. Le format n'a pas d'unité.

Le fichier vient d'un inconnu : ce qui ne se lit pas est refusé par une erreur, jamais par une panique, et un fichier de plus
de 32 Mo n'est pas lu.

## La découpe

- **La pose** (choix). L'objet est mis à l'échelle : son plus grand côté fait 32 cases. Ses sommets sont arrondis sur une grille de 1 024 pas par
  case ; tout le reste se calcule en entiers, sans arrondi.
- **Une case** (choix) a 512 points d'essai, un tous les huitièmes de case ; elle est prise si 8 au moins sont dans l'objet.
  Une paroi d'un cinquième de case reste donc d'un seul tenant, même penchée (mesuré sur douze orientations), épaissie à une
  case ou deux ; plus mince, elle peut se trouer. En échange, un jour plus étroit qu'une case peut se boucher.
- **Dedans ou dehors.** Une droite part du point ; chaque triangle traversé compte `+1` si elle sort de l'objet, `−1` si elle
  y entre ; le point est dedans si la somme n'est pas nulle. Des pièces qui se recouvrent donnent leur réunion. Un point qui
  tombe pile sur une arête est départagé par l'idée de H. Edelsbrunner et E. P. Mücke (*Simulation of Simplicity*, ACM
  Transactions on Graphics 9(1), 1990) : il est déplacé d'un rien, toujours le même.
- **Un fichier mal fermé** (dérivé). Si chaque arête est parcourue autant de fois dans un sens que dans l'autre, la surface est
  fermée, et trois droites, en `x`, en `y` et en `z`, disent la même chose. Sinon, une droite qui n'entre pas
  autant qu'elle ne sort est passée par un trou : elle ne compte pas, et les autres votent. (Une droite qui passe par deux
  trous peut se tromper sans se voir ; les deux autres sont là pour la contredire.) Un point est sûr si deux droites au moins
  comptent et que toutes celles qui comptent s'accordent ; plus d'un point douteux pour cinq dans l'objet, et le fichier est refusé.
- **D'un seul tenant** (choix). Une colonie part d'une seule spore : seul le plus grand morceau est gardé. Les triangles des
  autres sont ôtés, quand ils se séparent des siens, et il est redécoupé seul, plus gros.

## La colonie

La spore est au cœur de l'objet : une des cases les plus loin du dehors, comptées de face en face. La nourriture est partout la
même, comme dans `colonie-cube` ; le thigmotropisme est celui des moules ; il n'y a pas d'anastomose. Le pas est de 0,6 case, et
la durée de 150 pas (choix) : avec le pas d'une case des moules, la colonie meurt plus souvent près de sa spore, arrêtée contre
une paroi. L'exemple, `scenarios/objets/champignon.stl`, a 624 triangles et 10 340 cases ; avec la graine 1, la colonie en
atteint 89 % en 163 711 filaments (`references/colonie-objet.empreinte`).

## Les mesures

Statut **mesuré**, le 29/12/2026, sur un PC Windows ; aucun test ne les rejoue.

- **De vrais fichiers** : 299 fichiers STL de pièces à imprimer, hors du dépôt, de 4 Ko à 7,8 Mo. 297 se découpent, en 0,8 s
  au plus ; 2 sont refusés parce qu'il n'en reste rien : leurs pièces sont trop minces pour leur étendue. Un seul a des arêtes
  ouvertes. 225 ont plusieurs morceaux, et 28 gardent moins de 100 cases.
- **Des fichiers abîmés exprès** : 20 objets épais, dont on ôte ou retourne des triangles au hasard. À 1 % de triangles, les 20
  se découpent, avec au plus 0,08 % de cases fausses ; à 5 %, 18 sur 20, avec au plus 0,17 % ; à la moitié de triangles
  retournés, les 20 sont refusés.
- **La colonie** : six formes (le champignon, une boule, un cube plein, un anneau, une table et un vase) et 300 graines
  chacune : aucune des 1 800 colonies ne s'est arrêtée près de sa spore ; la moins étendue (le cube plein, graine 47)
  n'atteint que 6 % des cases, et pousse encore ; la médiane de la part atteinte va de 80 à 90 %.

## Ce que les tests vérifient

- **`etape_37_lecture.rs`** : les deux écritures, leurs variantes, chaque refus et la ligne ou le triangle qu'il nomme, un
  fichier coupé à chaque octet, des octets au hasard.
- **`etape_37_decoupe.rs`** : des pavés aux cases connues ; des réunions de tétraèdres contre une règle refaite autrement (des
  volumes signés, sans droite) ; les trois axes ; une surface intérieure ; des parois d'un cinquième de case, penchées ; des sommets posés sur les points
  d'essai ; des trous et des triangles retournés ; une planche de plusieurs pièces ; les cases du champignon.
- **`etape_37_cases.rs`** : le plus grand morceau, la spore, les obstacles, la colonie qui ne sort pas de l'objet et
  l'empreinte du champignon ; puis les deux corrections du calcul ci-dessous, et le partage des programmes de tests.
- **`etape_37_bords.rs`** : les bords de ces règles (une égalité des droites, un doute sur cinq, l'arrondi des sommets, la
  taille maximale). **`etape_37_modele.rs`** : cette section.

## Dans la même étape, sans changer un résultat du calcul

- `MatriceCreuse::depuis_blocs` (`src/creux.rs`) refuse un motif mal rangé, que sa documentation interdisait déjà.
- `matrice_de_raideur` (`src/poutres3d.rs`) calcule la matrice de chaque poutre une fois, et non deux.
- `cargo run --example preuve_par_lots` joue la preuve du dépôt, quatre programmes de tests à la fois.
- La page annonce une attente de 4 à 7 secondes pour « Écraser les deux » (étape 36) : de 3,8 à 6,5 s mesurées.

## Les limites

- **32 cases ne montrent que des formes simples**, et un objet mince et long, un treillis ou une planche de petites pièces s'y
  perdent, au moins en partie.
- **Un fichier mal fermé est deviné** : le vote se trompe parfois, sur peu de cases dans les essais ci-dessus.
- **La forme en cases est un peu plus grosse que l'objet**, d'autant plus qu'il est mince ; ses parties très minces, elle peut
  les perdre.

# L'objet déposé sur la page (étape 38, marche 6 de la 3D)

La page de la colonie a une douzième scène, « Votre objet » : on dépose un fichier STL dans son bloc, ou n'importe où sur la
page, et la colonie pousse dedans. Avant tout dépôt, l'objet est le champignon de l'étape 37, embarqué déjà découpé
(`references/objet-champignon.txt`).

## Le chemin d'un fichier

1. **La page** (`docs/colonie.js`) regarde sa taille, sans le lire : plus de 32 Mo, il est refusé.
2. **Un fil à part** (`docs/decoupe.js`), avec sa propre instance du module, lit le fichier dans le navigateur, le donne au
   moteur quatre octets à la fois et le fait découper (`src/vitrine_objet3d.rs`). Rien ne part ailleurs : ni la page ni le fil
   n'envoient le fichier, et un test cherche dans leur texte de quoi le faire.
3. **La page** reçoit les cases, une rangée de 32 par nombre, et les pose dans son instance : la scène 11 est la colonie de
   `Cases::scenario`. Elle n'existe que si un objet est posé.

Un fil qui n'a pas répondu en 20 secondes est arrêté. Un fichier refusé laisse l'objet d'avant, et la page dit pourquoi en une
phrase. Le nom du fichier s'écrit comme du texte, jamais comme du HTML.

L'empreinte d'une colonie est désormais calculée une fois, au premier de ses huit mots, et gardée jusqu'à ce que la colonie
change : pour un cube plein, la fin de la scène figeait la page plus d'une seconde.

## Les mesures

Statut **mesuré**, le 29/12/2026, dans Edge sans fenêtre sur un PC Windows ; aucun test ne les rejoue.

- **L'attente**, du dépôt à la colonie : de 0,3 à 0,9 s pour cinq objets, du vase au cube plein, dont un vrai
  fichier de 7,8 Mo.
- **Le plus long arrêt de l'image** : 0,22 s, au départ du cube plein, le plus gros objet possible. (Depuis l'étape 40, un
  téléchargement l'arrête jusqu'à 0,6 s.) La découpe se fait dans
  un fil à part, et l'exemple est embarqué déjà découpé.
- **Le pire fichier essayé**, 32 Mo de grands triangles : le fil est arrêté à 20 secondes, sans arrêt
  visible de l'image (5 ms). (Depuis l'étape 40, la page refuse ce fichier avant de le découper.)

## Ce que les tests vérifient

- **`etape_38_pont.rs`** : la scène 11 et l'objet posé, les octets, les codes de refus, les cases reposées, l'empreinte gardée.
- **`etape_38_artefact.rs`** : le vrai module et le vrai fil, sous Node, donnent les nombres et les colonies du moteur natif, sur
  des fichiers au hasard, bons et mauvais.
- **`etape_38_page.rs`** : la page jouée sans navigateur : dépôts, refus, fil trop lent, deux fichiers coup sur coup, fichier
  lâché sur la page. **`etape_38_bords.rs`** : les bords du pont. **`etape_38_modele.rs`** :
  cette section.

## Les limites

- **On ne peut pas encore écraser son objet** (l'étape 39 l'ajoute), ni le tourner avant la découpe.
- **Rien n'est mesuré sur un téléphone**, ni dans Firefox, Safari ou Chrome.

# L'objet écrasé (étape 39, marche 6 de la 3D)

Dans la scène « Votre objet », le bouton « Écraser » met entre deux plaques la
colonie qui a poussé dans l'objet, comme la pièce de l'étape 31 : le moteur rend sa raideur, et la page montre par où passe la
charge. L'essai est celui de l'étape 30, sans
rien y changer. La hauteur est l'axe `z` du fichier ; la boîte de l'objet est serrée sur lui, et les plaques en couvrent la
première et la dernière couche de cases.

## Deux colonies

La colonie de l'étape 37 remplit l'objet, mais l'essai la refuse presque toujours : elle ne se soude pas, et là où elle a
épuisé la nourriture, elle laisse des segments de longueur nulle (63 sur 163 711 à la graine 1 du champignon), que l'essai
refuse. Une seconde colonie pousse donc à sa place quand on appuie sur « Écraser » (`REGLAGES_A_ECRASER`, un choix) : un pas
d'une case au lieu de 0,6, et l'anastomose de `colonie-piece`. Le reste est pareil. Une pointe s'arrête à chaque soudure : cette
colonie atteint moins de cases.

Un objet de moins de trois couches de cases en hauteur est refusé : il n'y aurait rien entre les deux plaques.

## Ce que la page montre

Les poutres d'un objet sont trop nombreuses pour se voir toutes : plus une poutre porte, plus elle est opaque (un choix). Son
effort normal est rapporté à celui que seule une poutre sur cent dépasse ; en bleu, elle est comprimée, en rouge, tirée. La flexion et la
torsion comptent dans le calcul, mais n'entrent ni dans la couleur ni dans l'opacité.

L'essai se fait dans le fil de l'étape 31 (`docs/ecrasement.js`), qui reçoit d'abord les cases de l'objet, rejoue la même
colonie et vérifie son empreinte.

## Les mesures

Statut **mesuré**, le 30/12/2026. Les 100 graines du champignon sont dans `references/objet-ecrase.txt`, et un test en refait
sept, au bit près ; aucun test ne rejoue les autres mesures.

- **Le champignon**, graines 1 à 100 : 98 relient les deux plaques, avec une raideur de 0,18 à 1,8 µN par case (médiane 0,59) ;
  2 s'arrêtent près de leur spore. La colonie atteint 48 % des cases (médiane).
- **Douze formes simples**, 100 graines chacune : 21 colonies sur 1 200 ne relient pas les deux plaques, 6 au plus
  par forme.
- **La forme et la graine** : la raideur médiane de la boule est de 0,54 µN par case, celle du cube plein de même taille, de
  12,0. La graine compte aussi : de 0,30 à 0,93 pour la boule, de 9,1 à 17,1 pour le cube.
- **Sans soudures**, 20 graines par forme : 226 colonies sur 240 sont refusées. Quatorze passent, dont trois de la boule : leur
  raideur médiane est de 0,009 µN par case, contre 0,54 avec les soudures.
- **De vrais fichiers**, les 299 de l'étape 37 : 2 sont refusés par la découpe, 26 sont trop plats. Sur les 271 autres, 5
  graines chacun : 1 203 colonies sur 1 355 relient les deux plaques, 149 non, et 3 sont refusées comme des mécanismes ; aucune
  ne dépasse le plafond du calcul.
- **Dans la page** (Edge sans fenêtre, un PC Windows) : de 0,09 à 4,3 s de calcul et de 20 à 145 Mo de
  mémoire, sur six formes (anneau, table, vase, champignon, boule, cube plein), à la graine 1 et aux graines les plus lourdes
  de la boule et du cube.

## Ce que les tests vérifient

- **`etape_39_moteur.rs`** : les réglages, le choix de la colonie et ses refus, la scène 11, le fichier du champignon.
- **`etape_39_artefact.rs`** : le vrai fil et le vrai module, sous Node : le champignon et douze boîtes percées au hasard, la
  raideur au bit près.
- **`etape_39_page.rs`** : les nombres du bloc tirés du code et du fichier, et la page jouée sans navigateur. **`etape_39_modele.rs`** : cette section.

## Les limites

- **Une raideur de réseau simulé** : ni celle de l'objet, ni celle d'un vrai matériau. Une case vaut 7 µm (étape 15, un choix) : l'objet
  du modèle a au plus 0,224 mm de haut, quelle que soit la taille écrite dans le fichier.
- **Une seule direction**, `z`, et des plaques d'une couche. Un objet sans dessus ni dessous plats (une boule, une
  pointe) n'y touche que par peu de cases.
- **Une seule graine ne dit pas la raideur d'une forme** : pour le champignon, elle va du simple au décuple.
- **Rien n'est mesuré sur un téléphone**, ni dans Firefox, Safari ou Chrome.

# La colonie dans un fichier (étape 40, marche 6 de la 3D)

Dans la scène « Votre objet », le bouton « Télécharger » donne un fichier STL des filaments que montre le dessin, pour l'ouvrir
dans un outil 3D. Rien n'est ajouté au modèle : `src/fichier3d.rs` lit les traits, et n'y change rien.

## Ce que le fichier contient

- **Avant l'écrasement**, les filaments de la colonie montrée, au pas montré, à des détails plus petits qu'un tube près.
- **Après**, le réseau élagué de l'étape 30, ponts compris, à sa place d'avant la descente de la plaque : la colonie sans ses
  bouts qui pendent. Quelques boucles tenues par un seul point y restent (jusqu'à 3,3 % des poutres, dans le vase).
- **Pas l'objet**, ni les couleurs : le STL n'en a pas. Le fichier est dans le repère de celui du visiteur, à la même
  échelle : ouverts ensemble, les deux se superposent. D'un fichier de plusieurs morceaux, seul le plus grand a une colonie. L'exemple de la page, dont le visiteur n'a pas le fichier, est posé à
  l'origine.

## Des traits aux tubes

Un filament du moteur n'a pas d'épaisseur. Chaque suite de traits devient un tube fermé à six côtés, de **0,15 case de rayon** :
un choix, pour que les filaments se voient sans boucher les vides, et non le diamètre d'une hyphe. Le tube suit un coude
jusqu'à 60 degrés ; au-delà, ou si les traits sont trop courts pour que ses anneaux ne se croisent pas, il s'arrête et un
autre repart du même point.

Là où la nourriture s'épuise, le moteur laisse des milliers de traits minuscules. Un point à moins de 0,3 case du dernier
gardé est sauté, sauf s'il est un raccord, où un autre filament commence : celui-là n'est sauté qu'à moins de 0,06 case, pour que la
branche recouvre encore le tube.

Les tubes se recouvrent là où les filaments se touchent : l'objet est leur réunion, comme `lire_stl` et la découpe la lisent. Le
fichier n'est pas une seule surface.

## La place de l'objet, et la borne de la découpe

La découpe rend aussi le coin de sa première case dans le repère du fichier (`Objet::origine`). Et la page
borne son travail : au-delà d'un milliard d'opérations (`TRAVAIL_MAX`, un choix), le fichier est refusé avant d'être découpé. Le plus long des 299 vrais
fichiers de l'étape 37 en demande 112 millions.

## Les mesures

Statut **mesuré**, le 31/12/2026, à la graine 1 ; un test refait les deux fichiers du champignon, au bit près
(`references/colonie-en-stl.txt`) ; aucun test ne rejoue les autres mesures.

| Forme | La colonie qui remplit | Le réseau écrasé |
|---|---|---|
| vase | 11,4 Mo | 6,6 Mo |
| anneau | 13,1 Mo | 4,2 Mo |
| table | 18,0 Mo | 4,9 Mo |
| champignon | 30,8 Mo, 615 064 triangles | 7,2 Mo, 144 812 triangles |
| boule | 55,4 Mo | 12,2 Mo |
| cube plein | 95,1 Mo | 17,4 Mo |

- **D'un seul tenant** : dans ces douze fichiers, les tubes se tiennent tous.
- **Dans la page** (Edge sans fenêtre, un PC Windows) : de 0,05 à 0,6 s, du vase au cube plein ; la mémoire du module ne monte pas.
- **Dans Blender 5.3**, sans fenêtre : les fichiers du champignon et du vase s'ouvrent, à la taille de l'objet, à quelques pour
  cent près. Blender réunit les sommets de même place et ôte les faces écrites deux fois ; il reste de 11 à 27 arêtes par
  fichier qui touchent plus de deux faces.
- **Ce qui déborde** : jusqu'à 1,41 case hors de l'objet. Dans le vase, dont la paroi est mince, 61 % des sommets sont dehors ;
  dans le champignon, 26 %.

## Ce que les tests vérifient

- **`etape_40_fichier.rs`** : les chaînes, les points sautés, des tubes fermés dont aucun côté n'est retourné, le fichier relu
  par `lire_stl`, et ceux du champignon, d'un seul tenant.
- **`etape_40_place.rs`** : la place de l'objet, la borne de la découpe et le pont.
- **`etape_40_page.rs`** : le bloc, et la page jouée sans navigateur : ses fichiers sont ceux du moteur, au bit près.
  **`etape_40_modele.rs`** : cette section.
- **`etape_40_tenue.rs`** (ajouté par le juge) : chaque anneau est un hexagone régulier dans le plan qui coupe le coude ; loin
  de zéro le fichier reste fermé ; les tubes du champignon se coupent vraiment (un point de l'un dans un tronçon de l'autre) ; le
  pont oublie tout après le dernier morceau ; la page ne promet pas l'impression.

## Les limites

- **L'épaisseur est un choix.** Le poids, le volume ou la solidité d'une impression de ce fichier ne disent rien d'un
  mycélium.
- **La colonie déborde de l'objet** : elle remplit des cases, prises dès que l'objet en occupe un petit coin, et un tube posé contre
  leur paroi en sort encore de son rayon.
- **Loin de zéro, ou minuscule** : un STL n'a que des nombres de 32 bits. Pour un objet d'une unité posé à un million de
  l'origine, les tubes sont plus fins que le pas de ces nombres : 97 % des triangles du champignon n'ont plus d'aire. Le
  fichier reste fermé, sans nombre qui n'en est pas un, mais ne montre plus les filaments. Statut **mesuré** par le juge, le
  31/12/2026 ; un test garde le fichier fermé (`etape_40_tenue.rs`).
- **La borne n'est pas un délai** : sous le milliard d'opérations, une découpe dure encore. Un fichier fait exprès de
  204 332 triangles (51 080 aiguilles qui traversent la boîte), juste sous la borne, se découpe en 15 à 18 secondes ici, et en 15 à 25
  secondes dans le module de la page, selon la charge du PC (statut **mesuré** par le juge, le 31/12/2026, un PC Windows, avec Bun ;
  aucun test ne le rejoue). Dans la page, le délai de garde de 20 secondes reste la seule borne en temps : il peut tomber avant la fin
  d'une découpe que la borne a laissée passer.
- **Pas essayé** : imprimer ces fichiers, les ouvrir dans un autre outil que Blender, les télécharger sur un téléphone, ou avec
  Firefox, Safari ou Chrome.
