import hashlib, json, os, pathlib, platform, subprocess, time
root=pathlib.Path.cwd()
exe=root/'target/release/examples/t43_performance.exe'
dll=exe.with_name('ghostty-vt.dll')
docs=root/os.environ['T43_DOC']
paths=[root/'crates/codux-terminal-core/tests/fixtures/t26/powershell-marker.ans',
       root/'crates/codux-terminal-core/tests/fixtures/t26/powershell-resize.ans',
       next((root/'target/t36-product-split-eef6f4d9-993c-4e41-ab46-9f9dde7e7a0d/capture').glob('*.ans'))]
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
assert sha(dll)=='ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6'
meta={'platform':platform.platform(),'cpu':platform.processor(),'logical_cpus':os.cpu_count(),
      'dll_sha256':sha(dll),'exe_sha256':sha(exe),'corpus':[{'path':str(p.relative_to(root)),'bytes':p.stat().st_size,'sha256':sha(p)} for p in paths]}
output=docs/'phase4-performance-raw.jsonl'
with output.open('x',encoding='utf-8') as f:
    def write(row):
        f.write(json.dumps(row,separators=(',',':'))+'\n'); f.flush()
    write({'metadata':meta})
    for n in (1,10,100):
        for repeat in range(3):
            for backend in (('alacritty','ghostty') if repeat%2==0 else ('ghostty','alacritty')):
                argv=[str(exe),backend,str(n),*map(str,paths)]
                p=subprocess.run(argv,capture_output=True,text=True,timeout=300)
                row={'repeat':repeat+1,'exit_code':p.returncode,'command':[str(exe.relative_to(root)),backend,str(n),*[str(x.relative_to(root)) for x in paths]]}
                if p.returncode==0:
                    row.update(json.loads(p.stdout))
                else:
                    row.update({'stdout':p.stdout,'stderr':p.stderr})
                write(row)
                print(n,repeat+1,backend,p.returncode,row.get('throughput_mib_s'),flush=True)
                if p.returncode: raise SystemExit(p.returncode)
                time.sleep(.5)
    write({'dll_after_sha256':sha(dll)})
