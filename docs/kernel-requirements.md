# kernel requirements

- kernel: 7.3.5-arch1-1
- cgroup v2 (stat -fc %T /sys/fs/cgroup = cgroup2fs)
- memory.reclaim: present (/sys/fs/cgroup/user.slice/memory.reclaim)
- psI: present (cat /proc/pressure/memory works, values below)
- controllers delegated to user.slice: cpu memory pids (subtree_control)
- user.slice: present
- app.slice: not yet created by trim (phase 2)
- zram: /sys/block/zram0 present, mm_stat: orig=1898778624 (compressed), compr=566554624 -> ratio 3.3 to 1

PSI now:
- some avg10=0.00 avg60=0.00 avg300=0.00 total=1809536
- full avg10=0.00 avg60=0.00 avg300=0.00 total=1480078
