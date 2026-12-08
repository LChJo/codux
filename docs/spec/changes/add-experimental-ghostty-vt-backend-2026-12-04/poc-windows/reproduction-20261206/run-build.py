from pathlib import Path
import subprocess, json, time, tarfile, difflib
ROOT = Path(__file__).resolve().parent
BASE = ROOT.parents[1]
E = ROOT/'evidence'
GUEST = '/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206'
assert 'GUEST_PREFLIGHT_PASS' in (E/'guest-before.log').read_text()
assert json.loads((E/'preflight-host.json').read_text())['host_pass']
assert not (E/'build-result.json').exists() and not (ROOT/'source').exists()
original = (BASE/'poc-windows/build-libghostty-windows.sh').read_text().splitlines(True)
new = (ROOT/'build-libghostty-windows.sh').read_text().splitlines(True)
diff = ''.join(difflib.unified_diff(original,new,fromfile='original',tofile='reproduction'))
(E/'build-script.diff').write_text(diff)
# Only fresh source/dependency and isolated output/log/cache paths may differ.
for a,b in zip(original,new):
    if a != b: assert a.startswith(('SRC=', 'DEPS=', 'CACHE=', 'PREFIX=', 'LOG=')), (a,b)
assert len(original)==len(new)
for name in ['libghostty-vt-1.0.2.tar.gz', 'libghostty-vt-1.0.2-deps.tar.gz']:
    with tarfile.open(BASE/'poc-linux/vendor'/name) as t:
        for m in t.getmembers():
            assert not m.name.startswith('/') and '..' not in Path(m.name).parts
            if m.issym() or m.islnk(): assert not m.linkname.startswith('/') and '..' not in Path(m.linkname).parts
start = time.time()
cmd = ['wsl.exe','-d','Ubuntu','--','bash','-c', f'set -euo pipefail; mkdir "{GUEST}/source"; tar -xzf "{GUEST}/../../poc-linux/vendor/libghostty-vt-1.0.2.tar.gz" -C "{GUEST}/source"; tar -xzf "{GUEST}/../../poc-linux/vendor/libghostty-vt-1.0.2-deps.tar.gz" -C "{GUEST}/source"; bash "{GUEST}/build-libghostty-windows.sh"']
(E/'build-command.json').write_text(json.dumps(cmd,indent=2))
with (E/'build-driver.log').open('wb') as log:
    p = subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT,timeout=2400)
(E/'build-result.json').write_text(json.dumps({'exit':p.returncode,'wall_seconds':round(time.time()-start,3),'build_invocations':1},indent=2))
print('build_exit',p.returncode,flush=True)
raise SystemExit(p.returncode)
