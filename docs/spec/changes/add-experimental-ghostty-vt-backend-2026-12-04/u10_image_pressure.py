"""Bounded multi-terminal native Kitty image pressure, without image persistence."""
import importlib.util
import json
from pathlib import Path
import sys
import time

import psutil
from u10_supplement_run import DLL, SHA, sha, image_budget_ok, background

spec = importlib.util.spec_from_file_location("native_probe", Path(__file__).with_name("phase4-native-resource-probe.py"))
probe = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe)


def validate_eviction(found, first):
    assert found == {str(i): 3_000_000 for i in range(first+1, first+4)}, found


def verify_stores(native, term):
    # Switching into 1049 clears alternate content; inspect it before leaving.
    validate_eviction(native.sizes(term, range(5, 9)), 5)
    native.feed(term, b"\x1b[?1049l")
    validate_eviction(native.sizes(term, range(1, 5)), 1)


def measure(count):
    assert sha(DLL) == SHA
    before = background()
    if not image_budget_ok(count, before["available_bytes"]):
        return {"status": "NOT_RUN", "reason": "memory reserve", "background_before": before}
    a = probe.Native(DLL)
    commands = {i: list(probe.image_commands(i, 1000, 1000)) for i in range(1, 9)}
    t = a.terminal()
    a.free(t)
    base = a.memory()
    terms = []
    stages = []
    start = time.monotonic()
    try:
        for index in range(count):
            if not image_budget_ok(count-index, psutil.virtual_memory().available):
                return {"status": "ABORTED", "reason": "memory reserve", "completed": index,
                        "baseline": base, "stages": stages, "background_before": before}
            t = a.terminal()
            terms.append(t)
            for first in (1, 5):
                assert a.value(t, 26, probe.c.c_uint64) == 10_000_000
                for i in range(first, first+4):
                    for b in commands[i]:
                        a.feed(t, b)
                    found = a.sizes(t, range(first, i+1))
                    if i == first+3:
                        validate_eviction(found, first)
                    else:
                        assert found == {str(j): 3_000_000 for j in range(first, i+1)}
                if first == 1:
                    a.feed(t, b"\x1b[?1049h")
                    assert not a.sizes(t, range(1, 5))
            if index+1 in (1, 10, 25, 50, 75, 100):
                stages.append({"terminals": index+1, "memory": a.memory(),
                               "available_bytes": psutil.virtual_memory().available})
        # Measure while both stores are populated and the alternate is active.
        time.sleep(.15)
        loaded = a.memory()
        for t in terms:
            verify_stores(a, t)
        after_primary = a.memory()
    finally:
        for t in terms:
            a.free(t)
    time.sleep(.15)
    return {"status": "PASS", "baseline": base, "loaded": loaded, "after_primary": after_primary, "released": a.memory(),
            "stages": stages, "stored_pixel_bytes": count*18_000_000,
            "submitted_pixel_bytes": count*24_000_000, "evicted_images": count*2,
            "elapsed_seconds": time.monotonic()-start, "background_before": before,
            "background_after": background(), "dll_after_sha256": sha(DLL)}


if __name__ == "__main__":
    print(json.dumps(measure(int(sys.argv[1])), separators=(",", ":")))
