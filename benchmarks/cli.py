"""Measure fresh CLI processes. Linux wait4 reports peak RSS in KiB."""
import json
import os
import platform
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

binary = Path(sys.argv[1] if len(sys.argv) > 1 else "target/release/proofloop").resolve()
results = {"platform": platform.platform(), "binary_bytes": binary.stat().st_size, "samples": {}}
for count in (8, 2048):
    rows = []
    for sample in range(5):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for i in range(count):
                (root / f"source-{i}.txt").write_bytes(b"a" * 4096)
            row = {}

            def measure(name, *args):
                with tempfile.TemporaryFile() as out:
                    start = time.perf_counter_ns()
                    proc = subprocess.Popen([binary, *args], cwd=root, stdout=out)
                    _, status, usage = os.wait4(proc.pid, 0)
                    elapsed = (time.perf_counter_ns() - start) / 1e6
                    proc.returncode = os.waitstatus_to_exitcode(status)
                    assert proc.returncode == 0, args
                    row[name + "_ms"] = elapsed
                    row["peak_rss_kib"] = max(row.get("peak_rss_kib", 0), usage.ru_maxrss)
                    out.seek(0)
                    return out.read()

            measure("startup", "--version")
            measure("init", "init")
            row["instructions_bytes"] = (root / "AGENTS.md").stat().st_size
            measure("catalog", "skills", "list")
            measure("selection", "skills", "suggest", "regression")
            measure("task_add", "task", "add", "bench", "Sample", "--criterion", "Command passes")
            cfg = root / ".proofloop/config.toml"
            with cfg.open("a") as out:
                out.write('\n[[checks]]\nid="noop"\ndescription="Known executable"\nargv=["/usr/bin/true"]\n')
            review = json.loads(measure("inspection", "verify", "--dry-run"))
            assert review["checks"][0]["argv"] == ["/usr/bin/true"]
            proof = json.loads(measure("verification", "verify", "--approve", review["approval"], "--json"))
            row["child_ms"] = proof["proof"]["results"][0]["duration_ms"]
            row["overhead_ms"] = row["verification_ms"] - row["child_ms"]
            row["resume_bytes"] = len(measure("resume", "resume"))
            rows.append(row)
    results["samples"][str(count)] = rows
print(json.dumps(results, indent=2))
