// Pure game rules and computer player. No DOM access, so it can be unit tested.

export const LINES = [
  [0, 1, 2], [3, 4, 5], [6, 7, 8],
  [0, 3, 6], [1, 4, 7], [2, 5, 8],
  [0, 4, 8], [2, 4, 6],
];

export const emptyBoard = () => Array(9).fill(null);

export const other = (player) => (player === 'X' ? 'O' : 'X');

export const freeCells = (board) =>
  board.flatMap((cell, i) => (cell ? [] : [i]));

/** Returns { player, line } when someone has won, otherwise null. */
export function findWin(board) {
  for (const line of LINES) {
    const [a, b, c] = line;
    if (board[a] && board[a] === board[b] && board[a] === board[c]) {
      return { player: board[a], line };
    }
  }
  return null;
}

export const isFull = (board) => board.every(Boolean);

function place(board, index, player) {
  const next = board.slice();
  next[index] = player;
  return next;
}

const scoreCache = new Map();

/** Best achievable score for `player`, who is about to move. Faster wins score higher. */
function score(board, player) {
  const key = player + board.map((c) => c ?? '-').join('');
  const cached = scoreCache.get(key);
  if (cached !== undefined) return cached;

  const free = freeCells(board);
  let result;
  if (findWin(board)) {
    result = -(free.length + 1); // the opponent just completed a line
  } else if (free.length === 0) {
    result = 0;
  } else {
    result = Math.max(
      ...free.map((i) => -score(place(board, i, player), other(player))),
    );
  }
  scoreCache.set(key, result);
  return result;
}

/** All moves that are equally optimal for `player`. */
export function bestMoves(board, player) {
  const rated = freeCells(board).map((index) => ({
    index,
    value: -score(place(board, index, player), other(player)),
  }));
  const top = Math.max(...rated.map((m) => m.value));
  return rated.filter((m) => m.value === top).map((m) => m.index);
}

// Chance that the computer plays the optimal move instead of a random one.
const SKILL = { easy: 0.1, medium: 0.65, hard: 1 };

export function chooseMove(board, player, difficulty, random = Math.random) {
  const playWell = random() < SKILL[difficulty];
  const options = playWell ? bestMoves(board, player) : freeCells(board);
  return options[Math.floor(random() * options.length)];
}
