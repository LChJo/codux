from pathlib import Path
import subprocess, json, datetime
ROOT=Path(__file__).resolve().parent
REPO=ROOT.parents[5]
E=ROOT/'evidence'
GUEST='/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-windows/reproduction-20261206'
old=E/'guest-final.log'
if old.exists() and 'GUEST_FINAL_PASS' not in old.read_text(errors='replace'):
    old.rename(E/'guest-final-cache-presence-exit1.log')
p=subprocess.run(['wsl.exe','-d','Ubuntu','--','bash',GUEST+'/cleanup-guest.sh'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
old.write_bytes(p.stdout)
print(p.stdout.decode(errors='replace'),flush=True)
assert p.returncode==0
cmd=['powershell.exe','-NoProfile','-Command',"@(Get-CimInstance Win32_Process | Where-Object { $_.Name -match '^(zig|rustc|cargo|ld|lld|link|cc|gcc|make|tar|curl|wget|git)(\\.exe)?$' } | Select-Object ProcessId,Name,CommandLine) | ConvertTo-Json -Depth 3"]
p=subprocess.run(cmd,capture_output=True,timeout=45)
host=p.stdout.decode(errors='replace')
(E/'host-final.json').write_text(host)
assert p.returncode==0 and (not host.strip() or json.loads(host)==[])
p=subprocess.run(['wsl.exe','--terminate','Ubuntu'],capture_output=True,timeout=90)
(E/'wsl-terminate.txt').write_text(p.stdout.decode('utf-16',errors='replace')+p.stderr.decode('utf-16',errors='replace'))
assert p.returncode==0
p=subprocess.run(['wsl.exe','--list','--verbose'],capture_output=True,timeout=90)
state=p.stdout.decode('utf-16',errors='replace')
(E/'wsl-after.txt').write_text(state)
assert p.returncode==0
assert any('Ubuntu' in s and 'Stopped' in s for s in state.splitlines())
locks=json.loads((E/'host-lock-classification.json').read_text())
lock_unchanged=all((REPO/s).stat().st_size==d['size'] and (REPO/s).stat().st_mtime==d['mtime'] for s,d in locks.items())
result={'timestamp':datetime.datetime.now().isoformat(),'wsl_restored_stopped':True,'wsl_state':state,'host_no_conflicts':True,'cargo_locks_unchanged':lock_unchanged,'cache_absent':True,'cache_removal_observation':'already absent at final probe; cleanup script verified absence; initial presence assertion exit 1 retained'}
(E/'final-state.json').write_text(json.dumps(result,indent=2))
print(json.dumps(result,indent=2),flush=True)
assert lock_unchanged
