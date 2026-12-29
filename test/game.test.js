import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  LINES, bestMoves, chooseMove, emptyBoard, findWin, freeCells, isFull, other,
} from '../public/game.js';

const parse = (text) => [...text].map((c) => (c === '-' ? null : c));

test('detects a win on every line for both players', () => {
  for (const player of ['X', 'O']) {
    for (const line of LINES) {
      const board = emptyBoard();
      line.forEach((i) => (board[i] = player));
      assert.deepEqual(findWin(board), { player, line });
    }
  }
});

test('recognises a draw', () => {
  const board = parse('XOXXOOOXX');
  assert.equal(findWin(board), null);
  assert.ok(isFull(board));
});

test('takes a win, and prefers it over blocking', () => {
  assert.deepEqual(bestMoves(parse('XX-OO----'), 'O'), [5]);
});

test('blocks an immediate threat', () => {
  assert.deepEqual(bestMoves(parse('XX--O----'), 'O'), [2]);
});

test('every difficulty only picks free cells', () => {
  const board = parse('XOX-O-X-O');
  for (const difficulty of ['easy', 'medium', 'hard']) {
    for (let i = 0; i < 200; i++) {
      assert.ok(freeCells(board).includes(chooseMove(board, 'X', difficulty)));
    }
  }
});

test('hard never loses, whatever the human plays and whoever starts', () => {
  const explore = (board, turn) => {
    const win = findWin(board);
    if (win) return assert.equal(win.player, 'O');
    if (isFull(board)) return;
    const moves = turn === 'O' ? bestMoves(board, 'O') : freeCells(board);
    for (const i of moves) {
      const next = board.slice();
      next[i] = turn;
      explore(next, other(turn));
    }
  };
  explore(emptyBoard(), 'X');
  explore(emptyBoard(), 'O');
});
