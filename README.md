# Patatrak — édition web

🎮 [Jouer à la démo en ligne](https://kodoque1.github.io/patatrak-demo/)

Port en Rust et WebAssembly de l’APK Android du 1er juillet 2016.
Les grilles et les règles viennent du code de l’APK (`Map.iniTableau`, `Map.majBrik`,
`Map.testCotes`, `Map.BrikInQuatre`). Le dossier `web/assets` conserve les images et les sons de l’APK.

## Règles et pièces

- Une planche ou une grille se pousse d’une case à gauche ou à droite. Si la case visée est occupée,
  la pile qui s’y trouve monte d’une case, à condition d’avoir un vide au-dessus avant un bloc fixe.
- Tout tombe sauf les blocs fixes (bloc, métal, plaque). Un mur tombe et se soulève, mais ne se
  pousse pas et on ne peut pas entrer dans sa case.
- Quatre planches de même couleur empilées disparaissent. Les grilles et alvéoles ne disparaissent jamais.
- Le niveau est gagné quand il ne reste plus de planche.

## Niveaux

L’APK contient 100 grilles, mais les 19 dernières sont des copies de la première : il en reste 81.
Huit ne peuvent pas être gagnées avec ces règles et sont retirées du parcours, ce qui laisse
73 niveaux. Les APK 21, 22, 35, 70, 71 et 72 ont une couleur dont le nombre de planches n’est pas
un multiple de quatre. Pour les APK 45 et 51, le solveur a exploré toutes les positions sans trouver de
victoire. Ces huit grilles restent ouvrables dans l’éditeur, pour être corrigées.

`src/solutions.rs` garde une solution trouvée hors ligne pour chaque niveau où le solveur en a trouvé une.
L’indice s’en sert quand la recherche en direct est trop longue. Pour les niveaux sans solution connue,
un bouton Passer débloque la suite. L’APK fonctionne en temps réel, donc certaines grilles comptent
peut-être sur un geste pendant une chute, ce que ce port au tour par tour ne reproduit pas.

## Jouer localement

Avec Rust stable et Python 3, depuis la racine du dépôt :

```sh
rustup target add wasm32-unknown-unknown
./build-web.sh
python3 -m http.server 3000 --directory dist
```

Ouvrir http://localhost:3000. Faire glisser une planche ou la sélectionner puis utiliser
les flèches du clavier ou les boutons. Le bouton Son active le bruit original de disparition,
le bouton Musique lance la musique de l’APK. Chaque niveau terminé débloque le suivant
(progression gardée dans le navigateur) et le bouton Indice montre le prochain coup optimal.

## Éditeur de niveaux

L’onglet Éditeur permet de dessiner une grille de 5 × 12 avec toutes les pièces connues du moteur :
murs, blocs fixes, grilles et onze couleurs de planches. « Partir de… » charge n’importe laquelle
des 81 grilles de l’APK.

- Clic ou glisser pour poser la pièce choisie, clic droit ou gomme pour effacer.
  Au clavier : flèches pour se déplacer, Entrée pour poser, Suppr pour effacer.
- **Vérifier** lance le solveur Rust : il dit si la grille a une solution, et en combien de coups
  au minimum quand la grille est assez petite pour le prouver.
- **Tester** ouvre la grille dans le jeu.
- **Partager et enregistrer** : sauvegarde dans le navigateur, lien `#grille=…` qui ouvre
  directement la grille, code de 60 caractères à importer, et bloc prêt à coller dans `src/levels.rs`.
  Pour en faire un niveau du parcours, ajouter aussi son index dans `PLAYABLE` et une entrée
  dans `SOLUTIONS` (vide ou trouvée avec la commande ci-dessous) de `src/solutions.rs`.

## Vérifier

`cargo test` rejoue chaque solution enregistrée jusqu’à la victoire, vérifie que les grilles retirées
sont bien impossibles, et que les indices mènent à la victoire.
Pour chercher de nouvelles solutions hors ligne (L : index des grilles dans `LEVELS`, à partir de 0 ;
W : poids de l’heuristique ; B : nombre maximal de positions) :

```sh
W=10 B=8000000 L=9,10 cargo test --release export -- --ignored --nocapture
```

Le moteur Rust gère les règles et expose l’état du plateau. JavaScript gère les
entrées, l’affichage et le son. Le moteur avance par étapes déterministes et le navigateur
anime les mouvements entre ces étapes.
