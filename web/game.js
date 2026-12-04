const $ = (id) => document.getElementById(id);
const board = $("board");
const status = $("status");
const pieces = new Map();
const sprites = {
  1: ["brik_mur", "Mur"],
  2: ["brik_bloc", "Bloc fixe"],
  7: ["brik_b", "Planche bleue"],
  10: ["brik_j", "Planche jaune"],
  11: ["brik_m", "Planche marron"],
  13: ["brik_o", "Planche orange"],
};
const sound = new Audio("assets/fliish.MP3");
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, reducedMotion.matches ? 0 : ms));
let game;
let level = 0;
let selected = null;
let generation = 0;
let busy = true;
let muted = true;
let gesture;

function select(id) {
  selected = id;
  for (const [pieceId, node] of pieces) {
    if (node.tagName === "BUTTON") node.setAttribute("aria-pressed", String(id === pieceId));
  }
}

function render(clearing = false) {
  const present = new Set();
  for (let row = 0; row < 12; row++) {
    for (let col = 0; col < 5; col++) {
      const value = game.tile(row, col);
      if (!value) continue;
      const id = value >> 8;
      const kind = value & 255;
      const [sprite, label] = sprites[kind];
      present.add(id);
      let node = pieces.get(id);
      if (!node) {
        node = document.createElement(kind >= 7 ? "button" : "div");
        node.className = kind >= 7 ? "piece" : "obstacle";
        node.style.setProperty("--sprite", `url(assets/${sprite}.png)`);
        if (kind >= 7) {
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
      setTimeout(() => node.remove(), 170);
    } else {
      node.remove();
    }
    pieces.delete(id);
    if (id === selected) select(null);
  }
  $("remaining").textContent = `${game.remaining()} planche${game.remaining() === 1 ? "" : "s"}`;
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
    await pause(event === 2 ? 200 : 80);
  }
  if (run !== generation) return;
  busy = false;
  if (game.remaining() === 0) {
    const final = level === game.level_count() - 1;
    status.textContent = final ? "Les trois niveaux sont terminés." : "Toutes les planches ont disparu.";
    $("result").textContent = final ? "Tranche terminée !" : "Niveau réussi !";
    $("next").textContent = final ? "Rejouer les niveaux" : "Niveau suivant";
    $("win").hidden = false;
    board.inert = true;
    $("next").focus();
  }
}

function start(index) {
  generation++;
  level = index;
  busy = true;
  gesture = undefined;
  select(null);
  pieces.clear();
  board.replaceChildren();
  board.inert = false;
  $("win").hidden = true;
  $("level").textContent = `Niveau ${index + 1} / ${game.level_count()}`;
  for (const [i, button] of Array.from($("levels").children).entries()) {
    button.setAttribute("aria-current", String(i === index));
  }
  status.textContent = "Sélectionne une planche ou fais-la glisser.";
  game.reset(index);
  render();
  settle(generation);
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
  status.textContent = "";
  render();
  await pause(120);
  if (run === generation) await settle(run);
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
document.addEventListener("keydown", (event) => {
  if (!game || !["ArrowLeft", "ArrowRight"].includes(event.key)) return;
  const piece = event.target.closest(".piece");
  if (!piece && !board.contains(document.activeElement) && !document.querySelector(".controls").contains(event.target)) return;
  event.preventDefault();
  if (piece) select(Number(piece.dataset.id));
  move(event.key === "ArrowLeft" ? -1 : 1);
});
$("left").addEventListener("click", () => move(-1));
$("right").addEventListener("click", () => move(1));
$("retry").addEventListener("click", () => { if (game) start(level); });
$("next").addEventListener("click", () => {
  start((level + 1) % game.level_count());
  board.querySelector(".piece")?.focus();
});
$("sound").addEventListener("click", () => {
  muted = !muted;
  if (muted) sound.pause();
  $("sound").textContent = muted ? "Son coupé" : "Son activé";
  $("sound").setAttribute("aria-pressed", String(!muted));
});

try {
  const response = await fetch("patatrak.wasm");
  if (!response.ok) throw new Error(`WebAssembly HTTP ${response.status}`);
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer());
  game = instance.exports;
  for (let index = 0; index < game.level_count(); index++) {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = `Niveau ${index + 1}`;
    button.addEventListener("click", () => start(index));
    $("levels").append(button);
  }
  start(0);
} catch (error) {
  status.textContent = "Impossible de charger le moteur du jeu.";
  console.error(error);
}
