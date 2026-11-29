import argparse
import csv
import gzip
import math
from pathlib import Path
from statistics import median
from collections import defaultdict

PEERS = ("shakmaty", "cozy", "ultra", "chess", "ferrum")
LIBS = ("giga",) + PEERS
PLATFORMS = {"macos-15-native", "ubuntu-24.04-arm-native", "ubuntu-24.04-native", "ubuntu-24.04-pext", "ubuntu-24.04-portable", "windows-2025-native"}

def geo(values):
    return math.exp(sum(math.log(v) for v in values) / len(values))

def load(folder, name):
    p = folder / (name + ".tsv")
    if not p.exists():
        p = p.with_suffix(".tsv.gz")
    with (gzip.open if p.suffix == ".gz" else open)(p, "rt") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    result = {(r["operation"], r["case"], r["library"]): (float(r["median_ns"]), int(r["units_per_call"])) for r in rows}
    assert len(rows) == len(result) and all(math.isfinite(v) and v > 0 and n > 0 for v, n in result.values()), p
    return result

def pair(folder, prefix):
    a, b = (load(folder, prefix + "-" + str(i)) for i in (1, 2))
    assert a.keys() == b.keys(), folder
    assert all(a[k][1] == b[k][1] for k in a), folder
    return {k: (geo([a[k][0], b[k][0]]), a[k][1], max(a[k][0], b[k][0]) / min(a[k][0], b[k][0])) for k in a}

def main():
    p = argparse.ArgumentParser(description="Generate complete strict matrix, all peer workload summaries and separate diagnostic evidence.")
    p.add_argument("run", type=Path)
    p.add_argument("out", type=Path)
    p.add_argument("--label", required=True, help="Explicit provenance label, including whether historical or final.")
    args = p.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    folders = {f.name.removeprefix("combined-"): f for f in args.run.glob("combined-*") if f.is_dir()}
    assert folders.keys() == PLATFORMS, folders.keys()
    rows, diagnostics = [], []
    for platform, folder in sorted(folders.items()):
        base, cand = pair(folder, "baseline"), pair(folder, "candidate")
        assert base.keys() == cand.keys(), folder
        assert all(base[k][1] == cand[k][1] for k in base), folder
        before = len(rows)
        for op, case, lib in sorted(cand):
            if lib != "giga":
                continue
            key = (op, case, lib)
            available = {p: cand[op, case, p][0] / cand[op, case, p][1] for p in PEERS if (op, case, p) in cand}
            if not available:
                continue
            n = cand[key][1]
            assert all(cand[op, case, p][1] == n for p in available), (platform, op, case)
            own = cand[key][0] / n
            old = base[key][0] / n
            fastest = min(available, key=available.get)
            ratio = available[fastest] / own
            rows.append(dict(platform=platform, operation=op, case=case, units=n, giga=own, baseline=old, **{p: available.get(p) for p in PEERS}, fastest_peer=fastest, winner="giga" if ratio>1 else fastest if ratio<1 else "tie", peer_ratio=ratio, baseline_ratio=old/own, repeat_spread=cand[key][2], practical="win" if ratio>=1.03 else "loss" if ratio<=1/1.03 else "near-tie"))
        assert len(rows)-before == 87, platform
        for (op, case, lib), (v, n, spread) in sorted(cand.items()):
            if lib not in LIBS:
                diagnostics.append((platform, op, case, lib, v/n, spread))
    assert len(rows) == 522
    def fmt(v):
        return "N/A" if v is None else f"{v:.3f}"
    with (args.out/"scenarios.tsv").open("w") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]), delimiter="\t")
        w.writeheader()
        for row in rows:
            w.writerow({k: fmt(v) if isinstance(v, float) or v is None else v for k,v in row.items()})
    with (args.out/"diagnostics.tsv").open("w") as f:
        w = csv.writer(f, delimiter="\t")
        w.writerow(["platform","operation","case","library","ns_per_unit","repeat_spread"])
        w.writerows(diagnostics)
    report = [f"# {args.label}", "", "All timings are geometric means of the two ABBA run medians, divided by reported units per call. A strict win requires GigaChess to be faster than every eligible peer; exact ties are separate. The practical near-tie band is within 3% multiplicatively. N/A means no measurement, not zero or a loss. Ratios above 1 favor GigaChess. Raw medians, quantiles, runner metadata and validation logs accompany the matrix.", "", "## Platform results", "", "| Platform | W / T / L | >=3% wins | >=2x wins | Baseline geomean |", "|---|---:|---:|---:|---:|"]
    def score(rs):
        return f"{sum(r['winner']=='giga' for r in rs)} / {sum(r['winner']=='tie' for r in rs)} / {sum(r['winner'] not in ('giga','tie') for r in rs)}"
    for platform in [*sorted(PLATFORMS),"ALL"]:
        rs = [r for r in rows if platform=="ALL" or r["platform"]==platform]
        report.append(f"| {platform} | {score(rs)} | {sum(r['peer_ratio']>=1.03 for r in rs)} | {sum(r['peer_ratio']>=2 for r in rs)} | {geo([r['baseline_ratio'] for r in rs]):.3f}x |")
    report += ["", "## Workloads: geometric mean ns per reported unit", "", "Peer-specific means use only cases with both measurements; coverage is shown as n. Case-level values are in scenarios.tsv. Comparisons within a workload use the same operation and case.", "", "| Workload | Giga | Baseline | " + " | ".join(PEERS) + " | Strict W/T/L | vs fastest |", "|---|" + "---:|"*9]
    for op in sorted({r["operation"] for r in rows}):
        rs = [r for r in rows if r["operation"]==op]
        peers = []
        for peer in PEERS:
            vals = [r[peer] for r in rs if r[peer] is not None]
            peers.append(f"{geo(vals):.3f} (n={len(vals)})" if vals else "N/A")
        report.append(f"| {op} | {geo([r['giga'] for r in rs]):.3f} | {geo([r['baseline'] for r in rs]):.3f} | "+" | ".join(peers)+f" | {score(rs)} | {geo([r['peer_ratio'] for r in rs]):.3f}x |")
    report += ["", "## Strict non-wins and baseline regressions (>3%)", "", "| Platform | Operation | Case | Winner | vs fastest peer | vs baseline | repeat spread |", "|---|---|---|---|---:|---:|---:|"]
    for r in sorted(rows, key=lambda r:r["peer_ratio"]):
        if r["winner"] != "giga" or r["baseline_ratio"]<1/1.03:
            report.append(f"| {r['platform']} | {r['operation']} | {r['case']} | {r['winner']} | {r['peer_ratio']:.3f}x | {r['baseline_ratio']:.3f}x | {r['repeat_spread']:.3f}x |")
    report += ["","## Cold first use (median ns; separate from strict matrix)", "", "| Platform | Baseline | Giga | "+" | ".join(PEERS)+" |", "|---|"+"---:|"*7]
    for platform, folder in sorted(folders.items()):
        def cold(name):
            vals = [int(v) for v in (folder/name).read_text().split()]
            assert len(vals)==7 and min(vals)>0
            return median(vals)
        v=[cold("baseline-cold-ns.txt"),cold("candidate-cold-ns.txt")]+[cold("candidate-"+peer+"-cold-ns.txt") for peer in PEERS]
        report.append("| "+platform+" | "+" | ".join(map(str,v))+" |")
    report += ["", "## Board sizes (bytes; not heap allocation counts)", ""]
    for platform, folder in sorted(folders.items()):
        report += [f"- {platform}: baseline `{(folder/'baseline-sizes.txt').read_text().strip()}`; candidate `{(folder/'candidate-sizes.txt').read_text().strip()}`."]
    report += ["", "Matched-output and internal-only lanes are separately recorded in diagnostics.tsv; no diagnostic row contributes to the strict denominator. Snapshot batch raw results are also separate. Board sizes alone do not establish allocation or cache-miss behavior.", ""]
    (args.out/"REPORT.md").write_text("\n".join(report), encoding="utf-8")
if __name__ == "__main__":
    main()

