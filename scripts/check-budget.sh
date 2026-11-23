#!/usr/bin/env bash
# budgets from v4.11: window closed 25 MiB, window open 150 MiB. Current budgets +10%.
python3 - <<'PY'
import os
def pss(p):
    try:
        with open(f'/proc/{p}/smaps_rollup') as f:
            for l in f:
                if l.startswith('Pss:'): return int(l.split()[1])
    except: return 0
def pids(name):
    return [int(d) for d in os.listdir('/proc') if d.isdigit() and os.path.exists(f'/proc/{d}/comm') and open(f'/proc/{d}/comm').read().strip()==name]
trimd=sum(pss(p) for p in pids('trimd')); tg=sum(pss(p) for p in pids('trim-gui'))
wk=[p for p in (int(d) for d in os.listdir('/proc') if d.isdigit()) if os.path.exists(f'/proc/{p}/comm') and 'webkit' in open(f'/proc/{p}/comm').read().lower()]
print('trimd',trimd//1024,'trim-gui',tg//1024,'webkit',sum(pss(p) for p in wk)//1024,'total',(trimd+tg+sum(pss(p) for p in wk))//1024)
PY
