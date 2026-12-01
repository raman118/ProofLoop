"""Produce a counterbalanced trial sheet, or summarize completed paired trials."""
import csv
import itertools
import statistics
import sys

metrics = "completed regression repeated_mistake required_checks_run unverified_claim context_bytes tokens elapsed_seconds repairs".split()
if len(sys.argv) == 1:
    writer = csv.writer(sys.stdout)
    writer.writerow(["pair", "task", "repeat", "arm", "model", "effort", "commit", "permissions", "budget", "evidence", *metrics])
    for i, (task, repeat) in enumerate(itertools.product(["empty-input", "pagination", "config-migration"], range(1, 5))):
        for arm in (["baseline", "proofloop"] if i % 2 == 0 else ["proofloop", "baseline"]):
            writer.writerow([i, task, repeat, arm] + [""] * (6 + len(metrics)))
else:
    groups = {}
    with open(sys.argv[1]) as f:
        for row in csv.DictReader(f):
            if row["evidence"]:
                groups.setdefault(row["pair"], {})[row["arm"]] = row
    for metric in metrics:
        deltas = []
        for pair in groups.values():
            if set(pair) != {"baseline", "proofloop"}:
                continue
            a, b = pair["baseline"], pair["proofloop"]
            for key in ("task", "repeat", "model", "effort", "commit", "permissions", "budget"):
                if not a[key] or a[key] != b[key]:
                    raise ValueError("Uncontrolled pair: " + key)
            if a[metric] and b[metric]:
                deltas.append(float(b[metric]) - float(a[metric]))
        print(metric, "pairs", len(deltas), "mean delta", statistics.mean(deltas) if deltas else "NOT YET MEASURED",
              "sample sd", statistics.stdev(deltas) if len(deltas) > 1 else "n/a")
