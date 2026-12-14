# SPDX-License-Identifier: MIT
import chess,chess.pgn,struct,sys,json
n=plies=0
with open(sys.argv[1],encoding='utf-8') as src,open(sys.argv[2],'wb') as dst:
    while (g:=chess.pgn.read_game(src)) is not None:
        b=g.board();assert not g.errors and b.fen()==chess.Board().fen()
        words=[]
        for m in g.mainline_moves():
            canonical=chess.Move.from_uci(b.uci(m,chess960=True))
            promo=0 if canonical.promotion is None else canonical.promotion-1
            words.append(canonical.from_square | canonical.to_square<<6 | promo<<12)
            b.push(m)
        assert words
        dst.write(struct.pack('<I',len(words)))
        dst.write(struct.pack('<'+'H'*len(words),*words))
        n+=1;plies+=len(words)
print(json.dumps(dict(games=n,plies=plies)))
