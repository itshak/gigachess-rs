#![allow(clippy::chunks_exact_to_as_chunks)]

// Database batch codecs: movetext <-> moves2 conversion, incremental hash
// replay streams, and position-statistics building for high-throughput
// database workloads and master game indexing.
//
// The codecs provide high-performance database batch routines:
// `parse_movetext_to_moves2` replaces the O(n^2) FEN-round-trip replay loop,
// `moves2_to_san_movetext` replaces per-ply legal-movegen + linear-scan
// decoding (words decode in O(1)), and `replay_moves2_hashes` replaces
// from-scratch Zobrist recomputation with incremental hashes.
//
// SPDX-License-Identifier: MIT

use std::collections::HashMap;

use crate::moves::Move;
use crate::san;

/// Error from the movetext codecs: the ply at which parsing/playing failed
/// and the offending token (empty for a replay legality failure).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CodecError {
    pub ply: usize,
    pub token: String,
}

impl core::fmt::Display for CodecError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.token.is_empty() {
            write!(f, "illegal move at ply {}", self.ply)
        } else {
            write!(f, "unparseable token {:?} at ply {}", self.token, self.ply)
        }
    }
}
impl std::error::Error for CodecError {}

/// True for PGN result tokens (not moves).
fn is_result_token(tok: &[u8]) -> bool {
    tok == b"1-0" || tok == b"0-1" || tok == b"1/2-1/2" || tok == b"*"
}

/// Parses PGN movetext into a little-endian `moves2` byte stream (2 bytes per
/// move), starting from `start_fen`.
///
/// Byte-level tokenizer: move numbers ("12." / "12..."), comments `{...}`,
/// line comments `;`, NAGs `$n`, nested variations `(...)` and result tokens
/// are skipped; every remaining SAN token is resolved against the current
/// position. Delimiters need not be separated by whitespace. Invalid SAN,
/// unmatched braces/variations and malformed NAGs are errors.
pub fn parse_movetext_to_moves2(start_fen: &str, movetext: &str) -> Result<Vec<u8>, CodecError> {
    let board = parse_start(start_fen)?;
    let mut out = Vec::with_capacity(movetext.len());
    visit_movetext(board, movetext, |_, mv, _| {
        out.extend_from_slice(&mv.word().to_le_bytes());
    })?;
    Ok(out)
}

fn parse_start(fen: &str) -> Result<crate::Board, CodecError> {
    crate::fen::parse_fen(fen).map_err(|e| CodecError {
        ply: 0,
        token: format!("bad start FEN: {e}"),
    })
}

fn visit_movetext(
    mut board: crate::Board,
    movetext: &str,
    mut visit: impl FnMut(&crate::Board, Move, usize),
) -> Result<(), CodecError> {
    let b = movetext.as_bytes();
    let mut i = 0usize;
    let mut ply = 0usize;

    let mut depth = 0usize;
    while i < b.len() {
        match b[i] {
            c if c.is_ascii_whitespace() => i += 1,
            b'{' => {
                let start = i;
                i += 1;
                while i < b.len() && b[i] != b'}' {
                    i += 1;
                }
                if i == b.len() {
                    return Err(CodecError {
                        ply,
                        token: movetext[start..].to_owned(),
                    });
                }
                i += 1;
            }
            b';' => {
                while i < b.len() && !matches!(b[i], b'\n' | b'\r') {
                    i += 1;
                }
            }
            b'(' => {
                depth += 1;
                i += 1;
            }
            b')' => {
                if depth == 0 {
                    return Err(CodecError {
                        ply,
                        token: ")".into(),
                    });
                }
                depth -= 1;
                i += 1;
            }
            b'}' => {
                return Err(CodecError {
                    ply,
                    token: "}".into(),
                })
            }
            b'$' => {
                let start = i;
                i += 1;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                if i == start + 1 {
                    return Err(CodecError {
                        ply,
                        token: "$".into(),
                    });
                }
            }
            _ if depth != 0 => i += 1,
            b'.' | b'*' => i += 1,
            _ => {
                // A numeric prefix is a move number only if followed by a
                // dot. In particular, 0-0 and 0-0-0 remain SAN tokens.
                let start = i;
                let mut n = i;
                while n < b.len() && b[n].is_ascii_digit() {
                    n += 1;
                }
                if n > i && b.get(n) == Some(&b'.') {
                    i = n + 1;
                    while b.get(i) == Some(&b'.') {
                        i += 1;
                    }
                    continue;
                }
                while i < b.len()
                    && !b[i].is_ascii_whitespace()
                    && !matches!(b[i], b'{' | b'}' | b'(' | b')' | b';' | b'$' | b'*' | b'.')
                {
                    i += 1;
                }
                let tok = &b[start..i];
                if is_result_token(tok) {
                    continue;
                }
                let san_str = core::str::from_utf8(tok).map_err(|_| CodecError {
                    ply,
                    token: String::from_utf8_lossy(tok).into_owned(),
                })?;
                let mv = san::san_to_move(&board, san_str).ok_or_else(|| CodecError {
                    ply,
                    token: san_str.to_owned(),
                })?;
                board.play(mv).map_err(|_| CodecError {
                    ply,
                    token: String::new(),
                })?;
                ply += 1;
                visit(&board, mv, ply);
            }
        }
    }
    if depth != 0 {
        return Err(CodecError {
            ply,
            token: "unclosed variation".into(),
        });
    }
    Ok(())
}

/// Renders a little-endian `moves2` byte stream as SAN movetext with move
/// numbers and a trailing result token, e.g. `1. e4 e5 2. Nf3 1-0`.
///
/// Each word decodes in O(1); SAN rendering (disambiguation + check/mate
/// suffixes) matches shakmaty's `SanPlus` byte-for-byte (differential-tested).
pub fn moves2_to_san_movetext(
    start_fen: &str,
    moves2: &[u8],
    result: &str,
) -> Result<String, CodecError> {
    let mut board = crate::fen::parse_fen(start_fen).map_err(|e| CodecError {
        ply: 0,
        token: format!("bad start FEN: {}", e),
    })?;
    let mut out = String::with_capacity(moves2.len() * 3 + 8);
    let mut pairs = moves2.chunks_exact(2);
    for (i, pair) in pairs.by_ref().enumerate() {
        let mv = Move::from_word(u16::from_le_bytes([pair[0], pair[1]]));
        let before = board;
        // Validate once before entering the trusted SAN body renderer.
        board.play(mv).map_err(|_| CodecError {
            ply: i,
            token: mv.to_string(),
        })?;
        let mut rendered = san::move_to_san_body(&before, mv).ok_or_else(|| CodecError {
            ply: i,
            token: mv.to_string(),
        })?;
        if !mv.is_null() {
            if let Some(suffix) = san::check_mate_suffix(&board) {
                rendered.push(suffix);
            }
        }
        if before.turn() == crate::types::Color::White {
            out.push_str(&before.fullmove_number().to_string());
            out.push_str(". ");
        } else if i == 0 {
            out.push_str(&before.fullmove_number().to_string());
            out.push_str("... ");
        }
        out.push_str(rendered.as_str());
        out.push(' ');
    }
    if !pairs.remainder().is_empty() {
        return Err(CodecError {
            ply: moves2.len() / 2,
            token: "incomplete moves2 word".into(),
        });
    }
    if out.ends_with(' ') {
        out.pop();
    }
    if !result.is_empty() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(result);
    }
    Ok(out)
}

/// Replays a `moves2` word stream incrementally, yielding `(hash, ply)` for
/// every position from the start position (ply 0) through the final position
/// (ply = number of moves played). Hashes are the incrementally-maintained
/// Polyglot values (O(1) per ply, Pseudo en-passant condition) — never
/// recomputed. Returns the ply of the first illegal move on error.
pub fn replay_moves2_hashes(
    start_fen: &str,
    words: &[u16],
) -> Result<Vec<(u64, usize)>, CodecError> {
    let mut board = crate::fen::parse_fen(start_fen).map_err(|e| CodecError {
        ply: 0,
        token: format!("bad start FEN: {}", e),
    })?;
    let mut out = Vec::with_capacity(words.len() + 1);
    out.push((board.zobrist(), 0));
    for (ply, &word) in words.iter().enumerate() {
        board.play(Move::from_word(word)).map_err(|_| CodecError {
            ply,
            token: String::new(),
        })?;
        out.push((board.zobrist(), ply + 1));
    }
    Ok(out)
}

/// [`replay_moves2_hashes`] over raw PGN movetext.
pub fn replay_movetext_hashes(
    start_fen: &str,
    movetext: &str,
) -> Result<Vec<(u64, usize)>, CodecError> {
    let board = parse_start(start_fen)?;
    let mut hashes = vec![(board.zobrist(), 0)];
    visit_movetext(board, movetext, |after, _, ply| {
        hashes.push((after.zobrist(), ply));
    })?;
    Ok(hashes)
}

/// Aggregated statistics for one position hash.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveStats {
    /// Total number of times the position was reached.
    pub count: u64,
    // Nonzero one-based encoding leaves the empty witness in a single word.
    sample_game_plus_one: Option<std::num::NonZeroUsize>,
    /// Ply of the earliest game/ply witness, zero for an empty statistic.
    pub sample_ply: usize,
}

impl MoveStats {
    /// Zero-based index of the earliest game containing this position.
    pub fn sample_game(&self) -> Option<usize> {
        self.sample_game_plus_one.map(|index| index.get() - 1)
    }

    fn record(&mut self, game: usize, ply: usize) {
        self.count += 1;
        let better = match (self.sample_game(), self.sample_ply) {
            (None, _) => true,
            (Some(g), p) => (game, ply) < (g, p),
        };
        if better {
            // game is an index into a slice, hence game < usize::MAX.
            self.sample_game_plus_one = std::num::NonZeroUsize::new(game + 1);
            self.sample_ply = ply;
        }
    }
}

/// Builds per-position statistics over a batch of games (all from
/// `start_fen`), parallelized with the parallel feature, sequential otherwise.
/// Counts per position include the start position (ply 0).
///
/// Results are identical to a sequential reference: counts sum over all
/// games and samples are the lexicographically smallest (game, ply).
pub fn position_stats(start_fen: &str, games: &[&[u16]]) -> HashMap<u64, MoveStats> {
    let Ok(start) = crate::fen::parse_fen(start_fen) else {
        return HashMap::new();
    };
    position_stats_from(&start, games)
}

/// Aggregate from a coherent native start, preserving its explicit variant.
/// No FEN conversion. Invalid move suffixes contribute only their valid prefix.
/// Game and ply witnesses use native slice-index width.
pub fn position_stats_from(start: &crate::Board, games: &[&[u16]]) -> HashMap<u64, MoveStats> {
    let start = *start;
    #[inline]
    fn observe(
        start: crate::Board,
        mut local: HashMap<u64, MoveStats>,
        (gi, game): (usize, &&[u16]),
    ) -> HashMap<u64, MoveStats> {
        {
            let mut board = start;
            local.entry(board.zobrist()).or_default().record(gi, 0);
            for (ply, &word) in game.iter().enumerate() {
                if board.play(Move::from_word(word)).is_err() {
                    break;
                }
                local
                    .entry(board.zobrist())
                    .or_default()
                    .record(gi, ply + 1);
            }
        }
        local
    }

    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        games
            .par_iter()
            .enumerate()
            .fold(HashMap::new, |local, item| observe(start, local, item))
            .reduce(HashMap::new, |mut a, b| {
                for (h, stats) in b {
                    let entry = a.entry(h).or_default();
                    entry.count += stats.count;
                    let better = match (entry.sample_game(), stats.sample_game()) {
                        (_, None) => false,
                        (None, Some(_)) => true,
                        (Some(g1), Some(g2)) => (g2, stats.sample_ply) < (g1, entry.sample_ply),
                    };
                    if better {
                        entry.sample_game_plus_one = stats.sample_game_plus_one;
                        entry.sample_ply = stats.sample_ply;
                    }
                }
                a
            })
    }
    #[cfg(not(feature = "parallel"))]
    {
        games
            .iter()
            .enumerate()
            .fold(HashMap::new(), |local, item| observe(start, local, item))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;

    const OPERA: &str = "1. e4 e5 2. Nf3 d6 3. d4 Bg4 4. dxe5 Bxf3 5. Qxf3 dxe5 6. Bc4 Nf6 \
        7. Qb3 Qe7 8. Nc3 c6 9. Bg5 b5 10. Nxb5 cxb5 11. Bxb5+ Nbd7 12. O-O-O Rd8 \
        13. Rxd7 Rxd7 14. Rd1 Qe6 15. Bxd7+ Nxd7 16. Qb8+ Nxb8 17. Rd8# 1-0";

    fn start_fen() -> String {
        Board::startpos().to_fen()
    }

    fn to_words(bytes: &[u8]) -> Vec<u16> {
        bytes
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect()
    }

    #[test]
    fn movetext_parse_and_render_round_trip() {
        let bytes = parse_movetext_to_moves2(&start_fen(), OPERA).expect("opera game parses");
        assert_eq!(bytes.len() % 2, 0);
        assert_eq!(to_words(&bytes).len(), 33);

        let rendered = moves2_to_san_movetext(&start_fen(), &bytes, "1-0").unwrap();
        // Rendering must re-parse to the identical moves2 stream.
        let reparsed = parse_movetext_to_moves2(&start_fen(), &rendered).unwrap();
        assert_eq!(reparsed, bytes);
        assert!(rendered.ends_with("Rd8# 1-0"));
        assert!(rendered.starts_with("1. e4 e5 2. Nf3 d6"));
    }

    #[test]
    fn tokenizer_tolerates_comments_nags_and_variations() {
        let messy = "{opening} 1.e4 {best} $1 (1.d4 d5 (1.c4)) 1... e5 2. ; line comment
            Nf3 Nc6 3. Bb5 {[%clk 0:03:00]} a6 1/2-1/2";
        let clean = "1. e4 e5 2. Nf3 Nc6 3. Bb5 a6";
        let a = parse_movetext_to_moves2(&start_fen(), messy).unwrap();
        let b = parse_movetext_to_moves2(&start_fen(), clean).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn illegal_san_is_an_error() {
        let err = parse_movetext_to_moves2(&start_fen(), "1. e4 e5 2. Qh6").unwrap_err();
        assert_eq!(err.token, "Qh6");
        assert_eq!(err.ply, 2);
    }

    #[test]
    fn black_to_move_start_renders_ellipsis() {
        let fen = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        // First move belongs to Black: renders with the "1..." prefix.
        let bytes = parse_movetext_to_moves2(fen, "1... e5").unwrap();
        let rendered = moves2_to_san_movetext(fen, &bytes, "").unwrap();
        assert_eq!(rendered, "1... e5");
    }

    #[test]
    fn hash_replay_matches_from_scratch_recompute() {
        let bytes = parse_movetext_to_moves2(&start_fen(), OPERA).unwrap();
        let words = to_words(&bytes);
        let stream = replay_moves2_hashes(&start_fen(), &words).unwrap();
        assert_eq!(replay_movetext_hashes(&start_fen(), OPERA).unwrap(), stream);
        assert_eq!(stream.len(), words.len() + 1);
        // From-scratch recompute at every ply.
        let mut board = Board::startpos();
        assert_eq!(stream[0], (board.zobrist(), 0));
        for (i, &w) in words.iter().enumerate() {
            board.play(Move::from_word(w)).unwrap();
            assert_eq!(stream[i + 1], (board.zobrist(), i + 1));
            assert_eq!(stream[i + 1].0, board.zobrist_full());
        }
    }

    #[test]
    fn hash_replay_rejects_illegal_moves() {
        let words = [Move::new(crate::types::Square(0), crate::types::Square(0), None).word()];
        assert!(replay_moves2_hashes(&start_fen(), &words).is_err());
    }

    #[test]
    fn compact_witness_preserves_largest_slice_index() {
        let mut stats = MoveStats::default();
        assert_eq!(stats.sample_game(), None);
        stats.record(usize::MAX - 1, usize::MAX);
        assert_eq!(stats.sample_game(), Some(usize::MAX - 1));
        assert_eq!(stats.sample_ply, usize::MAX);
        stats.record(usize::MAX - 2, 1);
        assert_eq!(stats.sample_game(), Some(usize::MAX - 2));
        assert_eq!(stats.sample_ply, 1);
        assert_eq!(stats.count, 2);
    }

    #[test]
    fn one_pass_movetext_hashing_preserves_error_and_prefix_contract() {
        let fen = start_fen();
        for text in ["1.e4$1{book}e5*", "e4 (d4 (c4) d5) e5", "", OPERA] {
            let bytes = parse_movetext_to_moves2(&fen, text).unwrap();
            let words = to_words(&bytes);
            assert_eq!(
                replay_movetext_hashes(&fen, text).unwrap(),
                replay_moves2_hashes(&fen, &words).unwrap()
            );
        }
        for text in ["e4 nonsense", "e4 (d4 })", "e4 (d4 $)", "e4 {", "e4 (d4"] {
            let encode = parse_movetext_to_moves2(&fen, text).unwrap_err();
            let hash = replay_movetext_hashes(&fen, text).unwrap_err();
            assert_eq!((encode.ply, encode.token), (hash.ply, hash.token));
        }
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn witness_indices_do_not_truncate_at_u32_boundary() {
        let hi = u32::MAX as usize + 1;
        assert_eq!(std::mem::size_of::<MoveStats>(), 24);
        let mut stats = MoveStats::default();
        assert_eq!(stats.sample_game(), None);
        stats.record(hi + 1, hi + 1);
        stats.record(hi, hi + 1);
        stats.record(hi, hi);
        assert_eq!(stats.sample_game(), Some(hi));
        assert_eq!(stats.sample_ply, hi);
        assert_eq!(stats.count, 3);
    }

    #[test]
    fn shared_start_preserves_empty_invalid_and_partial_prefix_statistics() {
        let fen = start_fen();
        let e4 = Move::quiet(crate::Square::new(12), crate::Square::new(28)).word();
        let game = [e4, 0];
        let empty = [];
        let refs: &[&[u16]] = &[&game, &empty, &game[..1]];
        let stats = position_stats(&fen, refs);
        let mut board = Board::startpos();
        assert_eq!(stats[&board.zobrist()].count, 3);
        assert_eq!(stats[&board.zobrist()].sample_game(), Some(0));
        board.play(Move::from_word(e4)).unwrap();
        assert_eq!(stats[&board.zobrist()].count, 2);
        assert_eq!(stats[&board.zobrist()].sample_game(), Some(0));
        assert_eq!(stats[&board.zobrist()].sample_ply, 1);
        assert_eq!(stats.len(), 2);
        assert_eq!(position_stats_from(&Board::startpos(), refs), stats);
        assert!(position_stats("bad FEN", refs).is_empty());
        assert!(position_stats(&fen, &[]).is_empty());
    }

    #[test]
    fn position_stats_parallel_matches_sequential() {
        let games: Vec<Vec<u16>> = (0..64u32)
            .map(|g| {
                let mut board = Board::startpos();
                let mut state = 0xB00B_0000 ^ ((g as u64) * 0x9E37);
                let mut words = Vec::new();
                for _ in 0..40 {
                    let legal = board.legal_moves();
                    if legal.is_empty() {
                        break;
                    }
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let mv = legal[(state % legal.len() as u64) as usize];
                    words.push(mv.word());
                    board.play(mv).unwrap();
                }
                words
            })
            .collect();
        let refs: Vec<&[u16]> = games.iter().map(|g| g.as_slice()).collect();

        let par = position_stats(&start_fen(), &refs);

        // Sequential reference.
        let mut seq: HashMap<u64, MoveStats> = HashMap::new();
        for (gi, game) in refs.iter().enumerate() {
            let mut board = Board::startpos();
            seq.entry(board.zobrist()).or_default().record(gi, 0);
            for (ply, &w) in game.iter().enumerate() {
                board.play(Move::from_word(w)).unwrap();
                seq.entry(board.zobrist()).or_default().record(gi, ply + 1);
            }
        }
        assert_eq!(par, seq);
        let total: u64 = par.values().map(|s| s.count).sum();
        let plies: u64 = refs.iter().map(|g| g.len() as u64 + 1).sum();
        assert_eq!(total, plies);
    }
}
