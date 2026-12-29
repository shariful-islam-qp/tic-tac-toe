import { chooseMove, emptyBoard, findWin, isFull, other } from './game.js';

const HUMAN = 'X';
const COMPUTER = 'O';
const STORAGE_KEY = 'tictactoe';
const COMPUTER_DELAY_MS = 450;

const $ = (id) => document.getElementById(id);
const newScores = () => ({ X: 0, O: 0, draw: 0 });

const settings = loadSettings();
let board = emptyBoard();
let starter = 'X';
let turn = starter;
let over = false;
let computerTimer = null;

// ---------- Saved settings ----------

function loadSettings() {
  const defaults = {
    mode: 'computer',
    difficulty: 'medium',
    scores: { computer: newScores(), friend: newScores() },
  };
  try {
    return { ...defaults, ...JSON.parse(localStorage.getItem(STORAGE_KEY)) };
  } catch {
    return defaults; // storage blocked or corrupted
  }
}

function saveSettings() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // Storage can be unavailable in private browsing; the game still works.
  }
}

// ---------- Game flow ----------

const vsComputer = () => settings.mode === 'computer';
const computersTurn = () => vsComputer() && turn === COMPUTER && !over;

function startRound(firstPlayer) {
  clearTimeout(computerTimer);
  starter = firstPlayer;
  turn = firstPlayer;
  board = emptyBoard();
  over = false;
  render();
  queueComputerMove();
}

function play(index) {
  if (over || board[index]) return;
  board[index] = turn;

  const win = findWin(board);
  if (win || isFull(board)) {
    over = true;
    settings.scores[settings.mode][win ? win.player : 'draw'] += 1;
    saveSettings();
    navigator.vibrate?.(win ? [40, 40, 80] : 40);
  } else {
    turn = other(turn);
    navigator.vibrate?.(12);
  }
  render(win);
  queueComputerMove();
}

function queueComputerMove() {
  if (!computersTurn()) return;
  computerTimer = setTimeout(
    () => play(chooseMove(board, COMPUTER, settings.difficulty)),
    COMPUTER_DELAY_MS,
  );
}

// ---------- Rendering ----------

const MARKS = {
  X: '<svg viewBox="0 0 100 100" class="mark x" aria-hidden="true"><path pathLength="1" d="M24 24 76 76"/><path pathLength="1" d="M76 24 24 76"/></svg>',
  O: '<svg viewBox="0 0 100 100" class="mark o" aria-hidden="true"><circle pathLength="1" cx="50" cy="50" r="28"/></svg>',
};

const cells = Array.from({ length: 9 }, (_, index) => {
  const cell = document.createElement('button');
  cell.type = 'button';
  cell.className = 'cell';
  cell.addEventListener('click', () => {
    if (!computersTurn()) play(index);
  });
  $('board').append(cell);
  return cell;
});

function statusText(win) {
  if (win) {
    if (!vsComputer()) return `${win.player} wins!`;
    return win.player === HUMAN ? 'You win!' : 'Computer wins!';
  }
  if (over) return "It's a draw!";
  if (!vsComputer()) return `${turn}'s turn`;
  return turn === HUMAN ? 'Your turn' : 'Computer is thinking…';
}

function render(win = findWin(board)) {
  cells.forEach((cell, i) => {
    const mark = board[i];
    // Only touch changed cells so existing marks don't replay their animation.
    if ((cell.dataset.mark ?? '') !== (mark ?? '')) {
      cell.innerHTML = mark ? MARKS[mark] : '';
      cell.dataset.mark = mark ?? '';
    }
    cell.classList.toggle('win', Boolean(win?.line.includes(i)));
    cell.setAttribute(
      'aria-label',
      `Row ${Math.floor(i / 3) + 1}, column ${(i % 3) + 1}, ${mark ?? 'empty'}`,
    );
    cell.setAttribute('aria-disabled', String(Boolean(mark) || over));
  });

  $('board').classList.toggle('over', over);
  $('status').textContent = statusText(win);
  $('status').dataset.player = win ? win.player : over ? '' : turn;

  const scores = settings.scores[settings.mode];
  $('score-x').textContent = scores.X;
  $('score-o').textContent = scores.O;
  $('score-draw').textContent = scores.draw;
  $('label-x').textContent = vsComputer() ? 'You (X)' : 'Player X';
  $('label-o').textContent = vsComputer() ? 'Computer (O)' : 'Player O';

  $('difficulty').hidden = !vsComputer();
  $('new-round').textContent = over ? 'Play again' : 'Restart round';
  for (const name of ['mode', 'difficulty']) {
    document.querySelector(
      `input[name="${name}"][value="${settings[name]}"]`,
    ).checked = true;
  }
}

// ---------- Controls ----------

for (const name of ['mode', 'difficulty']) {
  $(name).addEventListener('change', (event) => {
    settings[name] = event.target.value;
    saveSettings();
    startRound('X');
  });
}

$('new-round').addEventListener('click', () => {
  // Alternate who goes first after a finished round, to keep things fair.
  startRound(over ? other(starter) : starter);
});

$('reset-scores').addEventListener('click', () => {
  settings.scores[settings.mode] = newScores();
  saveSettings();
  render();
});

// ---------- Install and offline support ----------

const installed =
  matchMedia('(display-mode: standalone)').matches || navigator.standalone;
const isIos =
  /iphone|ipad|ipod/i.test(navigator.userAgent) ||
  (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);

let installPrompt = null;

// Chrome, Edge and Samsung Internet let us show our own install button.
window.addEventListener('beforeinstallprompt', (event) => {
  event.preventDefault();
  installPrompt = event;
  $('install').hidden = false;
});

$('install').addEventListener('click', async () => {
  $('install').hidden = true;
  await installPrompt?.prompt();
  installPrompt = null;
});

window.addEventListener('appinstalled', () => {
  $('install').hidden = true;
});

// iOS has no install prompt, so explain the manual steps instead.
$('ios-hint').hidden = !isIos || Boolean(installed);

if ('serviceWorker' in navigator) {
  navigator.serviceWorker
    .register('./sw.js')
    .catch((error) => console.error('Offline support unavailable:', error));
}

startRound('X');
