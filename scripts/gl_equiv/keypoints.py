"""Key points of the netlist-vs-RTL equivalence check (run.sh).

    keypoints.py gold.il gate.il gold_cut.il gate_cut.il keypoints.json blacklist.txt
    keypoints.py --summary keypoints.json status.txt

Each register (flip-flop, or latch turned into a register by latches.v)
of the RTL ("gold") is paired with one of the netlist ("gate"), by the
RTL names that the netlist kept (or, failing that, by the name of a
neighbouring cell, or by elimination on the same clock and reset). The
two state machines that synthesis re-encodes one-hot are re-encoded the
same way in the RTL first (run.sh runs Yosys's fsm pass), so their bits
pair by name too. Each pair is then cut: its output becomes
an input KP.<name>.q of both designs, and its inputs (D, clock, reset)
outputs KP.<name>.<kind>.<pin>. The SRAM macros are cut the same way.
What is left between the cuts is combinational logic, and equiv_simple
proves every cut output equal in both designs, for all values of the cut
inputs.

A wrong pair can only make the proof fail, never pass: the pairing is a
guess, the proof decides. Registers left unpaired, if any, stay
registers, and equiv_induct relates them by induction, assuming the pairs
hold.
"""
import re, sys, json

if sys.argv[1] == '--summary':
    report = json.load(open(sys.argv[2]))
    status = open(sys.argv[3]).read()
    total = re.search(r'Found (\d+) \$equiv cells', status)
    proven = re.search(r'Of those cells (\d+) are proven and (\d+) are unproven', status)
    total = int(total.group(1)) if total else 0
    done, left = (int(proven.group(1)), int(proven.group(2))) if proven else (total, 0)
    print('registers: %d in the RTL, %d in the netlist, %d paired (%d stored inverted), %d left to induction'
          % (report['gold_registers'], report['gate_registers'], report['matched'], report['inverted'], len(report['gold_unmatched'])))
    print('compare points: %d, proven %d, unproven %d' % (total, done, left))
    if left or not total:
        print('NOT EQUIVALENT (or not proven): see check.log')
        sys.exit(1)
    print('EQUIVALENT')
    sys.exit(0)

SRAM = {'A_CLK':1,'A_MEN':1,'A_WEN':1,'A_REN':1,'A_ADDR':8,'A_DIN':16,'A_DLY':1,'A_DOUT':16,'A_BM':16,
        'A_BIST_CLK':1,'A_BIST_EN':1,'A_BIST_MEN':1,'A_BIST_WEN':1,'A_BIST_REN':1,'A_BIST_ADDR':8,'A_BIST_DIN':16,'A_BIST_BM':16}
FF = {'$_DFF_P_':'C D'.split(), '$_DFF_N_':'C D'.split(), '$_FF_':['D']}
for _c in 'PN':
    for _r in 'PN':
        for _v in '01':
            FF['$_DFF_%s%s%s_' % (_c, _r, _v)] = 'C D R'.split()

def parse(path, top):
    lines = open(path).read().split('\n')
    mod = None; cells = []; connects = []; wires = {}; cur = None; maxport = 0
    for i, l in enumerate(lines):
        s = l.strip()
        if s.startswith('module '):
            mod = s == 'module \\' + top
            continue
        if s == 'end' and cur is None and mod:
            top_end = i
            mod = False
            continue
        if not mod:
            continue
        if s.startswith('wire '):
            t = s.split(); name = t[-1]
            wires[name] = t
            if 'input' in t or 'output' in t:
                k = t.index('input') if 'input' in t else t.index('output')
                maxport = max(maxport, int(t[k+1]))
        elif s.startswith('cell '):
            t = s.split(); start = i
            while start > 0 and lines[start - 1].strip().startswith('attribute '):
                start -= 1
            cur = {'type': t[1], 'name': t[2], 'start': start, 'conn': {}}
        elif cur and s.startswith('connect '):
            _, port, sig = s.split(' ', 2); cur['conn'][port[1:]] = sig
        elif cur and s == 'end':
            cur['end'] = i; cells.append(cur); cur = None
        elif cur is None and s.startswith('connect '):
            _, a, b = s.split(' ', 2); connects.append((a, b))
    return lines, cells, connects, wires, maxport, top_end

def classes(cells, connects, ports=()):
    par = {}
    def f(x):
        while par.setdefault(x, x) != x:
            par[x] = par[par[x]]; x = par[x]
        return x
    for a, b in connects:
        if a.startswith('\\') and b.startswith('\\') and ' ' not in a and ' ' not in b:
            par[f(a)] = f(b)
        elif a in ports and b.startswith('{') and b.endswith('}'):
            # A port as a concatenation of single-bit wires, MSB first:
            # each bit gets the name port[k], the netlist's own spelling.
            bits = b[1:-1].split()
            if all(x.startswith('\\') for x in bits):
                for k, x in enumerate(reversed(bits)):
                    par[f('%s[%d]' % (a, k))] = f(x)
    groups = {}
    for n in list(par): groups.setdefault(f(n), set()).add(n)
    get = lambda sig: groups.get(f(sig), {sig}) if ' ' not in sig else {sig}
    get.root = lambda sig: f(sig) if ' ' not in sig else sig
    return get

def regs(cells, cls):
    out = []
    for c in cells:
        if c['type'] in FF:
            q = c['conn']['Q']
            names = {n for n in cls(q) if n.startswith('\\')}
            out.append((c, names))
    return out

gold, gate = parse(sys.argv[1], 'gold'), parse(sys.argv[2], 'gate')
gcls = classes(gold[1], gold[2], {n for n, t in gold[3].items() if 'output' in t or 'input' in t})
greg = regs(gold[1], gcls)
treg = regs(gate[1], classes(gate[1], gate[2], {n for n, t in gate[3].items() if 'output' in t or 'input' in t}))
gname = {}
for i, (c, names) in enumerate(greg):
    for n in names: gname[n] = i
pairs = {}; unmatched_gate = []; clash = []
for j, (c, names) in enumerate(treg):
    hits = sorted({gname[n] for n in names if n in gname})
    if len(hits) == 1:
        common = sorted(n for n in names if n in greg[hits[0]][1])
        pairs.setdefault(hits[0], []).append((j, common[0]))
    elif not hits: unmatched_gate.append(j)
    else: clash.append((j, hits))
# Registers that synthesis stored inverted (a reset value of 1 on a cell
# that only resets to 0): the gate register's name is that of an inverter
# output in the gold design, whose input is a gold register.
gold_q_root = {gcls.root(c['conn']['Q']): i for i, (c, _) in enumerate(greg)}
not_of = {}
for c in gold[1]:
    if c['type'] == '$_NOT_':
        not_of[gcls.root(c['conn']['Y'])] = gcls.root(c['conn']['A'])
matched_gold = set(pairs)
inverted = {}
# Registers named after a mux or gate next to them: the gate register's
# name is, in the gold design, the output of a cell that reads exactly one
# unmatched gold register. A guess only: the proof decides.
drives = {}
for c in gold[1]:
    if c['type'] in ('$_MUX_', '$_AND_', '$_OR_', '$_XOR_', '$_NOT_', '$_ANDNOT_', '$_ORNOT_'):
        ins = [gcls.root(v) for k, v in c['conn'].items() if k != 'Y']
        drives[gcls.root(c['conn']['Y'])] = ins
for j in list(unmatched_gate):
    for n in sorted(treg[j][1]):
        cand = [gold_q_root[r] for r in drives.get(gcls.root(n), []) if r in gold_q_root and gold_q_root[r] not in matched_gold]
        if len(cand) == 1:
            i = cand[0]
            pairs[i] = [(j, sorted(greg[i][1])[0] if greg[i][1] else greg[i][0]['conn']['Q'])]
            matched_gold.add(i)
            unmatched_gate.remove(j)
            break
for j in list(unmatched_gate):
    for n in sorted(treg[j][1]):
        src = not_of.get(gcls.root(n))
        i = gold_q_root.get(src) if src else None
        if i is not None and i not in matched_gold:
            pairs[i] = [(j, sorted(greg[i][1])[0] if greg[i][1] else greg[i][0]['conn']['Q'])]
            inverted[j] = i
            matched_gold.add(i)
            unmatched_gate.remove(j)
            break
# Last, by elimination: a gate register that synthesis renamed (no RTL
# name left) and the one unmatched gold register on the same clock and
# reset. Stored inverted when the reset values differ (a set flop of the
# RTL on a cell that only resets: the one-hot bit of an FSM's reset state).
RESET = {'$_DFF_PP0_': 0, '$_DFF_PN0_': 0, '$_DFF_NP0_': 0, '$_DFF_NN0_': 0,
         '$_DFF_PP1_': 1, '$_DFF_PN1_': 1, '$_DFF_NP1_': 1, '$_DFF_NN1_': 1}
def ports(c):
    return tuple(c['conn'].get(p) for p in ('C', 'R', 'S'))
for j in list(unmatched_gate):
    tc = treg[j][0]
    cand = [i for i, (c, _) in enumerate(greg)
            if i not in matched_gold and ports(c) == ports(tc) and c['type'] in RESET and tc['type'] in RESET]
    if len(cand) != 1: continue
    i = cand[0]
    pairs[i] = [(j, sorted(greg[i][1])[0] if greg[i][1] else greg[i][0]['conn']['Q'])]
    if RESET[greg[i][0]['type']] != RESET[tc['type']]:
        inverted[j] = i
    matched_gold.add(i)
    unmatched_gate.remove(j)
canon_g, canon_t = {}, {}
dup = []
for i, lst in pairs.items():
    if len(lst) > 1: dup.append((i, lst))
    for k, (j, name) in enumerate(lst):
        canon_g[i] = name
        canon_t[j] = name if k == 0 else name + '#dup%d' % k
report = {
    'gold_registers': len(greg), 'gate_registers': len(treg), 'matched': len(canon_g),
    'gold_unmatched': [sorted(greg[i][1])[:3] or [greg[i][0]['conn']['Q']] for i in range(len(greg)) if i not in canon_g],
    'gate_unmatched': [sorted(treg[j][1])[:3] or [treg[j][0]['conn']['Q']] for j in unmatched_gate],
    'gate_clash': [(sorted(treg[j][1])[:3], h) for j, h in clash],
    'gate_duplicates': [(sorted(greg[i][1])[:2], [n for _, n in l]) for i, l in dup],
    'inverted': len(inverted),
}

def kind_of(t):
    return {'$_DFF_P_': 'pos', '$_DFF_N_': 'neg', '$_FF_': 'latch'}.get(t, t[1:].strip('_'))

def cut(design, reglist, canon, side, path, inv={}):
    lines, cells, connects, wires, maxport, top_end = design
    drop = set(); add = []; port = [maxport]
    def newwire(name, width, direction):
        port[0] += 1
        add.append('  wire width %d %s %d %s' % (width, direction, port[0], name))
    for k, (c, names) in enumerate(reglist):
        base = canon.get(k)
        if base is None:
            continue  # left sequential: equiv_induct relates it
        base = '\\KP.' + base.lstrip('\\')
        drop.update(range(c['start'], c['end'] + 1))
        newwire(base + '.q', 1, 'input')
        def through(a, y):
            if k in inv:
                add.extend(['  cell $_NOT_ $kp_not_%d' % len(add), '    connect \\A %s' % a, '    connect \\Y %s' % y, '  end'])
            else:
                add.append('  connect %s %s' % (y, a))
        through(base + '.q', c['conn']['Q'])
        # An inverted pair is named after the gold cell, on both sides.
        kind = kind_of(greg[inv[k]][0]['type'] if k in inv else c['type'])
        for p in FF[c['type']]:
            newwire('%s.%s.%s' % (base, kind, p), 1, 'output')
            if p == 'D':
                through(c['conn'][p], '%s.%s.%s' % (base, kind, p))
            else:
                add.append('  connect %s.%s.%s %s' % (base, kind, p, c['conn'][p]))
    for c in cells:
        if c['type'].startswith('\\RM_IHPSG13'):
            drop.update(range(c['start'], c['end'] + 1))
            base = '\\KP.' + c['name'].lstrip('\\')
            for p, w in SRAM.items():
                if p not in c['conn']: continue
                if p == 'A_DOUT':
                    newwire(base + '.' + p, w, 'input'); add.append('  connect %s %s' % (c['conn'][p], base + '.' + p))
                else:
                    newwire(base + '.' + p, w, 'output'); add.append('  connect %s %s' % (base + '.' + p, c['conn'][p]))
    out = []
    last_end = top_end
    for i, l in enumerate(lines):
        if i in drop: continue
        if i == last_end:
            out.extend(add)
        out.append(l)
    open(path, 'w').write('\n'.join(out))

cut(gold, greg, canon_g, 'gold', sys.argv[3])
cut(gate, treg, canon_t, 'gate', sys.argv[4], inverted)
json.dump(report, open(sys.argv[5], 'w'), indent=1)

# Only the cut ports are matched by name: internal names may well denote
# different nets in the two designs.
names = set()
for path in sys.argv[3:5]:
    for l in open(path):
        t = l.split()
        if t[:1] == ['wire'] and 'input' not in t and 'output' not in t and t[-1].startswith('\\'):
            names.add(t[-1][1:])
open(sys.argv[6], 'w').write('\n'.join(sorted(names)) + '\n')
print({k: (v if isinstance(v, int) else len(v)) for k, v in report.items()})
