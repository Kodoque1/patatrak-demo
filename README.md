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
les flèches du clavier ou les boutons. Le bouton Son active le bruit original de disparition.

## Vérifier

`cargo test` recherche un chemin gagnant sur chacune des trois grilles.
Le moteur Rust gère les règles et expose l’état du plateau. JavaScript gère les
entrées, l’affichage et le son. Le moteur avance par étapes déterministes et le navigateur
anime les mouvements entre ces étapes. Les transitions exactes et le système de déblocage
de la version Android restent hors de cette tranche.
