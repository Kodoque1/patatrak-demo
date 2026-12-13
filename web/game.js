import { HEIGHT, WIDTH, TILES, decode, isMovable, spriteUrl } from "./tiles.js";
import { createEditor } from "./editor.js";

const $ = (id) => document.getElementById(id);
const board = $("board");
const status = $("status");
const pieces = new Map();
const sound = new Audio("assets/fliish.MP3");
const music = new Audio("assets/intouchable.mp3");
music.loop = true;
music.volume = 0.45;
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, reducedMotion.matches ? 0 : ms));
const PROGRESS_KEY = "patatrak.debloques";
let game;
let editor;
// { kind: "level", index } or { kind: "custom", grid, best }
let current = { kind: "level", index: 0 };
let selected = null;
let generation = 0;
let busy = true;
let muted = true;
let moves = 0;
let best = 0;
let bestExact = true;
let gesture;

function storedNumber(key, fallback) {
  try {
    const value = Number(localStorage.getItem(key));
    return Number.isInteger(value) && value > 0 ? value : fallback;
  } catch {
    return fallback;
  }
}

let unlocked = storedNumber(PROGRESS_KEY, 1);

function unlock(count) {
  unlocked = Math.min(Math.max(unlocked, count), game.level_count());
  try { localStorage.setItem(PROGRESS_KEY, String(unlocked)); } catch {}
  renderLevels();
}

function renderLevels() {
  const nav = $("levels");
  nav.replaceChildren();
  for (let index = 0; index < game.level_count(); index++) {
    const button = document.createElement("button");
    button.type = "button";
    const open = index < unlocked;
    button.disabled = !open;
    button.setAttribute("aria-current", String(current.kind === "level" && current.index === index));
    if (open) {
      button.textContent = String(index + 1);
      button.setAttribute("aria-label", `Niveau ${index + 1}`);
      button.addEventListener("click", () => { showView("play"); start(index); });
    } else {
      const lock = document.createElement("img");
      lock.src = "assets/cadena.png";
      lock.alt = `Niveau ${index + 1} verrouillé`;
      button.append(lock);
      button.title = "Termine le niveau précédent pour le débloquer";
    }
    nav.append(button);
  }
  $("levels-count").textContent = `${Math.min(unlocked, game.level_count())} / ${game.level_count()} débloqués`;
}

function select(id) {
  selected = id;
  for (const [pieceId, node] of pieces) {
    if (node.tagName === "BUTTON") node.setAttribute("aria-pressed", String(id === pieceId));
  }
}

function render(clearing = false) {
  const present = new Set();
  for (let row = 0; row < HEIGHT; row++) {
    for (let col = 0; col < WIDTH; col++) {
      const value = game.tile(row, col);
      if (!value) continue;
      const id = value >> 8;
      const kind = value & 255;
      const { label } = TILES[kind];
      present.add(id);
      let node = pieces.get(id);
      if (!node) {
        node = document.createElement(isMovable(kind) ? "button" : "div");
        node.className = isMovable(kind) ? "piece" : "obstacle";
        node.style.setProperty("--sprite", spriteUrl(kind));
        if (isMovable(kind)) {
          node.type = "button";
          node.dataset.id = id;
          node.setAttribute("aria-pressed", "false");
        }
        board.append(node);
        pieces.set(id, node);
      }
      node.style.setProperty("--x", `${col * 100}%`);
      node.style.setProperty("--y", `${row * 100}%`);
      node.setAttribute("aria-label", `${label}, ligne ${row + 1}, colonne ${col + 1}`);
      node.dataset.row = row;
      node.dataset.col = col;
    }
  }

  for (const [id, node] of pieces) {
    if (present.has(id)) continue;
    if (clearing && !reducedMotion.matches) {
      node.classList.add("cleared");
      node.disabled = true;
      setTimeout(() => node.remove(), 260);
    } else {
      node.remove();
    }
    pieces.delete(id);
    if (id === selected) select(null);
  }
  const left = game.remaining();
  $("remaining").textContent = `${left} planche${left === 1 ? "" : "s"}`;
  $("moves").textContent = `${moves} coup${moves === 1 ? "" : "s"}`;
}

function win() {
  const plural = (n) => `${n} coup${n === 1 ? "" : "s"}`;
  let score = `${plural(moves)}.`;
  if (best > 0 && bestExact) score = `${plural(moves)}, le minimum est ${best}.${moves === best ? " Parfait !" : ""}`;
  else if (best > 0) score = `${plural(moves)}, la solution de référence en fait ${best}.${moves < best ? " Mieux que la référence !" : ""}`;
  $("score").textContent = score;
  if (current.kind === "custom") {
    $("result").textContent = "Grille réussie !";
    $("next").textContent = "Retour à l’éditeur";
    status.textContent = "Ta grille est faisable.";
  } else {
    const final = current.index === game.level_count() - 1;
    unlock(current.index + 2);
    $("result").textContent = final ? "Tous les niveaux sont terminés !" : "Niveau réussi !";
    $("next").textContent = final ? "Revenir au niveau 1" : "Niveau suivant";
    status.textContent = final ? "Bravo, tu as fini Patatrak." : "Le niveau suivant est débloqué.";
  }
  $("win").hidden = false;
  board.inert = true;
  $("next").focus();
}

async function settle(run) {
  while (run === generation) {
    const event = game.advance();
    if (!event) break;
    render(event === 2);
    if (event === 2 && !muted) {
      sound.currentTime = 0;
      sound.play().catch(() => {});
    }
    await pause(event === 2 ? 260 : 80);
  }
  if (run !== generation) return;
  busy = false;
  if (game.remaining() === 0) win();
}

function begin(label) {
  generation++;
  busy = true;
  moves = 0;
  gesture = undefined;
  select(null);
  pieces.clear();
  board.replaceChildren();
  board.inert = false;
  $("win").hidden = true;
  $("level").textContent = label;
  status.textContent = "Sélectionne une planche ou fais-la glisser.";
}

function start(index) {
  if (index >= unlocked) index = unlocked - 1;
  current = { kind: "level", index };
  renderLevels();
  begin(`Niveau ${index + 1} / ${game.level_count()}`);
  game.reset(index);
  best = Math.max(game.reference(index), 0);
  bestExact = game.exact();
  $("skip").hidden = game.verified(index) || index >= game.level_count() - 1;
  render();
  settle(generation);
}

export function startCustom(grid, knownBest) {
  current = { kind: "custom", grid };
  renderLevels();
  begin("Grille personnalisée");
  grid.forEach((kind, i) => game.set_custom(Math.floor(i / WIDTH), i % WIDTH, kind));
  game.reset_custom();
  best = knownBest ?? Math.max(game.solve(), 0);
  bestExact = knownBest === undefined ? game.exact() : false;
  $("skip").hidden = true;
  render();
  settle(generation);
}

function restart() {
  if (current.kind === "custom") startCustom(current.grid, best);
  else start(current.index);
}

async function move(direction) {
  if (busy || !$("win").hidden) return;
  const node = pieces.get(selected);
  if (!node) {
    status.textContent = "Sélectionne d’abord une planche.";
    return;
  }
  if (!game.move_tile(Number(node.dataset.row), Number(node.dataset.col), direction)) {
    status.textContent = "La planche ne peut pas passer de ce côté.";
    return;
  }

  const run = generation;
  busy = true;
  moves++;
  status.textContent = "";
  render();
  await pause(120);
  if (run === generation) await settle(run);
}

function giveHint() {
  if (busy || !$("win").hidden) return;
  const length = game.solve();
  if (length === -1) {
    status.textContent = "Plus aucune solution d’ici : recommence le niveau.";
    return;
  }
  if (length < 1) {
    status.textContent = current.kind === "level" && !$("skip").hidden
      ? "Grille trop complexe pour un indice. Tu peux passer ce niveau."
      : "Grille trop complexe pour un indice.";
    return;
  }
  const code = game.hint();
  const row = code >> 4;
  const col = (code >> 1) & 7;
  const node = [...pieces.values()].find((piece) => piece.dataset.id && Number(piece.dataset.row) === row && Number(piece.dataset.col) === col);
  if (!node) return;
  select(Number(node.dataset.id));
  node.focus();
  node.classList.remove("hinted", "hint-left", "hint-right");
  void node.offsetWidth;
  node.classList.add("hinted", code & 1 ? "hint-right" : "hint-left");
  const left = `${length} coup${length === 1 ? "" : "s"}`;
  status.textContent = `Indice : pousse cette planche vers la ${code & 1 ? "droite" : "gauche"}. ${game.exact() ? `Encore ${left} au mieux.` : `Une solution en ${left} reste possible.`}`;
}

export function showView(view) {
  const play = view === "play";
  $("play").hidden = !play;
  $("editor").hidden = play;
  $("levels-box").hidden = !play;
  $("tab-play").setAttribute("aria-selected", String(play));
  $("tab-editor").setAttribute("aria-selected", String(!play));
  if (!play) {
    generation++;
    editor.show();
  }
}

board.addEventListener("click", (event) => {
  const node = event.target.closest(".piece");
  if (node && !busy) select(Number(node.dataset.id));
});
board.addEventListener("pointerdown", (event) => {
  const node = event.target.closest(".piece");
  if (!node || busy || !event.isPrimary || event.button !== 0) return;
  gesture = { id: Number(node.dataset.id), x: event.clientX, pointer: event.pointerId };
  node.setPointerCapture(event.pointerId);
});
board.addEventListener("pointercancel", () => { gesture = undefined; });
board.addEventListener("pointerup", (event) => {
  if (!gesture || gesture.pointer !== event.pointerId) return;
  const delta = event.clientX - gesture.x;
  select(gesture.id);
  gesture = undefined;
  if (Math.abs(delta) >= 16) move(Math.sign(delta));
});
board.addEventListener("animationend", (event) => event.target.classList.remove("hinted", "hint-left", "hint-right"));
document.addEventListener("keydown", (event) => {
  if (!game || $("play").hidden || !["ArrowLeft", "ArrowRight"].includes(event.key)) return;
  const piece = event.target.closest(".piece");
  if (!piece && !board.contains(document.activeElement) && !document.querySelector("#play .controls").contains(event.target)) return;
  event.preventDefault();
  if (piece) select(Number(piece.dataset.id));
  move(event.key === "ArrowLeft" ? -1 : 1);
});
$("left").addEventListener("click", () => move(-1));
$("right").addEventListener("click", () => move(1));
$("hint").addEventListener("click", giveHint);
$("skip").addEventListener("click", () => {
  if (current.kind !== "level") return;
  unlock(current.index + 2);
  start(current.index + 1);
});
$("retry").addEventListener("click", () => { if (game) restart(); });
$("replay").addEventListener("click", restart);
$("next").addEventListener("click", () => {
  if (current.kind === "custom") {
    showView("editor");
    return;
  }
  start((current.index + 1) % game.level_count());
  board.querySelector(".piece")?.focus();
});
$("sound").addEventListener("click", () => {
  muted = !muted;
  if (muted) sound.pause();
  $("sound").setAttribute("aria-pressed", String(!muted));
});
$("music").addEventListener("click", () => {
  const on = music.paused;
  if (on) music.play().catch(() => {});
  else music.pause();
  $("music").setAttribute("aria-pressed", String(on));
});
$("tab-play").addEventListener("click", () => {
  if (!game || !$("play").hidden) return;
  showView("play");
  restart();
});
$("tab-editor").addEventListener("click", () => { if (game) showView("editor"); });

try {
  const response = await fetch("patatrak.wasm");
  if (!response.ok) throw new Error(`WebAssembly HTTP ${response.status}`);
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer());
  game = instance.exports;
  unlocked = Math.min(unlocked, game.level_count());
  editor = createEditor({
    game,
    onTest(grid, length) {
      showView("play");
      startCustom(grid, length);
    },
  });
  const shared = location.hash.startsWith("#grille=") ? decode(location.hash.slice(8)) : null;
  if (shared) {
    editor.load(shared);
    startCustom(shared);
    status.textContent = "Grille partagée : bonne chance !";
  } else {
    start(unlocked - 1);
  }
} catch (error) {
  status.textContent = "Impossible de charger le moteur du jeu.";
  console.error(error);
}
