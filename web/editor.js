import { HEIGHT, WIDTH, TILES, colourProblems, decode, emptyGrid, encode, isPlank, spriteUrl, toRust } from "./tiles.js";

const $ = (id) => document.getElementById(id);
const SAVE_KEY = "patatrak.niveaux";
const DRAFT_KEY = "patatrak.brouillon";

function readStore(key, fallback) {
  try {
    return JSON.parse(localStorage.getItem(key)) ?? fallback;
  } catch {
    return fallback;
  }
}

function writeStore(key, value) {
  try { localStorage.setItem(key, JSON.stringify(value)); } catch {}
}

async function copy(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

export function createEditor({ game, onTest }) {
  const gridNode = $("grid");
  const status = $("editor-status");
  const cells = [];
  let grid = decode(readStore(DRAFT_KEY, "")) ?? emptyGrid();
  let brush = 7;
  let painting = null;
  // Result of the last check, kept until the grid changes.
  let checked = null;

  function say(text) {
    status.textContent = text;
  }

  function officialGrid(index) {
    game.reset_apk(index);
    const result = [];
    for (let row = 0; row < HEIGHT; row++) {
      for (let col = 0; col < WIDTH; col++) result.push(game.tile(row, col) & 255);
    }
    return result;
  }

  // Palette: an eraser, then every tile the engine knows.
  const palette = $("palette");
  for (const kind of [0, ...Object.keys(TILES).map(Number)]) {
    const button = document.createElement("button");
    button.type = "button";
    button.role = "radio";
    button.dataset.kind = kind;
    button.title = kind ? TILES[kind].label : "Gomme";
    button.setAttribute("aria-label", button.title);
    if (kind) button.style.setProperty("--sprite", spriteUrl(kind));
    else button.textContent = "⌫";
    button.addEventListener("click", () => setBrush(kind));
    palette.append(button);
  }

  function setBrush(kind) {
    brush = kind;
    for (const button of palette.children) {
      button.setAttribute("aria-checked", String(Number(button.dataset.kind) === kind));
    }
  }

  for (let i = 0; i < WIDTH * HEIGHT; i++) {
    const cell = document.createElement("button");
    cell.type = "button";
    cell.className = "cell";
    cell.dataset.index = i;
    cell.tabIndex = i ? -1 : 0;
    cell.addEventListener("focus", () => {
      for (const other of cells) other.tabIndex = other === cell ? 0 : -1;
    });
    gridNode.append(cell);
    cells.push(cell);
  }

  function drawCell(i) {
    const kind = grid[i];
    const cell = cells[i];
    const row = Math.floor(i / WIDTH) + 1;
    const col = (i % WIDTH) + 1;
    cell.style.setProperty("--sprite", kind ? spriteUrl(kind) : "none");
    cell.setAttribute("aria-label", `${kind ? TILES[kind].label : "Vide"}, ligne ${row}, colonne ${col}`);
  }

  function changed() {
    checked = null;
    writeStore(DRAFT_KEY, encode(grid));
    const planks = grid.filter(isPlank).length;
    $("editor-count").textContent = `${planks} planche${planks === 1 ? "" : "s"}`;
    $("code").value = encode(grid);
  }

  function paint(i, kind) {
    if (grid[i] === kind) return;
    grid[i] = kind;
    drawCell(i);
    changed();
  }

  function load(next) {
    grid = [...next];
    cells.forEach((_, i) => drawCell(i));
    changed();
  }

  gridNode.addEventListener("contextmenu", (event) => event.preventDefault());
  gridNode.addEventListener("pointerdown", (event) => {
    const cell = event.target.closest(".cell");
    if (!cell) return;
    event.preventDefault();
    const index = Number(cell.dataset.index);
    // Clicking a cell that already holds the brush clears it.
    const kind = event.button === 2 ? 0 : grid[index] === brush ? 0 : brush;
    painting = { kind, pointer: event.pointerId };
    gridNode.setPointerCapture(event.pointerId);
    paint(index, kind);
  });
  gridNode.addEventListener("pointermove", (event) => {
    if (!painting || painting.pointer !== event.pointerId) return;
    const cell = document.elementFromPoint(event.clientX, event.clientY)?.closest(".cell");
    if (cell && gridNode.contains(cell)) paint(Number(cell.dataset.index), painting.kind);
  });
  const stop = () => { painting = null; };
  gridNode.addEventListener("pointerup", stop);
  gridNode.addEventListener("pointercancel", stop);
  gridNode.addEventListener("keydown", (event) => {
    const cell = event.target.closest(".cell");
    if (!cell) return;
    const index = Number(cell.dataset.index);
    const moves = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -WIDTH, ArrowDown: WIDTH };
    if (event.key in moves) {
      const target = index + moves[event.key];
      const sameRow = Math.abs(moves[event.key]) !== 1 || Math.floor(target / WIDTH) === Math.floor(index / WIDTH);
      if (target >= 0 && target < cells.length && sameRow) cells[target].focus();
      event.preventDefault();
    } else if (event.key === "Delete" || event.key === "Backspace") {
      paint(index, 0);
      event.preventDefault();
    } else if (event.key === "Enter" || event.key === " ") {
      paint(index, grid[index] === brush ? 0 : brush);
      event.preventDefault();
    }
  });

  function check() {
    if (!grid.some(isPlank)) {
      say("Pose au moins quatre planches de la même couleur.");
      return null;
    }
    const problems = colourProblems(grid);
    if (problems.length) {
      say(`Chaque couleur doit compter un multiple de quatre planches (${problems.join(", ")}).`);
      return null;
    }
    if (checked !== null) return checked;
    grid.forEach((kind, i) => game.set_custom(Math.floor(i / WIDTH), i % WIDTH, kind));
    game.reset_custom();
    const length = game.solve();
    if (length === -1) say("Cette grille n’a pas de solution.");
    else if (length === -2) say("Grille trop complexe pour le solveur : elle reste jouable, sans garantie.");
    else if (length === 0) say("Les planches disparaissent toutes seules : il n’y a rien à jouer.");
    else if (game.exact()) say(`Grille faisable en ${length} coup${length === 1 ? "" : "s"} au minimum.`);
    else say(`Grille faisable, par exemple en ${length} coups.`);
    checked = length;
    return length;
  }

  $("check").addEventListener("click", check);
  $("test").addEventListener("click", () => {
    const length = check();
    if (length === null || length === -1 || length === 0) return;
    onTest([...grid], length > 0 ? length : 0);
  });
  $("clear").addEventListener("click", () => {
    load(emptyGrid());
    say("Grille vidée.");
  });

  const base = $("editor-base");
  const playable = new Map();
  for (let level = 0; level < game.level_count(); level++) playable.set(game.apk_number(level) - 1, level);
  for (let index = 0; index < game.apk_count(); index++) {
    const label = playable.has(index)
      ? `Niveau ${playable.get(index) + 1} (APK ${index + 1})`
      : `APK ${index + 1}, impossible en l’état`;
    base.add(new Option(label, `level:${index}`));
  }
  base.add(new Option("Grille vide avec sol", "floor"));
  base.addEventListener("change", () => {
    const value = base.value;
    base.value = "";
    if (value.startsWith("level:")) load(officialGrid(Number(value.slice(6))));
    else if (value === "floor") load([...Array(WIDTH * (HEIGHT - 1)).fill(0), ...Array(WIDTH).fill(2)]);
    say("Grille chargée. Modifie-la librement.");
  });

  function renderSaved() {
    const list = $("saved");
    list.replaceChildren();
    const saved = readStore(SAVE_KEY, []);
    if (!saved.length) {
      const empty = document.createElement("li");
      empty.className = "empty";
      empty.textContent = "Aucun niveau enregistré.";
      list.append(empty);
    }
    saved.forEach(({ name, code }, index) => {
      const item = document.createElement("li");
      const label = document.createElement("span");
      label.textContent = name;
      const open = document.createElement("button");
      open.type = "button";
      open.textContent = "Ouvrir";
      open.addEventListener("click", () => {
        const next = decode(code);
        if (next) load(next);
        $("save-name").value = name;
        say(`« ${name} » ouvert.`);
      });
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "Supprimer";
      remove.addEventListener("click", () => {
        const all = readStore(SAVE_KEY, []);
        all.splice(index, 1);
        writeStore(SAVE_KEY, all);
        renderSaved();
        say(`« ${name} » supprimé.`);
      });
      item.append(label, open, remove);
      list.append(item);
    });
  }

  $("save").addEventListener("click", () => {
    const name = $("save-name").value.trim() || `Niveau perso ${readStore(SAVE_KEY, []).length + 1}`;
    const all = readStore(SAVE_KEY, []).filter((entry) => entry.name !== name);
    all.push({ name, code: encode(grid) });
    writeStore(SAVE_KEY, all);
    $("save-name").value = name;
    renderSaved();
    say(`« ${name} » enregistré dans ce navigateur.`);
  });
  $("link").addEventListener("click", async () => {
    const url = `${location.origin}${location.pathname}#grille=${encode(grid)}`;
    say(await copy(url) ? "Lien copié : il ouvre directement la grille." : url);
  });
  $("rust").addEventListener("click", async () => {
    const text = toRust(grid);
    say(await copy(text) ? "Bloc copié : colle-le dans LEVELS de src/levels.rs." : text);
  });
  $("import").addEventListener("click", () => {
    const next = decode($("code").value.trim());
    if (!next) {
      say("Code invalide : il faut 60 caractères produits par l’éditeur.");
      return;
    }
    load(next);
    say("Grille importée.");
  });

  setBrush(brush);
  load(grid);
  renderSaved();

  return {
    load,
    show() {
      gridNode.querySelector('.cell[tabindex="0"]').focus({ preventScroll: true });
    },
  };
}
