#!/usr/bin/env bash
# Extra static checks: static ghostty symbols, Rust unwinding composition, and
# normalized old-vs-new PoC output comparison (read-only).
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
ISO="$BASE/debian10-linkage/20261206-1910"
OLD="$BASE/poc/poc-route-a-glibc228"
NEW="$ISO/out/poc-route-a-glibc28-ziglink"

echo "== static ghostty symbols in new binary =="
nm "$NEW" 2>/dev/null | grep -E ' [TtWw] ghostty_(version|terminal_new|terminal_free)$' || echo "not found"
echo "== dynamic ghostty symbols (should be empty for static link) =="
nm -D "$NEW" 2>/dev/null | grep -i ghostty || echo "none"
echo "== unwinding symbols in new binary =="
nm "$NEW" 2>/dev/null | grep -E 'rust_eh_personality|__gcc_personality|_Unwind_RaiseException|_Unwind_Resume' | head -20 || echo "none"
echo "== old unwinding dynamic symbols =="
nm -D --undefined-only "$OLD" 2>/dev/null | grep -E '_Unwind_RaiseException|_Unwind_Resume|__gcc_personality' || true
echo
echo "== normalized functional output diff =="
# Old run log ends with run_exit; new run is embedded in build log with run_rc.
grep -E '^(worker_thread|task_count|library_version|build_info|terminal_new|set_userdata|set_write_pty|fed_text_bytes|write_pty_|formatter_|format_|screen_|resize_result|after_resize|cursor_after_feed|terminal_freed|ROUTE_A_POC_OK)' \
  "$BASE/evidence/poc-route-a-glibc228.log" > "$ISO/evidence/old-run-normalized.txt"
sed -n '/^== run ==$/,/^run_rc=/p' "$ISO/evidence/build-poc-glibc28.log" \
  | grep -E '^(worker_thread|task_count|library_version|build_info|terminal_new|set_userdata|set_write_pty|fed_text_bytes|write_pty_|formatter_|format_|screen_|resize_result|after_resize|cursor_after_feed|terminal_freed|ROUTE_A_POC_OK)' \
  > "$ISO/evidence/new-run-normalized.txt"
wc -l "$ISO/evidence/old-run-normalized.txt" "$ISO/evidence/new-run-normalized.txt"
diff -u "$ISO/evidence/old-run-normalized.txt" "$ISO/evidence/new-run-normalized.txt" && echo "FUNCTIONAL_OUTPUT_IDENTICAL"
echo "== complete =="
