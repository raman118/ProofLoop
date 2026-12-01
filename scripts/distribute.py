"""Bundle the Linux release binary and license texts from the locked dependency tree."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

root = Path(__file__).resolve().parents[1]
out = root / "target" / "dist"
out.mkdir(parents=True, exist_ok=True)
host = subprocess.check_output(["rustc", "-vV"], text=True).split("host: ")[1].splitlines()[0]
metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--offline", "--filter-platform", host, "--format-version", "1"], cwd=root))
selected = {n["id"] for n in metadata["resolve"]["nodes"]}
with tempfile.TemporaryDirectory(dir=out) as tmp:
    stage = Path(tmp) / ("proofloop-0.1.0-" + host)
    stage.mkdir()
    shutil.copy2(root / "target/release/proofloop", stage)
    for file in ["LICENSE", "README.md"]:
        shutil.copy2(root / file, stage)
    shutil.copytree(root / "docs", stage / "docs")
    shutil.copytree(root / "scripts", stage / "scripts")
    for pkg in metadata["packages"]:
        if pkg["id"] not in selected or not pkg["source"]:
            continue
        src = Path(pkg["manifest_path"]).parent
        notices = [p for p in src.iterdir() if p.name.lower().startswith(("license", "licence", "copying", "notice", "copyright"))]
        assert notices, f"Missing licenses for {pkg['name']}"
        dest = stage / "licenses" / (pkg["name"] + "-" + pkg["version"])
        dest.mkdir(parents=True)
        for notice in notices:
            if notice.is_dir():
                shutil.copytree(notice, dest / notice.name)
            else:
                shutil.copy2(notice, dest)
    archive = out / (stage.name + ".tar.gz")
    with tarfile.open(archive, "w:gz") as tar:
        tar.add(stage, arcname=stage.name)
    sums = []
    for path in [archive, stage / "proofloop"]:
        sums.append(hashlib.sha256(path.read_bytes()).hexdigest() + "  " + path.name)
    (out / "SHA256SUMS").write_text("\n".join(sums) + "\n")
    shutil.copy2(stage / "proofloop", out / "proofloop")
    print(archive)
