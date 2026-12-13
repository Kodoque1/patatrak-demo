export const WIDTH = 5;
export const HEIGHT = 12;

// Tile kinds of the 2016 APK (index of the sprite in Map.iniTableau).
// 1 wall: falls, cannot be pushed nor entered sideways.
// 2, 5, 6 fixed blocks. 3, 4 grates: can be pushed, never vanish.
// 7 and above: planks that vanish four at a time in a column.
export const TILES = {
  1: { sprite: "brik_mur", label: "Mur" },
  2: { sprite: "brik_bloc", label: "Bloc fixe" },
  3: { sprite: "brik_grille", label: "Grille" },
  4: { sprite: "brik_alveol", label: "Alvéole" },
  5: { sprite: "brik_metal", label: "Bloc de métal" },
  6: { sprite: "brik_plaque", label: "Plaque" },
  7: { sprite: "brik_b", label: "Planche bleue" },
  8: { sprite: "brik_bclaire", label: "Planche bleu clair" },
  9: { sprite: "brik_violet", label: "Planche violette" },
  10: { sprite: "brik_j", label: "Planche jaune" },
  11: { sprite: "brik_m", label: "Planche marron" },
  12: { sprite: "brik_mauve", label: "Planche mauve" },
  13: { sprite: "brik_o", label: "Planche orange" },
  14: { sprite: "brik_r", label: "Planche rouge" },
  15: { sprite: "brik_rclaire", label: "Planche rouge clair" },
  16: { sprite: "brik_rose", label: "Planche rose" },
  17: { sprite: "brik_v", label: "Planche verte" },
};

export const isPlank = (kind) => kind >= 7;
export const isMovable = (kind) => kind >= 3 && kind !== 5 && kind !== 6;
export const spriteUrl = (kind) => `url(assets/${TILES[kind].sprite}.png)`;
export const emptyGrid = () => Array(WIDTH * HEIGHT).fill(0);

// A grid is 60 base-36 characters, row by row from the top.
export function encode(grid) {
  return grid.map((kind) => kind.toString(36)).join("");
}

export function decode(text) {
  if (typeof text !== "string" || text.length !== WIDTH * HEIGHT) return null;
  const grid = Array.from(text, (char) => parseInt(char, 36));
  return grid.every((kind) => kind === 0 || kind in TILES) ? grid : null;
}

export function toRust(grid) {
  const rows = [];
  for (let row = 0; row < HEIGHT; row++) {
    rows.push(`        [${grid.slice(row * WIDTH, row * WIDTH + WIDTH).join(", ")}],`);
  }
  return `    [\n${rows.join("\n")}\n    ],`;
}

// Planks of one colour only vanish four at a time.
export function colourProblems(grid) {
  const counts = new Map();
  for (const kind of grid) if (isPlank(kind)) counts.set(kind, (counts.get(kind) ?? 0) + 1);
  return [...counts].filter(([, count]) => count % 4).map(([kind, count]) => `${TILES[kind].label.toLowerCase()} : ${count}`);
}
