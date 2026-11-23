#!/usr/bin/env bash
# samples trimd, trim-gui, webkit processes every 5s for 5 min: pss, rss, cpu, wakeups
dur=${1:-300}
out=${2:-/tmp/measure.txt}
{
echo "state,ts,trimd_pss,trimd_rss,trimd_cpu,trimd_wak,trim_gui_pss,trim_gui_rss,trim_gui_cpu,trim_gui_wak,webkit_pss,webkit_rss,webkit_cpu,webkit_wak,total_pss,total_cpu"
snap() {
  python3 - "$1" "$2" <<'PY'
import os,sys
state=sys.argv[1]; ts=int(sys.argv[2])
def pids(name, pat=False):
    out=[]
    for d in os.listdir('/proc'):
        if not d.isdigit(): continue
        try:
            if pat:
                with open(f'/proc/{d}/cmdline','rb') as f: cmd=f.read().decode(errors='ignore').lower()
                if name in cmd: out.append(int(d))
            else:
                if open(f'/proc/{d}/comm').read().strip()==name: out.append(int(d))
        except: pass
    return out
def stat(pid, field):
    try:
        parts=open(f'/proc/{pid}/stat').read().split()
        return parts
    except: return None
def pss(pid):
    try:
        with open(f'/proc/{pid}/smaps_rollup') as f:
            for l in f:
                if l.startswith('Pss:'): return int(l.split()[1])
    except: pass
    return 0
def rss(pid):
    try:
        with open(f'/proc/{pid}/statm') as f: return int(f.read().split()[1])*4096//1024
    except: return 0
def cpu_pct(pid, st, field_idx):
    # cpu pct of one core: utime+stime over total jiffies since last, approx via cputime delta
    return 0
def wak(pid):
    try:
        with open(f'/proc/{pid}/status') as f:
            v=0
            for l in f:
                if l.startswith(('voluntary_ctxt_switches','nonvoluntary_ctxt_switches')):
                    v+=int(l.split()[1])
            return v
    except: return 0
def cpu_total(pid):
    try:
        with open(f'/proc/{pid}/stat') as f:
            parts=f.read().split()
            hz=os.sysconf('SC_CLK_TCK')
            return (int(parts[13])+int(parts[14]))/hz
    except: return 0
td=pids('trimd'); tg=pids('trim-gui',pat=True); wk=pids('WebKitWebProcess',pat=True)
vals=[]
for name,p in [('trimd',sum(td,0) if td else 0),('trimd_n',len(td))]:
    pass
# per-proc totals
def tsum(pids, field):
    return sum(pss(p) if field=='pss' else rss(p) if field=='rss' else cpu_total(p) if field=='cpu' else wak(p) for p in pids) if pids else 0
row=[state,ts, tsum(td,'pss'),tsum(td,'rss'),tsum(td,'cpu'),tsum(td,'wak'), tsum(tg,'pss'),tsum(tg,'rss'),0,tsum(tg,'wak'), tsum(wk,'pss'),tsum(wk,'rss'),0,tsum(wk,'wak')]
# cpu: we need deltas, skip for now
total_pss=sum([r for r in row[2:6]+row[6:10]+row[10:14]])
print(",".join(map(str,row)))
PY
}
snap "closed" 0 >> "$out"
end=$((SECONDS+dur))
while [ $SECONDS -lt $end ]; do sleep 5; snap "open" $(date +%s) >> "$out"; done
echo "done -> $out"
