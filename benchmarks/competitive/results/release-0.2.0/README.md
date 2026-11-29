# Release-candidate evidence (v0.2.0)

Validated production source: e18007e290c3de77d250a5bf1877efc8a6d3f687.
[GitHub Actions run 46241520619](https://github.com/itshak/gigachess-rs/actions/runs/46241520619): all seven jobs successful.
Baseline: v0.1.11. This is release-candidate evidence, not confirmation of publication.

- [Complete summary](REPORT.md)
- [All 522 strict scenarios](scenarios.tsv)
- [Separate diagnostic rows](diagnostics.tsv)
- Raw repeated ABBA samples (gzip), runner metadata and correctness logs: raw/.

Regenerate: from the repository root run

\`\`\`sh
python3 benchmarks/competitive/release_report.py benchmarks/competitive/results/release-0.2.0/raw /tmp/giga-report --label 'GigaChess 0.2.0 release candidate (e18007e2) versus v0.1.11'
\`\`\`

The results include 488 strict wins, one exact tie and 33 losses. The measured overall baseline speed ratio is 1.664x. The portable promotion-move materialization regression (0.831x vs 0.1.11) must be reviewed before publication, as must remaining OpenSpec acceptance items. No universal fastest claim is justified.
