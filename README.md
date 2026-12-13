# Patatrak — édition web

🎮 [Jouer à la démo en ligne](https://kodoque1.github.io/patatrak-demo/)

Tranche jouable en Rust et WebAssembly, issue de l’APK Android du 1er juillet 2016.
Les trois grilles d’origine couvrent le déplacement latéral, le soulèvement des piles,
la chute, les obstacles fixes et la disparition des séries verticales de quatre.
Le dossier `web/assets` conserve les images et les sons de l’APK.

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
murs, blocs fixes et onze couleurs de planches.

- Clic ou glisser pour poser la pièce choisie, clic droit ou gomme pour effacer.
  Au clavier : flèches pour se déplacer, Entrée pour poser, Suppr pour effacer.
- **Vérifier** lance le solveur Rust : il dit si la grille a une solution et en combien de coups au minimum.
- **Tester** ouvre la grille dans le jeu.
- **Partager et enregistrer** : sauvegarde dans le navigateur, lien `#grille=…` qui ouvre
  directement la grille, code de 60 caractères à importer, et bloc prêt à coller dans `src/levels.rs`
  pour en faire un niveau officiel.

## Vérifier

`cargo test` vérifie avec le solveur que chaque grille officielle a une solution et que l’indice
rejoue bien un chemin optimal.
Le moteur Rust gère les règles et expose l’état du plateau. JavaScript gère les
entrées, l’affichage et le son. Le moteur avance par étapes déterministes et le navigateur
anime les mouvements entre ces étapes. Les autres grilles de l’APK et les règles des briques
spéciales (glace, grille, métal, alvéole, plaque) ne sont pas encore portées : elles demandent
les données de l’APK, absentes du dépôt. Les numéros des couleurs ajoutées (8, 9, 12, 14 à 17)
sont propres à ce port.
