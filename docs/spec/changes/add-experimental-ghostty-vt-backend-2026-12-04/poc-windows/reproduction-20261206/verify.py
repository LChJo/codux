from pathlib import Path
import json, hashlib, re, datetime
ROOT=Path(__file__).resolve().parent
BASE=ROOT.parents[1]
REPO=BASE.parents[3]
E=ROOT/'evidence'
checks={}
def check(name,value): checks[name]=bool(value)
def identity(p): return {'size':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}
def read(p): return p.read_text(encoding='utf-8',errors='replace')
protected=json.loads(read(E/'protected-before.json'))
changed=[s for s,h in protected.items() if not (REPO/s).is_file() or identity(REPO/s)!=h]
check('all_original_artifacts_logs_sources_tools_tasks_design_unchanged',not changed)
inputs=json.loads(read(E/'inputs.json'))
check('fixed_inputs_and_original_artifacts_still_match',all(identity(BASE/s)==h for s,h in inputs.items()))
result=json.loads(read(E/'comparison.json'))
check('comparison_all_checks_pass',result['pass'] and all(result['checks'].values()))
for which in ['original','new']:
    exp=re.findall(r'^\s+(\d+)\s+[0-9A-F]+\s+[0-9A-F]+\s+(ghostty_\w+)',read(E/(which+'-dll-exports.log')),re.M)
    sym=re.findall(r'^\s+[0-9A-F]+\s+((?:__imp_)?ghostty_\w+)\s*$',read(E/(which+'-lib-linkermember.log')),re.M)
    check(which+'_independent_209_exports_418_function_symbols',len(exp)==209 and len(sym)==418)
    check(which+'_independent_import_sections',all(x in read(E/(which+'-lib-headers.log')) for x in ['.idata$2','.idata$6','8664 machine (x64)']))
old=read(BASE/'poc-windows/evidence/poc-route-a-windows.log').splitlines()
for name in ['exe-cwd','parent-cwd']:
    new=read(E/('poc-'+name+'.log')).splitlines()
    filtered=lambda lines:[s for s in lines if not s.startswith(('exe_dir=','loaded_dll_path='))]
    check(name+'_independent_functional_equality',filtered(old)==filtered(new))
    check(name+'_independent_correct_loaded_path','loaded_dll_path='+str(ROOT/'run/ghostty-vt.dll') in new)
build=json.loads(read(E/'build-result.json'))
check('sole_build_exit_zero',build['exit']==0 and build['build_invocations']==1)
script=read(ROOT/'build-libghostty-windows.sh')
orig=read(BASE/'poc-windows/build-libghostty-windows.sh')
filter_paths=lambda text:[s for s in text.splitlines() if not s.startswith(('SRC=','DEPS=','CACHE=','PREFIX=','LOG='))]
check('original_build_parameters_preserved',filter_paths(script)==filter_paths(orig))
check('guest_local_cache', 'CACHE=/tmp/codux-g4-repro-20261206-df75d5c8' in script)
log=read(E/'build-libghostty-windows.log')
check('build_complete_no_network_markers','BUILD_COMPLETE' in log and not re.search('fetch|download|http',log,re.I))
check('fresh_source_lib_version_1_0_2',read(ROOT/'source/libghostty-vt-1.0.2/LIB_VERSION').strip()=='1.0.2')
check('final_guest_clean','GUEST_FINAL_PASS' in read(E/'guest-final.log') and 'CACHE_ABSENT=' in read(E/'guest-final.log'))
final=json.loads(read(E/'final-state.json'))
check('wsl_restored_stopped',final['wsl_restored_stopped'])
check('host_no_conflicting_processes',final['host_no_conflicts'])
check('original_cargo_target_locks_untouched',final['cargo_locks_unchanged'])
report=BASE/'phase0-windows-reproduction.md'
check('report_exists',report.is_file())
text=read(report)
check('report_pass_and_gate_boundaries','G4 受控复现比对 PASS' in text and 'T0.6/G6 不放行' in text and 'T2.1 不启动' in text)
check('report_artifact_hashes_match',all(d['sha256'] in text for group in result['artifacts'].values() for d in group.values()))
check('report_evidence_labels',all(x in text for x in ['【实测】','【引用实测】','【未执行】']))
check('report_build_time_matches',re.search(r'BUILD_SECONDS=(\d+)',log).group(1)+' 秒' in text)
links=[]
for filename in ['phase0-windows-reproduction.md','phase0-windows-route.md','phase0-windows-poc.md','implementation-gaps.md']:
    p=BASE/filename
    for target in re.findall(r'\]\(([^)]+)\)',read(p)):
        if target.startswith(('https:','http:','#','mailto:')): continue
        q=p.parent/target.split('#')[0]
        if target.split('#')[0]: links.append({'file':filename,'target':target,'exists':q.exists()})
check('all_four_document_links_resolve',all(x['exists'] for x in links))
check('route_step_pass_recorded','受控复现比对已通过' in read(BASE/'phase0-windows-route.md'))
check('gaps_g4_closed','**已按离线适配构建路线闭合**' in read(BASE/'implementation-gaps.md'))
artifacts=[]
for p in E.iterdir():
    if p.is_file() and p.name not in ['verification.json','verify.log']: artifacts.append({'path':str(p.relative_to(ROOT)),**identity(p)})
document_identities={filename:identity(BASE/filename) for filename in ['phase0-windows-reproduction.md','phase0-windows-route.md','phase0-windows-poc.md','implementation-gaps.md']}
verification={'pass':all(checks.values()),'timestamp':datetime.datetime.now().isoformat(),'checks':checks,'documents':document_identities,'protected_file_count':len(protected),'changed_protected_files':changed,'document_link_count':len(links),'broken_links':[x for x in links if not x['exists']],'evidence_manifest':artifacts}
(E/'verification.json').write_text(json.dumps(verification,indent=2))
print(json.dumps({k:v for k,v in verification.items() if k!='evidence_manifest'},indent=2))
print('VERIFY_EXIT='+('0' if verification['pass'] else '1'))
raise SystemExit(0 if verification['pass'] else 1)
