// SPDX-License-Identifier: MIT
//! Project the verified million-record native fixture to nonempty, standard,
//! null-free mainlines. This is a replay-only projection, not a query corpus.
use plybyte::{Cancel, GameId, NativeDatabase, Start};
use std::{
    io::{BufWriter, Write},
    path::Path,
    time::Instant,
};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3);
    let db = NativeDatabase::open_read_only(Path::new(&args[1]), Default::default()).unwrap();
    let c = Cancel::default();
    let mut out = BufWriter::new(std::fs::File::create(&args[2]).unwrap());
    let t = Instant::now();
    let (total, kept, plies, nonstandard, nulls, empty, verify_ns) = db
        .read(&c, |s| {
            let total = s.count()?;
            assert_eq!(total, 996_160);
            let start = Instant::now();
            assert_eq!(s.verify()? as u64, total);
            let verify_ns = start.elapsed().as_nanos();
            let mut kept = 0u64;
            let mut plies = 0u64;
            let mut nonstandard = 0u64;
            let mut nulls = 0u64;
            let mut empty = 0u64;
            for i in 0..total {
                let v = s.mainline(GameId(i + 1))?;
                if v.start() != &Start::Standard {
                    nonstandard += 1;
                    continue;
                }
                if v.is_empty() {
                    empty += 1;
                    continue;
                }
                if v.moves().any(|w| w == 0xffff) {
                    nulls += 1;
                    continue;
                }
                out.write_all(&u32::try_from(v.len()).unwrap().to_le_bytes())
                    .unwrap();
                for w in v.moves() {
                    out.write_all(&w.to_le_bytes()).unwrap();
                }
                kept += 1;
                plies += v.len() as u64;
            }
            Ok((total, kept, plies, nonstandard, nulls, empty, verify_ns))
        })
        .unwrap();
    out.flush().unwrap();
    assert_eq!(total, kept + nonstandard + nulls + empty);
    assert_eq!(kept, 996_160);
    assert_eq!(plies, 66_636_922);
    assert_eq!(nonstandard + nulls + empty, 0);
    println!("{{\"source_games\":{total},\"games\":{kept},\"plies\":{plies},\"excluded_nonstandard\":{nonstandard},\"excluded_null\":{nulls},\"excluded_empty\":{empty},\"verify_ns\":{verify_ns},\"total_ns\":{}}}",t.elapsed().as_nanos());
}
