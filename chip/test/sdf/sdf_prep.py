#!/usr/bin/env python3
"""Make a LibreLane SDF and its netlist simulable by Icarus Verilog.

    sdf_prep.py --netlist final/nl/x.nl.v --sdf final/sdf/<corner>/x.sdf
                --pick max|min --models <cell model .v files>
                --out-netlist gl_sdf.v --out-sdf gl.sdf --report prep.txt
                [--scale INSTANCE=FACTOR ...]

Icarus annotates IOPATHs but cannot take this SDF as it comes out of
OpenSTA. What this script changes, and why nothing is lost:

1. INTERCONNECT. `iverilog -ginterconnect` makes vvp abort (NULL handle in
   vpi_scan) on this design. Each INTERCONNECT with a non-zero delay becomes
   an explicit `sdf_ic` delay cell in the netlist, put between the net and
   the one load pin it times (or before the top-level output it times),
   with the interconnect delay as its IOPATH. Same delay, same pin.
2. SRAM output bus. OpenSTA writes `IOPATH A_CLK A_DOUT[i]` per bit, which
   the Icarus SDF parser rejects (and the syntax error stops the annotation
   of the rest of the file). The macro gets one `IOPATH A_CLK A_DOUT` with
   the smallest delay of the 16 bits, and each bit that is slower gets an
   `sdf_ic` cell on its output with the difference. Every bit keeps its
   own delay.
3. Names. Instance names that need escaping in Verilog (they hold `.` or
   `[`) are renamed to plain identifiers (every other character becomes
   `_`), in the netlist and the SDF alike, since the Icarus SDF parser
   mishandles `\\.` in hierarchical names.
4. COND. Icarus cannot select a delay by state: every IOPATH of the same
   pin pair lands on all its paths and the last one wins. The conditional
   and unconditional IOPATHs of a pin pair are folded into one, with the
   largest (--pick max) or smallest (--pick min) of them, per transition.
   The same pick chooses within each (min:typ:max) triple. max is the
   pessimistic choice for setup (slow and typical corners), min for hold
   (fast corner).
5. `()` (no value, e.g. the rise of RESET_B -> Q) takes the other value.
6. TIMINGCHECK entries are dropped and counted: Icarus has no timing checks.
7. The empty top-level CELL and the header triples with no typical value
   (VOLTAGE 1.080::1.080) are dropped; Icarus reports them as errors.

The report lists, per instance, every timing arc the cell model declares
that has no delay in the SDF, and every SDF entry with no instance: both
must be empty for the annotation to be complete.
"""
import argparse
import re
import sys
from collections import Counter, defaultdict

TOKEN = re.compile(r'\(|\)|"[^"]*"|(?:\\.|[^\s()\\])+')


def parse_sexpr(text):
    stack = [[]]
    for m in TOKEN.finditer(text):
        t = m.group(0)
        if t == '(':
            stack.append([])
        elif t == ')':
            last = stack.pop()
            stack[-1].append(last)
        else:
            stack[-1].append(t)
    assert len(stack) == 1, 'unbalanced SDF'
    return stack[0][0]


def split_path(s):
    """SDF hierarchical identifier -> (list of names, bit index or None).
    `\\x` is a literal x; unescaped `.` divides; unescaped [n] at the end
    is a bit select."""
    parts, cur, i, bit = [], '', 0, None
    while i < len(s):
        c = s[i]
        if c == '\\':
            cur += s[i + 1]
            i += 2
            continue
        if c == '.':
            parts.append(cur)
            cur = ''
        elif c == '[':
            j = s.index(']', i)
            bit = int(s[i + 1:j])
            i = j + 1
            continue
        else:
            cur += c
        i += 1
    parts.append(cur)
    return parts, bit


def triple(v, pick):
    """'(a:b:c)' list -> one float, or None for ()."""
    if not v:
        return None
    assert len(v) == 1
    nums = [float(x) for x in v[0].split(':') if x != '']
    return max(nums) if pick == 'max' else min(nums)


def fmt(x):
    return f'({x:.4f})'


# ---------------------------------------------------------------- netlist

class Netlist:
    INST = re.compile(r'^\s*([A-Za-z_][\w$]*)\s+(\\\S+|[A-Za-z_][\w$]*)\s*\((.*)\)\s*$', re.S)

    def __init__(self, text):
        # split into statements; `endmodule` has no ';'
        body, tail = text.rsplit('endmodule', 1)
        self.chunks = body.split(';')
        self.tail = 'endmodule' + tail
        self.insts = {}  # name -> [chunk index, type, [(pin, expr)]]
        self.order = []
        for k, ch in enumerate(self.chunks):
            m = self.INST.match(ch)
            if not m or m.group(1) in ('module', 'input', 'output', 'wire', 'inout', 'assign'):
                continue
            name = m.group(2).strip()
            if name.startswith('\\'):
                name = name[1:]
            self.insts[name] = [k, m.group(1), self.conns(m.group(3))]
            self.order.append(name)

    @staticmethod
    def conns(s):
        out = []
        i = 0
        while True:
            i = s.find('.', i)
            if i < 0:
                return out
            j = s.index('(', i)
            pin = s[i + 1:j].strip()
            # read to the matching ')' (escaped names end with whitespace)
            k, depth = j + 1, 1
            while depth:
                c = s[k]
                if c == '\\':
                    while not s[k].isspace():
                        k += 1
                    continue
                depth += c == '('
                depth -= c == ')'
                k += 1
            out.append([pin, s[j + 1:k - 1].strip()])
            i = k

    @staticmethod
    def concat(expr):
        e = expr.strip()
        if e.startswith('{'):
            return [x.strip() for x in e[1:-1].split(',')]
        return None


GROUP = 512


def ws(e):
    """An escaped identifier ends with whitespace."""
    return e + ' ' if '\\' in e else e


def vname(n):
    return '\\' + n + ' ' if re.search(r'[^\w$]', n) else n


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--netlist', required=True)
    ap.add_argument('--sdf', required=True)
    ap.add_argument('--pick', choices=['max', 'min'], required=True)
    ap.add_argument('--models', nargs='+', required=True)
    ap.add_argument('--out-netlist', required=True)
    ap.add_argument('--out-sdf', required=True)
    ap.add_argument('--report', required=True)
    ap.add_argument('--scale', action='append', default=[],
                    help='INSTANCE=FACTOR: multiply every delay of that instance (negative control)')
    ap.add_argument('--allow-missing', action='append', default=[],
                    help='CELLTYPE:IN->OUT, a model arc that may stay without delay (documented)')
    a = ap.parse_args()
    allowed = defaultdict(set)
    for x in a.allow_missing:
        t, arc = x.split(':')
        allowed[t].add(tuple(arc.split('->')))

    rep = []
    nl = Netlist(open(a.netlist).read())
    sdf = parse_sexpr(open(a.sdf).read())
    assert sdf[0] == 'DELAYFILE'

    # model arcs and output pins per cell type
    arcs = defaultdict(set)
    outs = defaultdict(set)
    for f in a.models:
        for m in re.finditer(r'^\s*module\s+(\w+)(.*?)endmodule', open(f).read(), re.S | re.M):
            for d in re.finditer(r'^\s*output\s+(?:wire\s+|reg\s+)?(?:\[[^\]]*\]\s*)?([\w\s,]+);', m.group(2), re.M):
                outs[m.group(1)].update(x.strip() for x in d.group(1).split(','))
            sp = re.search(r'specify(.*?)endspecify', m.group(2), re.S)
            if not sp:
                continue
            for p in re.finditer(r'\(\s*(?:(?:posedge|negedge)\s+)?(\w+)\s*[*=]>\s*\(?\s*(\w+)', sp.group(1)):
                arcs[m.group(1)].add((p.group(1), p.group(2)))

    # instance renames
    taken = set(nl.insts)
    rename = {}
    for n in nl.order:
        if re.search(r'[^\w$]', n):
            s = re.sub(r'[^\w$]', '_', n)
            while s in taken:
                s += '_r'
            taken.add(s)
            rename[n] = s
    rep.append(f'renamed instances: {len(rename)}')

    scale = {}
    for s in a.scale:
        inst, fac = s.rsplit('=', 1)
        scale[inst] = float(fac)

    cells = []      # (celltype, instance, [iopath lines])
    ics = []        # (src, dst, rise, fall)
    tchecks = 0
    stats = Counter()
    seen = Counter()
    for item in sdf[1:]:
        if not isinstance(item, list) or item[0] != 'CELL':
            continue
        ctype = inst = None
        paths = defaultdict(list)  # (inport, outport) -> [(r, f)]
        for sub in item[1:]:
            if sub[0] == 'CELLTYPE':
                ctype = sub[1].strip('"')
            elif sub[0] == 'INSTANCE':
                inst = sub[1] if len(sub) > 1 else None
            elif sub[0] == 'TIMINGCHECK':
                tchecks += len(sub) - 1
            elif sub[0] == 'DELAY':
                for absl in sub[1:]:
                    assert absl[0] == 'ABSOLUTE', absl[0]
                    for e in absl[1:]:
                        if e[0] == 'COND':
                            stats['cond iopath'] += 1
                            e = e[-1]
                        if len(e) == 4:  # one value for both transitions
                            e = e + [e[3]]
                        if e[0] == 'INTERCONNECT':
                            r, f = triple(e[3], a.pick), triple(e[4], a.pick)
                            ics.append((e[1], e[2], r, f))
                            continue
                        assert e[0] == 'IOPATH', e
                        inp = e[1] if isinstance(e[1], str) else ' '.join(e[1])
                        r, f = triple(e[3], a.pick), triple(e[4], a.pick)
                        if r is None:
                            r = f
                            stats['() filled'] += 1
                        if f is None:
                            f = r
                            stats['() filled'] += 1
                        paths[(inp, e[2])].append((r, f))
        if inst is None:
            assert not paths, 'top-level IOPATH'
            continue
        name = '.'.join(split_path(inst)[0])
        if name not in nl.insts:
            rep.append(f'SDF CELL WITHOUT INSTANCE: {name}')
            stats['sdf cell without instance'] += 1
            continue
        if nl.insts[name][1] != ctype:
            rep.append(f'CELLTYPE MISMATCH: {name} {ctype} {nl.insts[name][1]}')
            stats['celltype mismatch'] += 1
        seen[name] += 1
        fac = scale.get(name, 1.0)
        folded = {}
        for k, l in paths.items():
            agg = max if a.pick == 'max' else min
            folded[k] = (agg(x[0] for x in l) * fac, agg(x[1] for x in l) * fac)
            if len(l) > 1:
                stats['pin pairs folded from COND'] += 1
        cells.append((ctype, name, folded))

    for inst in scale:
        if inst not in seen:
            sys.exit(f'--scale: no SDF cell {inst}')

    # ---- rewire the netlist
    newwires, newics = [], []
    nic = 0

    def add_ic(src_net, dst_net, r, f, why):
        nonlocal nic
        nic += 1
        newics.append((src_net, dst_net, r, f))
        stats[why] += 1

    def conn_of(inst, pin, bit):
        """returns (getter, setter) of the net expression on that pin/bit."""
        c = next(x for x in nl.insts[inst][2] if x[0] == pin)
        cc = Netlist.concat(c[1])
        if cc is None:
            assert bit is None or True
            return c[1], lambda v: c.__setitem__(1, v)
        width = len(cc)
        idx = width - 1 - bit

        def setv(v):
            cc[idx] = v
            c[1] = '{' + ', '.join(ws(x) for x in cc) + '}'
        return cc[idx], setv

    # top-level outputs first: the net feeding the port gets a new name
    out_ic = [x for x in ics if len(split_path(x[1])[0]) == 1]
    for src, dst, r, f in out_ic:
        if max(r, f) <= 0:
            stats['interconnect zero (dropped)'] += 1
            continue
        parts, bit = split_path(dst)
        port = parts[0] + (f'[{bit}]' if bit is not None else '')
        drv = f'sdfo_{parts[0]}_{bit}'
        newwires.append(drv)
        hits = 0
        for n in nl.order:
            for c in nl.insts[n][2]:
                cc = Netlist.concat(c[1])
                if cc is None:
                    if c[1] == port:
                        c[1] = drv
                        hits += 1
                elif port in cc:
                    c[1] = '{' + ', '.join(ws(drv if x == port else x) for x in cc) + '}'
                    hits += 1
        assert hits, port
        add_ic(drv, port, r, f, 'interconnect to top-level output')

    for src, dst, r, f in ics:
        parts, bit = split_path(dst)
        if len(parts) == 1:
            continue
        if max(r, f) <= 0:
            stats['interconnect zero (dropped)'] += 1
            continue
        inst, pin = '.'.join(parts[:-1]), parts[-1]
        net, setv = conn_of(inst, pin, bit)
        w = f'sdfi_{nic}'
        newwires.append(w)
        setv(w)
        add_ic(net, w, r, f, 'interconnect to cell pin')

    # SRAM DOUT buses: one IOPATH (the fastest bit), the rest per bit
    for k, (ctype, name, folded) in enumerate(cells):
        bus = defaultdict(dict)
        for (i, o), v in list(folded.items()):
            m = re.fullmatch(r'(\w+)\[(\d+)\]', o)
            if m:
                bus[(i, m.group(1))][int(m.group(2))] = v
                del folded[(i, o)]
        for (i, o), bits in bus.items():
            br = min(v[0] for v in bits.values())
            bf = min(v[1] for v in bits.values())
            folded[(i, o)] = (br, bf)
            for b, (r, f) in sorted(bits.items()):
                if r - br <= 0 and f - bf <= 0:
                    continue
                net, setv = conn_of(name, o, b)
                w = f'sdfd_{nic}'
                newwires.append(w)
                setv(w)
                add_ic(w, net, r - br, f - bf, 'per-bit SRAM output delay cell')
            stats['bus IOPATH split'] += 1

    # ---- completeness
    missing = Counter()
    for ctype, name, folded in cells:
        have = set((i.split()[-1], o) for i, o in folded)
        need = arcs.get(ctype, set()) - allowed.get(ctype, set())
        for arc in sorted(need - have):
            missing[(ctype, arc)] += 1
            if missing[(ctype, arc)] <= 3:
                rep.append(f'ARC WITHOUT DELAY: {name} {ctype} {arc[0]}->{arc[1]}')
        extra = have - need
        for arc in extra:
            rep.append(f'SDF ARC NOT IN MODEL: {name} {ctype} {arc}')
            stats['sdf arc not in model'] += 1
    no_sdf = Counter(nl.insts[n][1] for n in nl.order if n not in seen)
    for t, c in sorted(no_sdf.items()):
        rep.append(f'instances without SDF: {t} x{c}' + (
            '  (model has timing arcs!)' if arcs.get(t) else '  (no timing arcs in the model)'))
        if arcs.get(t):
            stats['instances with arcs but no SDF'] += c
    for (t, arc), c in sorted(missing.items()):
        rep.append(f'arc without delay: {t} {arc[0]}->{arc[1]} x{c}')
        stats['arcs without delay'] += c

    # ---- write netlist
    # Fill, decap and antenna cells have no function and no timing: they
    # are left out of the simulation netlist.
    #
    # Icarus finds each SDF instance by scanning every instance of its
    # scope, so annotating ~100,000 cells in one flat module takes hours.
    # The cells are therefore put in groups of GROUP, each group a module
    # of its own whose ports are the nets its cells touch (output when a
    # cell of the group drives the net). The SDF names them g<k>.<cell>.
    # Connectivity, cells and delays are unchanged.
    phys = re.compile(r'_(fill|decap|antennanp)(_\d+)?$')
    dropped = Counter()
    for n in nl.order:
        k, t, cs = nl.insts[n]
        nl.chunks[k] = ''
        if phys.search(t):
            dropped[t] += 1
    for t, c in sorted(dropped.items()):
        rep.append(f'removed from the simulation netlist (no function, no timing): {t} x{c}')
    allc = [(nl.insts[n][1], re.sub(r'[^\w$]', '_', n) if n in rename else n, nl.insts[n][2])
            for n in nl.order if not phys.search(nl.insts[n][1])]
    rename_sdf = {}
    for j, (src, dst, r, f) in enumerate(newics):
        allc.append(('sdf_ic', f'sdfic_{j}', [['A', src], ['Y', dst]]))
    outs['sdf_ic'] = {'Y'}
    gmods, ginsts = [], []
    for g in range(0, len(allc), GROUP):
        grp = allc[g:g + GROUP]
        gi = g // GROUP
        drv = set()
        for t, nm, cs in grp:
            for p, e in cs:
                if p in outs[t]:
                    drv.update(Netlist.concat(e) or [e])
        ins, ous, loc = [], [], {}

        def local(e):
            if e not in loc:
                if e in drv:
                    loc[e] = f'o{len(ous)}'
                    ous.append(e)
                else:
                    loc[e] = f'i{len(ins)}'
                    ins.append(e)
            return loc[e]
        body = []
        for t, nm, cs in grp:
            conns = []
            for p, e in cs:
                cc = Netlist.concat(e)
                v = '{' + ', '.join(local(x) for x in cc) + '}' if cc is not None else local(e)
                conns.append(f'.{p}({v})')
            body.append(f'  {t} {nm} ({", ".join(conns)});')
            rename_sdf[nm] = f'g{gi}.{nm}'
        # scalar ports: Icarus then merges each port with its net (a vector
        # port would wake every part select of it at each change)
        ports = [f'input i{j}' for j in range(len(ins))] + [f'output o{j}' for j in range(len(ous))]
        gmods.append(f'module sdf_grp_{gi} ({", ".join(ports)});\n' + '\n'.join(body) + '\nendmodule\n')
        pc = [f'.i{j}({ws(x)})' for j, x in enumerate(ins)] + [f'.o{j}({ws(x)})' for j, x in enumerate(ous)]
        ginsts.append(f' sdf_grp_{gi} g{gi} ({", ".join(pc)});')
    first = min(v[0] for v in nl.insts.values())
    nl.chunks[first] = ''.join(f'\n wire {w}' + ';' for w in newwires)
    text = ';'.join(c for c in nl.chunks if c.strip() or c is nl.chunks[0]).rstrip()
    text += ';\n' + '\n'.join(ginsts) + '\n' + nl.tail
    with open(a.out_netlist, 'w') as f:
        f.write('// generated by chip/test/sdf/sdf_prep.py from ' + a.netlist + '\n')
        f.write(text)
        f.write('''
`timescale 1ns/1ps
// Explicit delay of one interconnect (or of one SRAM output bit above the
// fastest): its delay comes from the SDF.
`celldefine
module sdf_ic (input A, output Y);
  buf (Y, A);
  specify
    (A => Y) = 0;
  endspecify
endmodule
`endcelldefine
''')
        f.write(''.join(gmods))
    stats['cell groups'] = len(gmods)

    # ---- write SDF
    o = ['(DELAYFILE', ' (SDFVERSION "3.0")', ' (DESIGN "tt_um_marcantoinem_ferisc")',
         f' (PROGRAM "sdf_prep.py --pick {a.pick} from {a.sdf}")', ' (DIVIDER .)', ' (TIMESCALE 1ns)']
    for ctype, name, folded in cells:
        if not folded:
            continue
        nm = rename.get(name, name)
        o.append(f' (CELL (CELLTYPE "{ctype}") (INSTANCE {rename_sdf[nm]})\n  (DELAY (ABSOLUTE')
        for (i, op), (r, f) in folded.items():
            ip = i if ' ' not in i else '(' + i + ')'
            o.append(f'   (IOPATH {ip} {op} {fmt(r)} {fmt(f)})')
        o.append(' )))')
    for j, (src, dst, r, f) in enumerate(newics):
        o.append(f' (CELL (CELLTYPE "sdf_ic") (INSTANCE {rename_sdf[f"sdfic_{j}"]}) (DELAY (ABSOLUTE (IOPATH A Y {fmt(r)} {fmt(f)}))))')
    o.append(')')
    open(a.out_sdf, 'w').write('\n'.join(o) + '\n')

    stats['sdf cells'] = len(cells)
    stats['interconnects in SDF'] = len(ics)
    stats['sdf_ic cells added'] = nic
    stats['timing checks dropped (Icarus has none)'] = tchecks
    stats['netlist instances'] = len(nl.order)
    for s in a.scale:
        rep.append(f'SCALED (negative control): {s}')
    head = [f'{k}: {v}' for k, v in sorted(stats.items())]
    open(a.report, 'w').write('\n'.join(head + rep) + '\n')
    print('\n'.join(head))
    bad = stats['sdf cell without instance'] + stats['celltype mismatch'] + \
        stats['sdf arc not in model'] + stats['instances with arcs but no SDF'] + stats['arcs without delay']
    if bad:
        print(f'INCOMPLETE ANNOTATION: see {a.report}', file=sys.stderr)
        sys.exit(1)


if __name__ == '__main__':
    main()
