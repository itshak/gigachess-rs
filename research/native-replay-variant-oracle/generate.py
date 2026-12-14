# SPDX-License-Identifier: MIT
"""Independent python-chess legal game generation; no GigaChess dependency."""
import chess, random, sys, json, collections
rng=random.Random(0x96020261214); counts=collections.Counter()
def fen(b): return b.fen(shredder=b.chess960,en_passant="fen")
def write_game(b,limit,prefer_special=False):
    assert b.is_valid(),fen(b)
    out.write(f"G\t{int(b.chess960)}\t{fen(b)}\n")
    counts['games']+=1
    for ply in range(limit):
        moves=list(b.legal_moves)
        if not moves:break
        special=[m for m in moves if b.is_castling(m) or b.is_en_passant(m) or m.promotion]
        if prefer_special and special:m=rng.choice(special)
        elif ply%23==17 and not b.is_check():m=chess.Move.null()
        else:m=rng.choice(moves)
        if not m:
            w=65535;counts['null']+=1
        else:
            counts['castling']+=b.is_castling(m)
            counts['en_passant']+=b.is_en_passant(m)
            counts['promotion']+=bool(m.promotion)
            counts['capture']+=b.is_capture(m)
            c=chess.Move.from_uci(b.uci(m,chess960=True))
            w=c.from_square|(c.to_square<<6)|((0 if c.promotion is None else c.promotion-1)<<12)
        b.push(m);assert b.is_valid(),fen(b)
        out.write(f"M\t{w}\t{fen(b)}\n")
        counts['plies']+=1
with open(sys.argv[1],'w',encoding='ascii') as out:
    for i in range(960):
        write_game(chess.Board.from_chess960_pos(i),64,True)
    for i in range(32):write_game(chess.Board(),128,True)
    # Every king/rook starting-file pair, both colors, including stationary
    # and swapping castling. Use an independently legal sparse position.
    for side in (chess.WHITE,chess.BLACK):
        for k in range(8):
            for r in range(8):
                if k==r:continue
                b=chess.Board.empty(chess960=True)
                rank=0 if side else 7; other=7-rank
                ks=chess.square(k,rank);rs=chess.square(r,rank)
                b.set_piece_at(ks,chess.Piece(chess.KING,side))
                b.set_piece_at(rs,chess.Piece(chess.ROOK,side))
                b.set_piece_at(chess.square(next(f for f in range(8) if f!=r),other),chess.Piece(chess.KING,not side))
                b.turn=side;b.castling_rights=chess.BB_SQUARES[rs]
                if b.is_valid() and any(b.is_castling(m) for m in b.legal_moves):
                    write_game(b,16,True);counts['sparse_castle_starts']+=1
    for f in ["4k3/P7/8/3pP3/8/8/7p/4K3 w - d6 12 40","4k3/8/8/3pP3/8/8/p6P/4K3 b - - 12 40"]:
        for i in range(16):write_game(chess.Board(f),32,True)
assert counts['games']>=1100 and counts['plies']>=60000
assert counts['castling']>=100 and counts['en_passant']>0 and counts['promotion']>0 and counts['null']>0
print(json.dumps(dict(counts),sort_keys=True))
