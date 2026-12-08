#!/usr/bin/env bash
# Static ABI comparison of the old and new route A PoC binaries (read-only).
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
ISO="$BASE/debian10-linkage/20261206-1910"
OLD="$BASE/poc/poc-route-a-glibc228"
NEW="$ISO/out/poc-route-a-glibc28-ziglink"

for bin in "$OLD" "$NEW"; do
  echo "=================================================================="
  echo "BINARY: $bin"
  echo "=================================================================="
  ls -l "$bin"
  sha256sum "$bin"
  file "$bin"
  echo "-- ELF header --"
  readelf -h "$bin" | sed -n '1,20p'
  echo "-- NEEDED --"
  readelf -d "$bin" | grep -E 'NEEDED|RPATH|RUNPATH' || true
  echo "-- GLIBC version counts --"
  objdump -T "$bin" 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sort | uniq -c
  echo "-- GLIBC_2.34 symbols --"
  objdump -T "$bin" 2>/dev/null | awk '/GLIBC_2\.34/ {print}' || true
  echo "-- GLIBC_2.28 symbols --"
  objdump -T "$bin" 2>/dev/null | awk '/GLIBC_2\.28/ {print}' || true
  echo "-- GCC version symbols --"
  objdump -T "$bin" 2>/dev/null | grep -o 'GCC_[0-9.]*' | sort -Vu || true
  echo "-- key undefined symbols --"
  nm -D --undefined-only "$bin" 2>/dev/null | grep -E '__libc_start_main|pthread_create|pthread_join|dlsym|shm_open|shm_unlink|__gcc_personality|_Unwind_' || true
  echo "-- version needs --"
  readelf -V "$bin" 2>/dev/null | sed -n '/Version needs/,/^$/p' | head -40
  echo "-- ldd --"
  ldd "$bin" 2>&1 || true
  echo
done

echo "=================================================================="
echo "DIFF SUMMARY"
echo "=================================================================="
echo "old max GLIBC: $(objdump -T "$OLD" 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1)"
echo "new max GLIBC: $(objdump -T "$NEW" 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1)"
echo "old 2.34 count: $(objdump -T "$OLD" 2>/dev/null | grep -c 'GLIBC_2\.34')"
echo "new 2.34 count: $(objdump -T "$NEW" 2>/dev/null | grep -c 'GLIBC_2\.34')"
echo "old NEEDED: $(readelf -d "$OLD" | grep NEEDED | tr -s ' ' | tr '\n' ';')"
echo "new NEEDED: $(readelf -d "$NEW" | grep NEEDED | tr -s ' ' | tr '\n' ';')"
echo "== complete =="
