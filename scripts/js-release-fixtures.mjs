import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const root = resolve(process.argv[2] ?? '../gigachess');
const {Board} = await import(pathToFileURL(resolve(root, 'dist/index.js')));
const {ensureZobristLoaded} = await import(pathToFileURL(resolve(root, 'dist/zobrist.js')));
await ensureZobristLoaded();
console.log('# case\tstart FEN\tSAN\tpacked word (hex)\tresult FEN\tPolyglot');
for (const [name,fen,moves,variant] of [
 ['opening','rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1',['e4','e5','Nf3','Nc6','Bb5','a6','Ba4','Nf6','O-O'],false],
 ['ep','4k3/8/8/3pP3/8/8/8/4K3 w - d6 17 42',['exd6'],false],
 ['promo','4k3/P7/8/8/8/8/8/4K3 w - - 23 42',['a8=N'],false],
 ['960','3k4/8/8/8/8/8/8/R1K4R w AH - 7 19',['O-O-O+'],true],
 ['mate','rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1',['e4','e5','Bc4','Nc6','Qh5','Nf6','Qxf7#'],false]
]) {
 const b=Board.fromFen(fen,{chess960:variant});const words=[];
 for (const san of moves) {
  const start=b.toFen();const word=b.parseSan(san);assert.notEqual(word,null,san);
  assert.equal(b.toSan(word),san);
  const undo=b.makeMove(word);const end=b.toFen();const hash=b.zobristHex();
  console.log([name,start,san,word.toString(16).padStart(4,'0'),end,hash].join('\t'));
  b.unmakeMove(undo);assert.equal(b.toFen(),start);b.makeMove(word);words.push(word);
  assert.equal(Board.fromMoves2Checked(Uint16Array.from(words),fen,variant).toFen(),end);
 }
}
