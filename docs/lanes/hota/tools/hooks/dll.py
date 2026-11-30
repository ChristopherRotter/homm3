import sys, pefile, capstone, struct, re
from paths import INSTALL
P=str(INSTALL)+'/'
class Bin:
    def __init__(s, name):
        s.pe=pefile.PE(P+name, fast_load=False)
        s.base=s.pe.OPTIONAL_HEADER.ImageBase
        s.img=s.pe.get_memory_mapped_image()
        s.md=capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32); s.md.detail=False
        s.imports={}
        for e in getattr(s.pe,'DIRECTORY_ENTRY_IMPORT',[]):
            for i in e.imports: s.imports[i.address]=f"{e.dll.decode()}!{(i.name or b'#%d'%i.ordinal).decode()}"
        t=[x for x in s.pe.sections if x.Name.startswith(b'.text')][0]
        s.tstart=s.base+t.VirtualAddress; s.tend=s.tstart+t.Misc_VirtualSize
    def rd(s, va, n): o=va-s.base; return s.img[o:o+n]
    def u32(s,va): return struct.unpack('<I', s.rd(va,4))[0]
    def cstr(s,va,mx=200):
        b=s.rd(va,mx); return b.split(b'\0')[0]
    def dis(s, va, n=60, stop_ret=False):
        out=[]
        for i in s.md.disasm(s.rd(va, n*8), va):
            out.append(i)
            if len(out)>=n or (stop_ret and i.mnemonic=='ret'): break
        return out
    def find(s, pat):
        res=[]; 
        for m in re.finditer(re.escape(pat), s.img): res.append(s.base+m.start())
        return res
    def textrefs(s, val):
        # find 4-byte immediates/addresses equal to val in .text
        p=struct.pack('<I',val); res=[]
        t=s.img[s.tstart-s.base:s.tend-s.base]
        for m in re.finditer(re.escape(p), t): res.append(s.tstart+m.start())
        return res
def fmt(b, ins):
    ann=''
    for m in re.finditer(r'0x[0-9a-f]+', ins.op_str):
        v=int(m.group(0),16)
        if v in b.imports: ann+=' ; '+b.imports[v]
        elif b.base<=v<b.base+len(b.img):
            try:
                cs=b.cstr(v,80)
                if len(cs)>=3 and all(32<=c<127 for c in cs): ann+=f' ; "{cs.decode()}"'
            except Exception: pass
    return f'{ins.address:08x}  {ins.mnemonic:6} {ins.op_str}{ann}'
