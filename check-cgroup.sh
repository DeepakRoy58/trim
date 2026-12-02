#!/usr/bin/env bash
# checks what this machine lets a normal user do to an app's control group.
# it starts a throwaway process, tries each action on it, and cleans up. no root is used.
# if an action fails here, the matching Trim button cannot work, whatever the interface does.

pass=0; fail=0
ok()   { printf '  PASS  %s\n' "$1"; pass=$((pass+1)); }
bad()  { printf '  FAIL  %s\n        %s\n' "$1" "$2"; fail=$((fail+1)); }
info() { printf '  ....  %s\n' "$1"; }

echo "kernel: $(uname -r)"
[ "$(stat -fc %T /sys/fs/cgroup 2>/dev/null)" = "cgroup2fs" ] && ok "cgroup v2 is mounted" \
  || bad "cgroup v2 is mounted" "Trim needs the unified cgroup v2 hierarchy"
[ -r /proc/pressure/memory ] && ok "pressure stall information (PSI) is available" \
  || bad "pressure stall information (PSI) is available" "boot with psi=1 or use a kernel built with CONFIG_PSI"

uid=$(id -u)
svc=/sys/fs/cgroup/user.slice/user-$uid.slice/user@$uid.service
if [ -d "$svc" ]; then
  ctl=$(cat "$svc/cgroup.controllers" 2>/dev/null)
  info "controllers your user session can use: ${ctl:-none}"
  for c in memory cpu io pids; do
    case " $ctl " in *" $c "*) ok "controller '$c' is delegated to your user" ;;
      *) bad "controller '$c' is delegated to your user" \
         "add a drop-in at /etc/systemd/system/user@.service.d/delegate.conf with: [Service] Delegate=cpu cpuset io memory pids  then re-login" ;; esac
  done
else
  bad "your user session cgroup exists" "expected $svc (is systemd running a user manager?)"
fi

if ! command -v systemd-run >/dev/null || ! systemctl --user status >/dev/null 2>&1; then
  bad "a systemd user session is running" "systemd-run --user needs a working user manager"
  echo; echo "result: $pass passed, $fail failed"; exit 1
fi

unit=trim-check-$$
systemd-run --user --quiet --collect --unit="$unit" sh -c 'trap "" TERM; while :; do :; done' >/dev/null 2>&1 \
  && ok "start a throwaway app as a user service" \
  || { bad "start a throwaway app as a user service" "systemd-run --user failed"; echo; echo "result: $pass passed, $fail failed"; exit 1; }
sleep 0.5
cg=$(systemctl --user show -p ControlGroup --value "$unit.service" 2>/dev/null)
dir=/sys/fs/cgroup$cg
if [ -z "$cg" ] || [ ! -d "$dir" ]; then
  bad "find the app's control group" "systemd reported '$cg'"
  systemctl --user stop "$unit.service" >/dev/null 2>&1
  echo; echo "result: $pass passed, $fail failed"; exit 1
fi
ok "find the app's control group ($cg)"

try() { # try NAME FILE VALUE HINT
  if printf '%s' "$3" 2>/dev/null >"$dir/$2" 2>/tmp/cc-err.$$; then return 0; fi
  bad "$1" "could not write '$3' to $2: $(cat /tmp/cc-err.$$ 2>/dev/null | head -1). $4"; return 1
}
waitfor() { # waitfor FILE PATTERN
  for _ in $(seq 1 20); do grep -q "$2" "$dir/$1" 2>/dev/null && return 0; sleep 0.1; done; return 1
}

# freeze and wake (the Freeze and Wake buttons)
if try "Freeze" cgroup.freeze 1 "controller or permission problem"; then
  if waitfor cgroup.events 'frozen 1'; then
    t1=$(awk '{print $14}' /proc/$(cat "$dir/cgroup.procs" | head -1)/stat 2>/dev/null); sleep 0.5
    t2=$(awk '{print $14}' /proc/$(cat "$dir/cgroup.procs" | head -1)/stat 2>/dev/null)
    [ "$t1" = "$t2" ] && ok "Freeze stops the app's CPU use" || bad "Freeze stops the app's CPU use" "the app kept running after cgroup.freeze=1"
  else bad "Freeze" "cgroup.events never showed 'frozen 1'"; fi
  try "Wake" cgroup.freeze 0 "" && { waitfor cgroup.events 'frozen 0' && ok "Wake unfreezes the app" || bad "Wake unfreezes the app" "frozen 0 never appeared"; }
fi

# soft limit (the Limit button)
if try "Limit" memory.high 268435456 "the memory controller is not delegated"; then
  [ "$(cat "$dir/memory.high")" = "268435456" ] && ok "Limit writes memory.high and reads it back" \
    || bad "Limit writes memory.high and reads it back" "read back: $(cat "$dir/memory.high")"
  printf 'max' >"$dir/memory.high" 2>/dev/null
fi

# CPU priority (Lower CPU priority in More)
if try "Lower CPU priority" cpu.weight 20 "the cpu controller is not delegated (see the delegate.conf hint above)"; then
  [ "$(cat "$dir/cpu.weight")" = "20" ] && ok "Lower CPU priority writes cpu.weight and reads it back" \
    || bad "Lower CPU priority writes cpu.weight" "read back: $(cat "$dir/cpu.weight")"
fi

# reclaim (Freeze and free memory)
if [ -e "$dir/memory.reclaim" ]; then
  if printf '1M' 2>/dev/null >"$dir/memory.reclaim"; then ok "memory.reclaim accepts a request"
  else info "memory.reclaim exists but refused 1M (normal when there is nothing to reclaim)"; fi
else bad "memory.reclaim exists" "needs Linux 5.19 or newer; Trim must use its fallback"; fi

# close (the Close button): the process ignores SIGTERM, so only the kill path can end it
if [ -e "$dir/cgroup.kill" ]; then
  if printf '1' 2>/dev/null >"$dir/cgroup.kill"; then
    waitfor cgroup.events 'populated 0' && ok "Close: cgroup.kill ends an app that ignores a polite request" \
      || bad "Close: cgroup.kill" "processes were still there 2 seconds after writing 1"
  else bad "Close: cgroup.kill" "write refused: $(cat /tmp/cc-err.$$ 2>/dev/null | head -1)"; fi
else
  info "cgroup.kill missing (kernel older than 5.14). Trim must kill each process id instead"
  pid=$(head -1 "$dir/cgroup.procs"); kill -KILL "$pid" 2>/dev/null; sleep 0.3
  kill -0 "$pid" 2>/dev/null && bad "Close: kill by process id" "process survived SIGKILL" || ok "Close: kill by process id works"
fi

systemctl --user stop "$unit.service" >/dev/null 2>&1; systemctl --user reset-failed "$unit.service" >/dev/null 2>&1
rm -f /tmp/cc-err.$$
echo; echo "result: $pass passed, $fail failed"
[ "$fail" -eq 0 ] 
