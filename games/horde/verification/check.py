#!/usr/bin/env python3
# Lanternkit • https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md • Keep origin and credit reuse.
# Adapted from Lanternmarch 2 https://github.com/bboxy450/lanternmarch2
# Adapted from Lanterndelve 2 (https://github.com/bboxy450/lanterndelve2). Keep this notice and credit the source.
# DOT graph parsing adapted from Singularity's scripts/formal.py
# (https://github.com/bboxy450/bboxy450-term), under the bboxy450 Software License.

from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "target" / "formal"
TLC_URL = "https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar"
TLC_SHA = "936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88"


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def inventory():
    coverage = tomllib.loads((ROOT / "verification/coverage.toml").read_text())
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"], cwd=ROOT))
    crates = {p["name"] for p in metadata["packages"]}
    if crates != set(coverage):
        raise ValueError(f"formal inventory mismatch: {crates} vs {set(coverage)}")
    paths = {"Cargo.lock", "Cargo.toml", "Makefile", "verification/check.py", "verification/coverage.toml"}
    for row in coverage.values():
        if not all(row.get(key) for key in ("model", "controls", "source", "bounds", "implementation_only", "witness")):
            raise ValueError(f"incomplete formal coverage: {row}")
        paths.update([row["model"], *row["source"], *row["witness"]])
    return coverage, {path: digest(ROOT / path) for path in sorted(paths)}


def tlc(jar, name, graph=False):
    variant = name + ("Graph" if graph else "")
    with tempfile.TemporaryDirectory(dir=OUT) as scratch:
        cmd = [os.environ.get("JAVA", "java"), f"-Djava.io.tmpdir={scratch}",
               "-XX:ActiveProcessorCount=2", "-Xmx256m", "-cp", str(jar), "tlc2.TLC",
               "-workers", "1", "-lncheck", "final", "-cleanup", "-metadir", scratch,
               "-config", variant + ".cfg"]
        if graph:
            cmd += ["-dump", "dot,actionlabels", name + ".dot"]
        result = subprocess.run(cmd + [name], cwd=OUT, capture_output=True, text=True, timeout=60)
    output = result.stdout + result.stderr
    (OUT / (variant + ".log")).write_text(output)
    verdicts = {
        0: ("pass", "Model checking completed. No error has been found."),
        11: ("deadlock", "Deadlock reached"),
        12: ("safety", "is violated"),
        13: ("liveness", "Temporal properties were violated"),
    }
    verdict, diagnostic = verdicts.get(result.returncode, ("error", ""))
    if not diagnostic or diagnostic not in output:
        raise ValueError(f"TLC failed ({result.returncode}): {output[-3000:]}")
    return verdict


def graph_from_dot(path, width):
    nodes, edges = {}, []
    for line in path.read_text().splitlines():
        edge = re.match(r'\s*(-?\d+)\s*->\s*(-?\d+)\s*\[label="A(\d+)"', line)
        if edge:
            edges.append(edge.groups())
            continue
        node = re.match(r'\s*(-?\d+)\s*\[label="((?:\\.|[^"\\])*)"', line)
        if node:
            values = {int(i): int(v) for i, v in re.findall(r'v(\d+) = (-?\d+)', node[2])}
            if set(values) != set(range(width)):
                raise ValueError(f"unrecognized TLC state: {node[2]}")
            nodes[node[1]] = tuple(values[i] for i in range(width))
    return set(nodes.values()), {(nodes[a], int(action), nodes[b]) for a, b, action in edges}


def native_graph(name):
    states = {tuple(map(int, row.split(","))) for row in (OUT / f"{name}.states").read_text().splitlines()}
    edges = set()
    for row in (OUT / f"{name}.edges").read_text().splitlines():
        a, action, b = row.split("\t")
        edges.add((tuple(json.loads(a)), int(action), tuple(json.loads(b))))
    return states, edges


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    receipt = OUT / "evidence.json"
    receipt.unlink(missing_ok=True)
    coverage, sources = inventory()
    controls = {name for contract in coverage.values() for name in contract["controls"]}
    jar = Path(os.environ.get("TLC_JAR", OUT / "tla2tools.jar")).resolve()
    if not jar.exists() and "TLC_JAR" not in os.environ:
        with tempfile.TemporaryDirectory(dir=OUT) as scratch:
            download = Path(scratch) / "tlc.jar"
            subprocess.run(["curl", "-fsSL", "--retry", "2", "--max-time", "90",
                            "-o", str(download), TLC_URL], check=True)
            if digest(download) != TLC_SHA:
                raise ValueError("TLC download checksum mismatch")
            download.replace(jar)
    if digest(jar) != TLC_SHA:
        raise ValueError("TLC checksum mismatch")
    subprocess.run(["cargo", "run", "--release", "--locked", "--example", "horde_model", "--", str(OUT)],
                   cwd=ROOT, check=True, timeout=300)

    models = {}
    for row in (OUT / "manifest.tsv").read_text().splitlines():
        name, expected, count, width = row.split("\t")
        native = native_graph(name)
        if tlc(jar, name, graph=True) != "pass":
            raise ValueError(f"incomplete TLC graph: {name}")
        if native != graph_from_dot(OUT / (name + ".dot"), int(width)) or len(native[0]) != int(count):
            raise ValueError(f"Yarn and TLC disagree on the reachable graph: {name}")
        if tlc(jar, name) != expected:
            raise ValueError(f"Yarn and TLC disagree on the verdict: {name}")
        models[name] = {"verdict": expected, "states": len(native[0]), "edges": len(native[1]),
                        "tla_sha256": digest(OUT / (name + ".tla"))}
        print(f"{name}: {expected}, {len(native[0])} states and {len(native[1])} transitions agree", flush=True)
    if controls != {name for name, row in models.items() if row["verdict"] != "pass"} or not any(
        row["verdict"] == "pass" for row in models.values()
    ):
        raise ValueError("missing baseline or broken control")
    if sources != inventory()[1]:
        raise ValueError("formal inputs changed while the check was running")
    receipt.write_text(json.dumps({"source_sha256": sources, "tlc_sha256": TLC_SHA,
                                   "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
                                   "models": models}, indent=2) + "\n")


if __name__ == "__main__":
    main()
