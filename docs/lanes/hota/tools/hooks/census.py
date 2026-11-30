import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
from dll import *
import collections, pickle
b=Bin('HotA.dll')
t=b.img[b.tstart-b.base:b.tend-b.base]
pat=b'\xff\x35'+struct.pack('<I',0x102623b4)+b'\xe8'
sites=collections.defaultdict(list)
for m in re.finditer(re.escape(pat), t):
    va=b.tstart+m.start()+6
    tgt=va+5+struct.unpack('<i', t[m.start()+7:m.start()+11])[0]
    sites[tgt].append(va)
info={}
for F in sites:
    ins=b.dis(F, 200, stop_ret=True)
    ret=[i for i in ins if i.mnemonic=='ret']
    retn=int(ret[-1].op_str,16) if ret and ret[-1].op_str else 0
    vt=[i.op_str for i in ins if i.mnemonic=='mov' and i.op_str.startswith('dword ptr [esi], 0x')]
    news=[]; 
    for k,i in enumerate(ins):
        if i.mnemonic=='call' and i.op_str=='0x10213a14': news.append(ins[k-1].op_str)
    calls=[i.op_str for i in ins if i.mnemonic=='call']
    info[F]=dict(ret=retn, vt=tuple(vt), new=tuple(news), n=len(ins), calls=tuple(calls))
pickle.dump((dict(sites),info), open(paths.w('census.pkl'),'wb'))
c=collections.Counter((v['ret'],v['vt'],v['new']) for v in info.values())
for k,v in c.most_common(40): print(v, k)
odd=[hex(F) for F,v in info.items() if not v['vt']]
print('no-vt', len(odd), odd[:20])
