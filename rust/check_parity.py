"""Keep the Rust assessment in one-to-one correspondence with Blood's audit."""
from collections import Counter
from pathlib import Path
import re

root = Path(__file__).resolve().parent
reference = []
for line in (root.parent / "docs/PARITY.md").read_text().splitlines():
    if line.startswith("#### "):
        milestone = line.split()[1]
    if re.search(r"\| (HAVE|PARTIAL|MISSING) \|", line):
        reference.append((milestone, line.split("|")[1].strip()))

rows = []
counts = Counter()
tracker = (root / "PARITY.md").read_text()
for line in tracker.splitlines():
    if re.match(r"^\| \d+\.", line):
        _, milestone, name, status, evidence, _ = map(str.strip, line.split("|"))
        if status not in {"HAVE", "PARTIAL", "MISSING"}:
            raise SystemExit(f"Unknown status for {name}")
        if status != "MISSING" and evidence in {"", "—"}:
            raise SystemExit(f"Missing evidence for {name}")
        rows.append((milestone, name))
        counts[status] += 1

if len(set(reference)) != 153 or rows != reference:
    raise SystemExit("Audit entries changed. Review the milestone and name mapping.")
summary = f"{counts['HAVE']} complete, {counts['PARTIAL']} partial, {counts['MISSING']} missing"
if f"to {summary}." not in tracker:
    raise SystemExit(f"Update the assessment to {summary}.")
print(summary)
