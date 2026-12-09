import json, os, pathlib, random, statistics, subprocess, sys
from collections import defaultdict
root = pathlib.Path("measurements")
root.mkdir(exist_ok=True)
exe = "review_stats" + (".exe" if os.name == "nt" else "")
rng = random.Random(51493)
paths = {arm:pathlib.Path(directory, "target/release/examples", exe).resolve() for arm,directory in zip(("published","rc","control","experiment"), ("old","rc","rc","exp"))}
reference = None
times = defaultdict(lambda: defaultdict(list))
raw = []
for block in range(30):
    order = list(paths)
    rng.shuffle(order)
    for arm in order:
        output = subprocess.check_output([str(paths[arm])], text=True)
        rows = [line.split("\t", 2) for line in output.splitlines()]
        assert [r[0] for r in rows] == ["first","warm"]
        for phase, ns, result in rows:
            if reference is None: reference = result
            assert result == reference, (arm, block, result, reference)
            times[phase][arm].append(int(ns))
        raw.append([block, arm, rows])
        (root/"stats-raw.json").write_text(json.dumps(raw))
summary = {}
for phase, arms in times.items():
    summary[phase] = {}
    for arm in arms:
        ratios = [a/b for a,b in zip(arms[arm],arms["rc"])]
        bs = sorted(statistics.median(rng.choices(ratios,k=30)) for _ in range(4000))
        summary[phase][arm] = [statistics.median(ratios), bs[100],bs[3899]]
(root/"stats.json").write_text(json.dumps({"sizes":{a:p.stat().st_size for a,p in paths.items()},"ratios":summary},indent=2))
