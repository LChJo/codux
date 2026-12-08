from pathlib import Path
import subprocess, hashlib, json, datetime, sys

ROOT = Path(__file__).resolve().parent
BASE = ROOT.parents[1]
REPO = BASE.parents[3]
E = ROOT / 'evidence'
E.mkdir(exist_ok=True)

def run(args, name, encoding='utf-8', timeout=90):
    p = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout)
    text = p.stdout.decode(encoding, errors='replace')
    (E / name).write_text(text, encoding='utf-8')
    print(name, 'exit', p.returncode, text[:6000], flush=True)
    assert p.returncode == 0
    return text

def identity(p):
    return {'size': p.stat().st_size, 'sha256': hashlib.sha256(p.read_bytes()).hexdigest()}

expected = {
'poc-linux/vendor/libghostty-vt-1.0.2.tar.gz': '1dcafa8a3357f3a6bbf4f2696e61de611400c5469518716793dfffd35f008b3e',
'poc-linux/vendor/libghostty-vt-1.0.2-deps.tar.gz': 'c56156dbea82fdf71f13bf0d704cdf4393b6a04208d7f9691e0d7f60c7f9ca4d',
'poc-linux/vendor/zig-x86_64-linux-0.17.1.tar.xz': '3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a',
'poc-windows/build/install/bin/ghostty-vt.dll': '915fa8dfa5e88466d760589b4f714553981d0a2592ab3280366d2059b229815e',
'poc-windows/build/install/lib/ghostty-vt.lib': '718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227',
}
inputs = {s: identity(BASE / s) for s in expected}
assert all(inputs[s]['sha256'] == h for s, h in expected.items())
assert inputs['poc-windows/build/install/bin/ghostty-vt.dll']['size'] == 2574336
assert inputs['poc-windows/build/install/lib/ghostty-vt.lib']['size'] == 57268
(E / 'inputs.json').write_text(json.dumps(inputs, indent=2), encoding='utf-8')
print(json.dumps(inputs, indent=2), flush=True)
state = run(['wsl.exe', '--list', '--verbose'], 'wsl-before.txt', 'utf-16')
assert 'Ubuntu' in state
host = run(['powershell.exe', '-NoProfile', '-Command', "@(Get-CimInstance Win32_Process | Where-Object { $_.Name -match '^(zig|rustc|cargo|ld|lld|link|cc|gcc|make|tar|curl|wget|git)(\\.exe)?$' } | Select-Object ProcessId,Name,CommandLine) | ConvertTo-Json -Depth 3"], 'host-before.json')
assert not host.strip() or json.loads(host) == [], 'Host process conflicts: stop before guest startup'
protected = {}
for sub in ['poc-windows/build', 'poc-windows/evidence', 'poc-windows/run', 'poc-windows/poc']:
    for p in (BASE / sub).rglob('*'):
        if p.is_file(): protected[str(p.relative_to(REPO))] = identity(p)
for p in [BASE/'poc-windows/build-libghostty-windows.sh', BASE/'poc-windows/build-and-run-poc.bat', BASE/'tasks.md', BASE/'design.md', REPO/'Cargo.lock']:
    protected[str(p.relative_to(REPO))] = identity(p)
# Existing source and dependency files are read-only inputs to this work.
for sub in ['poc-linux/build/libghostty-vt-1.0.2', 'poc-linux/build/libghostty-vt-1.0.2-deps', 'poc-linux/vendor/zig-x86_64-linux-0.17.1']:
    for p in (BASE/sub).rglob('*'):
        if p.is_file(): protected[str(p.relative_to(REPO))] = identity(p)
(E / 'protected-before.json').write_text(json.dumps(protected, indent=2), encoding='utf-8')
locks = []
for folder in [BASE/'poc-linux', BASE/'poc-windows', REPO/'.git']:
    for p in folder.rglob('*'):
        if p.is_file() and (p.name.endswith(('.lock', '.pid')) or p.name == '.cargo-lock'):
            locks.append(str(p.relative_to(REPO)))
for p in [REPO/'target/debug/.cargo-lock', REPO/'target/release/.cargo-lock']:
    if p.exists(): locks.append(str(p.relative_to(REPO)))
(E/'host-locks.json').write_text(json.dumps(locks, indent=2), encoding='utf-8')
print('host locks', locks, flush=True)
# Repo Cargo targets are not used: rustc writes only to the isolated run directory.
repo_cargo_locks = {'target\\debug\\.cargo-lock', 'target\\release\\.cargo-lock'}
lock_notes = {s: {'size': (REPO/s).stat().st_size, 'mtime': (REPO/s).stat().st_mtime, 'isolated_not_used': s in repo_cargo_locks} for s in locks}
(E/'host-lock-classification.json').write_text(json.dumps(lock_notes, indent=2), encoding='utf-8')
unknown = [s for s in locks if Path(s).name not in ('flake.lock', 'Cargo.lock') and s not in repo_cargo_locks]
assert not unknown, f'Unknown residual lock(s): {unknown}'
assert all((REPO/s).stat().st_size == 0 for s in repo_cargo_locks if (REPO/s).exists())
(E/'preflight-host.json').write_text(json.dumps({'host_pass':True, 'timestamp':datetime.datetime.now().isoformat(), 'wsl_before':state, 'protected_count':len(protected)},indent=2),encoding='utf-8')
print('HOST_PREFLIGHT_PASS', flush=True)
