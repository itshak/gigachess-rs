from pathlib import Path
import sys
p=Path("src/fen.rs")
s=p.read_text()
if sys.argv[1]=="render":
    a=s.index("        let mut mailbox = [u8::MAX; 64]")
    b=s.index("        for rank in (0..8).rev()",a)
    s=s[:a]+"""        let mut mailbox = [0u8; 64];
        let white = self.occ_color(Color::White);
        for role in [Role::Pawn, Role::Knight, Role::Bishop, Role::Rook, Role::Queen, Role::King] {
            let mut bb = self.piece_bb(Color::Black, role) | self.piece_bb(Color::White, role);
            while bb != 0 {
                let sq = bb.trailing_zeros() as usize;
                bb &= bb - 1;
                let color = ((white >> sq) & 1) as usize;
                mailbox[sq] = PIECE_CHAR[role.index() + 6 * color];
            }
        }
        let occupied = self.occupied();

"""+s[b:]
    s=s.replace("((self.occupied() >> (rank * 8)) & 255) as u8","((occupied >> (rank * 8)) & 255) as u8",1)
    s=s.replace("out.push(PIECE_CHAR[mailbox[rank * 8 + f as usize] as usize]);","out.push(mailbox[rank * 8 + f as usize]);",1)
elif sys.argv[1]=="parse":
    # Already verified exact standard home kings and a/h rooks in the
    # fast path. Avoid evaluating the redundant rank condition there.
    a="if board.king_square(color).rank() != home_rank || rook_sq >> 3 != home_rank {"
    assert s.count(a)==1
    s=s.replace(a,"if !use_fast_standard && (board.king_square(color).rank() != home_rank || rook_sq >> 3 != home_rank) {",1)
    a=s.index("    let is_standard_king =")
    b=s.index('    if castling_field != "-" {',a)
    # No rights means no castling admission work at all.
    block=s[a:b]
    s=s[:a]+s[b:b+len('    if castling_field != "-" {')]+"\n"+block+s[b+len('    if castling_field != "-" {'):]
else:
    raise ValueError(sys.argv[1])
p.write_text(s)
