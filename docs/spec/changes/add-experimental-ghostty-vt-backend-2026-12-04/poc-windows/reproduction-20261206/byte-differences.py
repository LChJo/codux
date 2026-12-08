from pathlib import Path
import struct, hashlib, json
ROOT=Path(__file__).resolve().parent
BASE=ROOT.parents[1]
a=(BASE/'poc-windows/build/install/bin/ghostty-vt.dll').read_bytes()
b=(ROOT/'install/bin/ghostty-vt.dll').read_bytes()
def sections(data):
    pe=struct.unpack_from('<I',data,0x3c)[0]
    n=struct.unpack_from('<H',data,pe+6)[0]
    opt=struct.unpack_from('<H',data,pe+20)[0]
    out={}
    for i in range(n):
        h=pe+24+opt+40*i
        name=data[h:h+8].rstrip(b'\0').decode()
        size,ptr=struct.unpack_from('<II',data,h+16)
        out[name]={'offset':ptr,'size':size,'sha256':hashlib.sha256(data[ptr:ptr+size]).hexdigest()}
    return out
sa,sb=sections(a),sections(b)
diffs=[i for i,(x,y) in enumerate(zip(a,b)) if x!=y]
ranges=[]
for i in diffs:
    if ranges and ranges[-1][1]==i: ranges[-1][1]=i+1
    else: ranges.append([i,i+1])
result={'dll_same_size':len(a)==len(b),'different_byte_count':len(diffs),'different_ranges_start_inclusive_end_exclusive':ranges,'sections':{n:{'original':sa[n],'new':sb[n],'equal':sa[n]['sha256']==sb[n]['sha256']} for n in sa},'note':'PE timestamp/repro and CodeView RSDS build identity differ. A deterministic REPRO timestamp is not assumed to be wall-clock time. No bit-for-bit claim.'}
(ROOT/'evidence/byte-differences.json').write_text(json.dumps(result,indent=2))
print(json.dumps(result,indent=2))
