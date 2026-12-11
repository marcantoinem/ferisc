#!/usr/bin/env python3
"""Mutation testing of the RTL: how many small bugs do the tests catch?

Each mutant is the Spade source with ONE small change (a comparison turned
around, `&&` for `||`, a constant off by one, a negation dropped, ...). The
script builds it and runs the chip tests (tests/coder.rs, protocols.rs,
ethernet.rs, integration.rs, which drive the whole chip in Verilator). A
mutant the tests reject is "killed"; one they accept "survives" and points
at behaviour no test looks at (or at a change that does not change the
behaviour). Mutants the compiler rejects do not count.

Run it in a scratch copy of the repository, never in your working tree:

    cp -a . /tmp/ferisc-mut && cd /tmp/ferisc-mut
    nix develop .#sim -c python3 scripts/mutate.py --count 150 --seed 1

Results go to mutation/results.jsonl (one line per mutant, so a run can be
stopped and resumed) and mutation/report.md.
"""
import argparse
import json
import random
import re
import subprocess
import sys
import time
from pathlib import Path

# The chip RTL. fpga.spade (the FPGA board wrapper) is not under test.
FILES = ["src/core.spade", "src/sm.spade", "src/fifo.spade", "src/ram.spade",
         "src/host.spade", "src/bits.spade", "src/main.spade"]
TESTS = ["coder", "protocols", "ethernet", "integration"]  # fastest first

# (name, pattern, replacement). Patterns need spaces or word boundaries
# around them so they never hit generics (uint<32>), shifts or arrows.
OPERATORS = [
    ("eq->ne", r"(?<=\s)==(?=\s)", "!="),
    ("ne->eq", r"(?<=\s)!=(?=\s)", "=="),
    ("and->or", r"(?<=\s)&&(?=\s)", "||"),
    ("or->and", r"(?<=\s)\|\|(?=\s)", "&&"),
    ("lt->le", r"(?<=\s)<(?=\s)", "<="),
    ("le->lt", r"(?<=\s)<=(?=\s)", "<"),
    ("gt->ge", r"(?<=\s)>(?=\s)", ">="),
    ("ge->gt", r"(?<=\s)>=(?=\s)", ">"),
    ("band->bor", r"(?<=\s)&(?=\s)", "|"),
    ("bor->band", r"(?<=\s)\|(?=\s)", "&"),
    ("xor->or", r"(?<=\s)\^(?=\s)", "|"),
    ("add->sub", r"(?<=\s)\+\.(?=\s)", "-."),
    ("sub->add", r"(?<=\s)-\.(?=\s)", "+."),
    ("add->sub", r"(?<=\s)\+(?=\s)", "-"),
    ("not-drop", r"!(?=[A-Za-z_(])", ""),
    ("true->false", r"\btrue\b", "false"),
    ("false->true", r"\bfalse\b", "true"),
]
LITERAL = re.compile(r"\b(\d+)([ui]\d+)\b")


def code_part(line):
    """The line up to its comment, so comments are never mutated."""
    i = line.find("//")
    return line if i < 0 else line[:i]


def sites(root):
    out = []
    for f in FILES:
        lines = (root / f).read_text().splitlines(keepends=True)
        for n, line in enumerate(lines):
            code = code_part(line)
            s = code.strip()
            if not s or s.startswith(("use ", "mod ", "#")):
                continue
            for name, pat, rep in OPERATORS:
                for m in re.finditer(pat, code):
                    out.append(dict(file=f, line=n + 1, col=m.start(), end=m.end(),
                                    op=name, new=rep, old=m.group(0)))
            for m in LITERAL.finditer(code):
                v = int(m.group(1))
                new = f"{v ^ 1}{m.group(2)}"  # flip the lowest bit
                out.append(dict(file=f, line=n + 1, col=m.start(), end=m.end(),
                                op="const^1", new=new, old=m.group(0)))
    return out


def apply(root, mut, original):
    lines = original.splitlines(keepends=True)
    line = lines[mut["line"] - 1]
    lines[mut["line"] - 1] = line[:mut["col"]] + mut["new"] + line[mut["end"]:]
    (root / mut["file"]).write_text("".join(lines))
    return lines[mut["line"] - 1].strip()


def run(cmd, root, timeout):
    try:
        p = subprocess.run(cmd, cwd=root, capture_output=True, text=True, timeout=timeout)
        return p.returncode, p.stderr + p.stdout
    except subprocess.TimeoutExpired:
        return None, "timeout"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--count", type=int, default=150)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--timeout", type=int, default=900, help="seconds per test run")
    args = ap.parse_args()
    root = Path.cwd()
    outdir = root / "mutation"
    outdir.mkdir(exist_ok=True)
    results_path = outdir / "results.jsonl"
    done = {}
    if results_path.exists():
        for l in results_path.read_text().splitlines():
            r = json.loads(l)
            done[r["id"]] = r

    all_sites = sites(root)
    random.Random(args.seed).shuffle(all_sites)
    chosen = all_sites[:args.count]
    print(f"{len(all_sites)} mutation sites, testing {len(chosen)}", flush=True)

    for k, mut in enumerate(chosen):
        mid = f'{mut["file"]}:{mut["line"]}:{mut["col"]}:{mut["op"]}'
        if mid in done:
            continue
        path = root / mut["file"]
        original = path.read_text()
        t0 = time.time()
        try:
            text = apply(root, mut, original)
            code, log = run(["swim", "build"], root, 600)
            if code != 0:
                status, test = "invalid", None
            else:
                status, test = "survived", None
                for t in TESTS:
                    code, log = run(["cargo", "test", "-q", "--test", t], root, args.timeout)
                    if code is None:
                        status, test = "killed", f"{t} (timeout)"
                        break
                    if code != 0:
                        # A Verilator error is the build failing, not a test.
                        if "Failed to build or retrieve verilator" in log or (
                                "test result" not in log and "panicked" not in log):
                            status, test = "invalid", f"{t} (no model)"
                        else:
                            status, test = "killed", t
                        break
        finally:
            path.write_text(original)
        r = dict(id=mid, file=mut["file"], line=mut["line"], op=mut["op"],
                 old=mut["old"], new=mut["new"], text=text, status=status,
                 test=test, seconds=round(time.time() - t0),
                 log=log[-600:] if status != "survived" else "")
        with results_path.open("a") as fp:
            fp.write(json.dumps(r) + "\n")
        done[mid] = r
        print(f"[{k + 1}/{len(chosen)}] {status:8} {mid} {test or ''} ({r['seconds']} s)", flush=True)

    # Report.
    rs = [done[f'{m["file"]}:{m["line"]}:{m["col"]}:{m["op"]}'] for m in chosen
          if f'{m["file"]}:{m["line"]}:{m["col"]}:{m["op"]}' in done]
    valid = [r for r in rs if r["status"] != "invalid"]
    killed = [r for r in valid if r["status"] == "killed"]
    lines = ["# Mutation testing of the RTL", "",
             f"{len(rs)} mutants, {len(rs) - len(valid)} rejected by the compiler, "
             f"{len(valid)} valid: **{len(killed)} killed "
             f"({100 * len(killed) / max(1, len(valid)):.1f} %)**.", "",
             "| File | Valid | Killed |", "|---|---|---|"]
    for f in FILES:
        v = [r for r in valid if r["file"] == f]
        if v:
            lines.append(f"| {f} | {len(v)} | {sum(r['status'] == 'killed' for r in v)} |")
    lines += ["", "## Survivors", "", "| Where | Change | Line after the change |", "|---|---|---|"]
    for r in valid:
        if r["status"] == "survived":
            lines.append(f"| {r['file']}:{r['line']} | `{r['old']}` -> `{r['new']}` | `{r['text']}` |")
    (outdir / "report.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines[:3]))


if __name__ == "__main__":
    sys.exit(main())
