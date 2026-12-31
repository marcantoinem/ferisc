#!/usr/bin/env python3
"""Mutation testing of the RTL: how many small bugs do the tests catch?

Each mutant is the Spade source with ONE small change (a comparison turned
around, `&&` for `||`, a constant off by one, a negation dropped, ...). The
script builds it and runs the chip tests (chip/harness/tests/coder.rs, chip/harness/tests/protocols/,
ethernet/, integration/, which drive the whole chip in Verilator). A
mutant the tests reject is "killed"; one they accept "survives" and points
at behaviour no test looks at (or at a change that does not change the
behaviour). Mutants the compiler rejects do not count.

Run it in a scratch copy of the repository, never in your working tree:

    cp -a . /tmp/ferisc-mut && cd /tmp/ferisc-mut
    nix develop .#sim -c python3 chip/formal/mutate.py --count 150 --seed 1

Results go to mutation/results.jsonl (one line per mutant, so a run can be
stopped and resumed) and mutation/report.md.
"""
import argparse
import json
import random
import signal
import re
import subprocess
import sys
import time
from pathlib import Path

# Paths are relative to the repository, the folder this script runs from.
ROOT = Path.cwd()
# The chip RTL. fpga.spade (the FPGA board wrapper) is not under test.
FILES = sorted(str(f.relative_to(ROOT)) for f in (ROOT / "chip/src").rglob("*.spade") if f.name != "fpga.spade")
TESTS = ["coder", "shared_clock", "protocols", "ethernet", "integration"]  # fastest first
PROOFS = ["bits", "crc", "fifo", "fifo_latch", "isa", "core", "deadline", "host", "coder"]  # chip/formal/*.sby, with --formal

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
            if not s or s.startswith(("use ", "mod ", "pub mod ", "#")):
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


def prove(root, timeout):
    """Runs the formal proofs on the mutant (`make formal` without make)."""
    sv = (root / "chip/build/spade.sv").read_text()
    (root / "chip/sv/ferisc.sv").write_text(sv)
    fifo = re.search(r"module (\\ferisc::fifo::fifo_held\[\d+\])", sv)
    if fifo:
        (root / "chip/formal/fifo_held.vh").write_text(f"`define FIFO_HELD {fifo.group(1)}\n")
    for proof in PROOFS:
        code, log = run(["sby", "-f", f"{proof}.sby"], root / "chip/formal", timeout)
        # sby: 2 = an assertion fails, 4 = the induction no longer holds.
        if code in (2, 4):
            return "killed", f"proof {proof}", log
        if code != 0:
            return "survived", f"proof {proof} did not run ({code})", log
    return "survived", None, ""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--count", type=int, default=150)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--timeout", type=int, default=900, help="seconds per test run")
    ap.add_argument("--formal", action="store_true",
                    help="also run the formal proofs on mutants the tests miss")
    ap.add_argument("--recheck", action="store_true",
                    help="test the survivors of an earlier run again (with --formal)")
    ap.add_argument("--max-seconds", type=int, default=0,
                    help="stop between mutants after this long (resume later)")
    args = ap.parse_args()
    # Killed from outside: leave the source as it was (the `finally` below).
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    root = Path.cwd()
    outdir = root / "mutation"
    outdir.mkdir(exist_ok=True)
    results_path = outdir / "results.jsonl"
    done = {}
    if results_path.exists():
        for l in results_path.read_text().splitlines():
            r = json.loads(l)
            done[r["id"]] = r

    if args.recheck:
        done = {k: r for k, r in done.items()
                if r["status"] != "survived" or r.get("formal") == args.formal}

    all_sites = sites(root)
    random.Random(args.seed).shuffle(all_sites)
    chosen = all_sites[:args.count]
    print(f"{len(all_sites)} mutation sites, testing {len(chosen)}", flush=True)

    started = time.time()
    for k, mut in enumerate(chosen):
        mid = f'{mut["file"]}:{mut["line"]}:{mut["col"]}:{mut["op"]}'
        if mid in done:
            continue
        if args.max_seconds and time.time() - started > args.max_seconds:
            print("time is up, run again to resume", flush=True)
            break
        path = root / mut["file"]
        original = path.read_text()
        t0 = time.time()
        try:
            text = apply(root, mut, original)
            code, log = run(["swim", "build"], root / "chip", 600)
            if code != 0:
                status, test = "invalid", None
            else:
                status, test = "survived", None
                for t in TESTS:
                    code, log = run(["cargo", "test", "-q", "--test", t], root / "software", args.timeout)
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
                if status == "survived" and args.formal:
                    status, test, log = prove(root, args.timeout)
        finally:
            path.write_text(original)
        r = dict(id=mid, file=mut["file"], line=mut["line"], op=mut["op"],
                 old=mut["old"], new=mut["new"], text=text, status=status,
                 test=test, seconds=round(time.time() - t0), formal=args.formal,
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
             f"({100 * len(killed) / max(1, len(valid)):.1f} %)**, "
             f"{sum((r['test'] or '').startswith('proof') for r in killed)} of them "
             "by a formal proof only.", "",
             "| File | Valid | Killed |", "|---|---|---|"]
    for f in FILES:
        v = [r for r in valid if r["file"] == f]
        if v:
            lines.append(f"| {f} | {len(v)} | {sum(r['status'] == 'killed' for r in v)} |")
    lines += ["", "## Survivors", "", "| Where | Change | Line after the change |", "|---|---|---|"]
    for r in valid:
        if r["status"] == "survived":
            text = r["text"].replace("|", "\\|")
            lines.append(f"| {r['file']}:{r['line']} | `{r['old']}` -> `{r['new']}` | `{text}` |")
    (outdir / "report.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines[:3]))


if __name__ == "__main__":
    sys.exit(main())
