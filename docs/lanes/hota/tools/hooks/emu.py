import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
from dll import *
import pickle, collections
from unicorn import *
from unicorn.x86_const import *
b=Bin('HotA.dll')
sites,info=pickle.load(open(paths.w('census.pkl'),'rb'))
siteargs=pickle.load(open(paths.w('siteargs.pkl'),'rb'))
def s32(x): x&=0xffffffff; return x-(1<<32) if x&0x80000000 else x
def cmod(a,m):  # C signed remainder
    a=s32(a); r=abs(a)%m; return -r if a<0 else r
def stub_target(X,K):
    k=(K^0x4f634674)&0xffffffff
    z=cmod((k*0xf9d4f-0x215bfae2)&0xffffffff,0x1fffff)
    y=cmod((k*0x85fd-0x7a369959)&0xffffffff,0x1388)
    return ((X-y)&0xffffffff) ^ (z&0xffffffff)
SLOTS={0x00:('WriteByte',2),0x04:('WriteWord',2),0x08:('WriteDword',2),0x0C:('WriteJmp',2),0x10:('WriteHexPatch',2),
 0x14:('WriteCodePatchVA',3),0x18:('WriteLoHook',2),0x1C:('WriteHiHook',5),0x20:('CreateBytePatch',2),0x24:('CreateWordPatch',2),
 0x28:('CreateDwordPatch',2),0x2C:('CreateJmpPatch',2),0x30:('CreateHexPatch',2),0x34:('CreateCodePatchVA',3),0x38:('CreateLoHook',2),
 0x3C:('CreateHiHook',5),0x40:('ApplyAll',0),0x44:('UndoAll',0),0x48:('DestroyAll',0),0x4C:('WriteDataPatchVA',3),0x50:('CreateDataPatchVA',3),
 0x54:('GetLastPatchAt',1),0x58:('UndoAllAt',1),0x5C:('GetFirstPatchAt',1),0x60:('Write',4),0x64:('CreatePatch',4),0x68:('WriteLoHookEx',3),
 0x6C:('CreateLoHookEx',3),0x70:('WriteHexHookVA',4),0x74:('CreateHexHookVA',4),0x78:('BlockAt',1),0x7C:('BlockAllExceptVA',1),
 0x80:('WriteAsmPatchVA',2),0x84:('CreateAsmPatchVA',2),0x88:('WriteAsmHookVA',2),0x8C:('CreateAsmHookVA',2)}
IMG=b.base; IMGSZ=(len(b.img)+0xfff)&~0xfff
STACK=0x00100000; HEAP=0x02000000; FAKE=0x00080000; SENT=0x0EAD0000
mu=Uc(UC_ARCH_X86, UC_MODE_32)
mu.mem_map(IMG, IMGSZ); mu.mem_write(IMG, bytes(b.img))
mu.mem_map(STACK, 0x100000); mu.mem_map(HEAP, 0x1000000); mu.mem_map(FAKE, 0x10000)
mu.mem_map(0x400000, 0x400000)  # exe range, zero
# fake objects: wrapper W at FAKE+0x100: [vtbl=FAKE+0x200][..][+8 = real patcher R]
W=FAKE+0x100; WV=FAKE+0x200; R=FAKE+0x400; RV=FAKE+0x600; RET=FAKE+0x0; HOOKBASE=FAKE+0x1000
def w32(a,v): mu.mem_write(a, struct.pack('<I',v&0xffffffff))
def r32(a): return struct.unpack('<I', mu.mem_read(a,4))[0]
w32(W, WV); w32(W+4, 0); w32(W+8, R); w32(R, RV)
# wrapper vtable slots -> hook addresses HOOKBASE + i ; real patcher vtable -> HOOKBASE+0x100+off
for i in range(16): w32(WV+4*i, HOOKBASE+i)
for off in range(0,0x100,4): w32(RV+off, HOOKBASE+0x100+off)
mu.mem_write(HOOKBASE, b'\xc3'*0x400)
PO=FAKE+0x800; POV=FAKE+0x900
w32(PO,POV)
for off in range(0,0x100,4): w32(POV+off, HOOKBASE+0x300+off)
w32(0x102623b4, W)
GDT=FAKE+0x8000; TEB=FAKE+0x9000
def seg(base, limit, access, flags):
    d = limit & 0xffff; d |= (base & 0xffffff) << 16; d |= (access & 0xff) << 40; d |= ((limit >> 16) & 0xf) << 48; d |= (flags & 0xf) << 52; d |= ((base >> 24) & 0xff) << 56
    return struct.pack('<Q', d)
mu.mem_write(GDT, b'\0'*8 + seg(0,0xfffff,0x9a,0xc) + seg(0,0xfffff,0x92,0xc) + seg(TEB,0xfff,0x92,0x4))
mu.reg_write(UC_X86_REG_GDTR, (0, GDT, 0x20, 0x0))
mu.reg_write(UC_X86_REG_SS, 2<<3); mu.reg_write(UC_X86_REG_DS, 2<<3); mu.reg_write(UC_X86_REG_ES, 2<<3); mu.reg_write(UC_X86_REG_FS, 3<<3)
w32(TEB, 0xffffffff)
heap=[HEAP]
state={}
def hook_code(uc, addr, size, ud):
    esp=uc.reg_read(UC_X86_REG_ESP)
    if addr==0x10213a14:  # operator new(size) cdecl
        n=r32(esp+4); p=heap[0]; heap[0]+=(n+15)&~15
        uc.reg_write(UC_X86_REG_EAX,p); ret=r32(esp); uc.reg_write(UC_X86_REG_ESP,esp+4); uc.reg_write(UC_X86_REG_EIP,ret); return
    if addr==0x101b0910:
        X=r32(esp+4); K=r32(esp+8); uc.reg_write(UC_X86_REG_EAX, stub_target(X,K))
        ret=r32(esp); uc.reg_write(UC_X86_REG_ESP,esp+12); uc.reg_write(UC_X86_REG_EIP,ret); return
    if HOOKBASE<=addr<HOOKBASE+0x100:
        i=addr-HOOKBASE; ret=r32(esp)
        if i==0:   # thiscall query(1 arg)
            uc.reg_write(UC_X86_REG_EAX,0); uc.reg_write(UC_X86_REG_ESP,esp+8)
        elif i==1: # register(kind, n, obj) thiscall 3 args
            state['reg'].append((r32(esp+4),r32(esp+8),r32(esp+12))); uc.reg_write(UC_X86_REG_ESP,esp+16)
        else:
            state['other'].append(i); uc.reg_write(UC_X86_REG_ESP,esp+4)
        uc.reg_write(UC_X86_REG_EIP,ret); return
    if HOOKBASE+0x300<=addr<HOOKBASE+0x400:
        state['calls'].append(('patch.method%x'%(addr-HOOKBASE-0x300),[],None))
        ret=r32(esp); uc.reg_write(UC_X86_REG_EAX,1); uc.reg_write(UC_X86_REG_ESP,esp+8); uc.reg_write(UC_X86_REG_EIP,ret); return
    if HOOKBASE+0x100<=addr<HOOKBASE+0x300:
        off=addr-HOOKBASE-0x100; name,n=SLOTS.get(off,('slot%x'%off,4))
        args=[r32(esp+4+4*k) for k in range(n+1)]
        extra=None
        if name.endswith('VA') and n>=2:
            vp=args[-1]; strs=[]
            for k in range(64):
                p=r32(vp+4*k)
                if p==0: break
                try: strs.append(bytes(uc.mem_read(p,200)).split(b'\0')[0].decode('latin1'))
                except Exception: strs.append('?%x'%p)
            extra=strs
        state['calls'].append((name,args[1:],extra))
        ret=r32(esp); uc.reg_write(UC_X86_REG_EAX, PO); uc.reg_write(UC_X86_REG_ESP,esp+4+4*(n+1)); uc.reg_write(UC_X86_REG_EIP,ret); return
mu.hook_add(UC_HOOK_CODE, hook_code, begin=0x10213a14, end=0x10213a14)
mu.hook_add(UC_HOOK_CODE, hook_code, begin=0x101b0910, end=0x101b0910)
mu.hook_add(UC_HOOK_CODE, hook_code, begin=HOOKBASE, end=HOOKBASE+0x400)
def call(fn, args, ecx=0, maxn=20000):
    sp=STACK+0xF0000
    for a in reversed(args): sp-=4; w32(sp,a)
    sp-=4; w32(sp,RET)
    mu.reg_write(UC_X86_REG_ESP,sp); mu.reg_write(UC_X86_REG_ECX,ecx)
    for r in (UC_X86_REG_EAX,UC_X86_REG_EDX,UC_X86_REG_EBX,UC_X86_REG_ESI,UC_X86_REG_EDI,UC_X86_REG_EBP): mu.reg_write(r,0)
    mu.emu_start(fn, RET, count=maxn)
    return mu.reg_read(UC_X86_REG_EAX)
def run_site(F, args):
    real=[]; flags=[]
    for k,a in enumerate(args):
        if k==0: real.append(W); continue
        if isinstance(a,tuple) and a[0]=='stub' and a[1] is not None and a[2] is not None: real.append(stub_target(a[1],a[2])); flags.append('stub')
        elif isinstance(a,int): real.append(a); flags.append('imm')
        else: real.append(SENT+k); flags.append('runtime')
    state.update(reg=[],other=[],calls=[])
    call(F, real)
    out=[]
    for kind,n,obj in state['reg']:
        vt=r32(obj); ap=r32(vt+4)
        call(ap, [], ecx=obj)
    return state['calls'], flags, real
if __name__=='__main__':
    res={}; err=collections.Counter()
    for s,(F,args) in sorted(siteargs.items()):
        try:
            calls,flags,real=run_site(F,args); res[s]=(F,calls,flags)
        except Exception as e:
            err[str(e)[:60]]+=1; res[s]=(F,None,str(e))
    pickle.dump(res, open(paths.w('patches.pkl'),'wb'))
    print('errors', err.most_common(5))
    c=collections.Counter(len(v[1]) if v[1] is not None else -1 for v in res.values()); print('calls per site', c)
    c=collections.Counter(x[0] for v in res.values() if v[1] for x in v[1]); print(c)
