from pathlib import Path
import hashlib, json, re, difflib
ROOT = Path(__file__).resolve().parent
BASE = ROOT.parents[1]
E = ROOT/'evidence'
checks = {}
def check(name, value):
    checks[name] = bool(value)
def read(name): return (E/name).read_text(encoding='utf-8',errors='replace')
def identity(p): return {'size':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}
def exports(which):
    return [(m[2],int(m[0])) for m in re.findall(r'^\s+(\d+)\s+([0-9A-F]+)\s+[0-9A-F]+\s+(ghostty_\w+)',read(which+'-dll-exports.log'),re.M)]
def symbols(which):
    text=read(which+'-lib-linkermember.log').split('public symbols',1)[1].split('Summary',1)[0]
    return re.findall(r'^\s+[0-9A-F]+\s+(\S+)\s*$',text,re.M)
def deps(which): return re.findall(r'^\s+([\w.-]+\.dll)\s*$',read(which+'-dll-dependents.log'),re.M|re.I)
def imports(which): return re.findall(r'^\s+[0-9A-F]+\s+(ghostty_\w+)\s*$',read(which+'-exe-imports.log'),re.M)
old_exp,new_exp=exports('original'),exports('new')
old_sym,new_sym=symbols('original'),symbols('new')
old_dep,new_dep=deps('original'),deps('new')
check('exports_209_each',len(old_exp)==len(new_exp)==209)
check('exports_name_set_equal',set(n for n,o in old_exp)==set(n for n,o in new_exp))
check('exports_ordinals_equal',old_exp==new_exp)
check('public_symbols_421_each',len(old_sym)==len(new_sym)==421)
check('public_symbol_sets_equal',set(old_sym)==set(new_sym))
check('ghostty_public_symbols_418_each',sum('ghostty_' in s for s in old_sym)==sum('ghostty_' in s for s in new_sym)==418)
check('dependencies_equal',sorted(old_dep)==sorted(new_dep) and len(old_dep)==8)
check('no_gnu_runtime',not any(x in s.lower() for s in new_dep for x in ['libgcc','libwinpthread','libstdc++']))
for which in ['original','new']:
    check(which+'_coff_import_sections',all(s in read(which+'-lib-headers.log') for s in ['.idata$2','.idata$6']))
    check(which+'_coff_x64', '8664 machine (x64)' in read(which+'-lib-headers.log'))
old_headers={str(p.relative_to(BASE/'poc-windows/build/install/include')):identity(p) for p in (BASE/'poc-windows/build/install/include').rglob('*') if p.is_file()}
new_headers={str(p.relative_to(ROOT/'install/include')):identity(p) for p in (ROOT/'install/include').rglob('*') if p.is_file()}
check('installed_c_headers_equal',bool(old_headers) and old_headers==new_headers)
(E/'headers-comparison.json').write_text(json.dumps({'equal':old_headers==new_headers,'header_count':len(old_headers),'original':old_headers,'new':new_headers},indent=2))
check('msvc_compilation_exit_zero',json.loads(read('compile-result.json'))['exit']==0)
check('exe_11_imports_equal',len(imports('original'))==len(imports('new'))==11 and set(imports('original'))==set(imports('new')))
check('exe_functions_all_exported',set(imports('new')) <= set(n for n,o in new_exp))
old=(BASE/'poc-windows/evidence/poc-route-a-windows.log').read_text().splitlines()
def normalize(lines): return ['exe_dir=<EXE_DIR>' if s.startswith('exe_dir=') else 'loaded_dll_path=<EXE_DIR>\\ghostty-vt.dll' if s.startswith('loaded_dll_path=') else s for s in lines]
normalized_old=normalize(old)
(E/'original-functional-normalized.txt').write_text('\n'.join(normalized_old)+'\n')
run_details={}
for which in ['exe-cwd','parent-cwd']:
    lines=read('poc-'+which+'.log').splitlines()
    normalized=normalize(lines)
    (E/(which+'-functional-normalized.txt')).write_text('\n'.join(normalized)+'\n')
    diff=''.join(difflib.unified_diff([s+'\n' for s in normalized_old],[s+'\n' for s in normalized],fromfile='original',tofile=which))
    (E/(which+'-functional.diff')).write_text(diff)
    required=['library_version=1.0.2','fed_text_bytes=39','write_pty_len=15','write_pty_escaped=\\e[?62;22c\\e[3;1R','screen_has_hello=true','screen_has_second=true','format_result=0 written=25','resize_result=0','after_resize_get_results=(0,0) cols=100 rows=30','ROUTE_A_POC_OK','RUN_EXIT=0']
    check(which+'_functional_lines_equal',normalized==normalized_old)
    check(which+'_required_results',all(s in lines for s in required))
    loaded=[s for s in lines if s.startswith('loaded_dll_path=')]
    check(which+'_loads_new_dll_from_exe_directory',loaded==['loaded_dll_path='+str(ROOT/'run/ghostty-vt.dll')])
    worker=re.search(r'worker_thread=(ThreadId\(\d+\))','\n'.join(lines))
    freed=re.search(r'terminal_freed_on_thread=(ThreadId\(\d+\))','\n'.join(lines))
    check(which+'_same_thread_free',bool(worker and freed and worker[1]==freed[1]))
    run_details[which]=json.loads(read('poc-'+which+'-result.json'))
    check(which+'_exit_zero',run_details[which]['exit']==0)
check('deployed_dll_matches_new',identity(ROOT/'run/ghostty-vt.dll')==identity(ROOT/'install/bin/ghostty-vt.dll'))
check('one_build_exit_zero',json.loads(read('build-result.json'))['exit']==0 and json.loads(read('build-result.json'))['build_invocations']==1)
network_lines=[s for s in read('build-libghostty-windows.log').splitlines() if re.search(r'fetch|download|http',s,re.I)]
check('build_log_no_network_markers',not network_lines)
artifacts={}
for label,install in [('original',BASE/'poc-windows/build/install'),('new',ROOT/'install')]:
    artifacts[label]={s:identity(install/s) for s in ['bin/ghostty-vt.dll','lib/ghostty-vt.lib']}
result={'pass':all(checks.values()),'checks':checks,'exports':{'original_count':len(old_exp),'new_count':len(new_exp),'removed':sorted(set(old_exp)-set(new_exp)),'added':sorted(set(new_exp)-set(old_exp))},'symbols':{'original_count':len(old_sym),'new_count':len(new_sym),'removed':sorted(set(old_sym)-set(new_sym)),'added':sorted(set(new_sym)-set(old_sym))},'dependencies':{'original':old_dep,'new':new_dep},'exe_imports':{'original':imports('original'),'new':imports('new')},'artifacts':artifacts,'runs':run_details,'network_marker_lines':network_lines}
(E/'comparison.json').write_text(json.dumps(result,indent=2))
(E/'exports-original.json').write_text(json.dumps(old_exp,indent=2))
(E/'exports-new.json').write_text(json.dumps(new_exp,indent=2))
(E/'symbols-original.json').write_text(json.dumps(old_sym,indent=2))
(E/'symbols-new.json').write_text(json.dumps(new_sym,indent=2))
print(json.dumps(result,indent=2))
raise SystemExit(0 if result['pass'] else 1)
