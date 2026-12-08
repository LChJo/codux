from pathlib import Path
import subprocess, json, time
ROOT=Path(__file__).resolve().parent
E=ROOT/'evidence'
assert json.loads((E/'build-result.json').read_text())['exit']==0
assert not (E/'compile-result.json').exists()
start=time.time()
cmd=['cmd.exe','/d','/c',str(ROOT/'inspect-and-compile.bat')]
with (E/'compile-and-inspect.log').open('wb') as f:
    p=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT,timeout=240)
(E/'compile-result.json').write_text(json.dumps({'exit':p.returncode,'seconds':round(time.time()-start,3),'command':cmd},indent=2))
print('compile_exit',p.returncode,flush=True)
if p.returncode: raise SystemExit(p.returncode)
for name,cwd in [('exe-cwd',ROOT/'run'),('parent-cwd',ROOT)]:
    command=[str(ROOT/'run/poc-route-a-windows.exe')]
    p=subprocess.run(command,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=60)
    (E/('poc-'+name+'.log')).write_bytes(p.stdout+f'RUN_EXIT={p.returncode}\n'.encode())
    (E/('poc-'+name+'-result.json')).write_text(json.dumps({'exit':p.returncode,'cwd':str(cwd),'command':command},indent=2))
    print(name,'exit',p.returncode, p.stdout.decode(errors='replace'),flush=True)
    if p.returncode: raise SystemExit(p.returncode)
