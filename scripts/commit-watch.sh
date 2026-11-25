#!/usr/bin/env bash
# run this in a spare terminal. it shows how much work is uncommitted and shouts when it is too much.
cd "$(git rev-parse --show-toplevel)" || exit 1
last=ok
while true; do
  out=$(scripts/commit-size); rc=$?
  case $rc in
    0) printf '\r\033[2K\033[32m%s\033[0m' "$out"; last=ok ;;
    2) printf '\r\033[2K\033[33mcommit soon: %s\033[0m' "$out"
       if [ "$last" = ok ]; then printf '\a'; last=warn; fi ;;
    *) printf '\r\033[2K\033[1;31mCOMMIT NOW: %s\033[0m' "$out"
       if [ "$last" != stop ]; then
         printf '\a'
         command -v notify-send >/dev/null && notify-send "commit now" "$out"
         last=stop
       fi ;;
  esac
  sleep 10
done
