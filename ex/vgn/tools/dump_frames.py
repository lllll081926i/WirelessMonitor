import re,sys,json,os
SRC=os.environ.get('VGN_PRETTY','raw/pretty')
def dump(name,out):
    path=os.path.join(SRC,name)
    if not os.path.exists(path):
        print('跳过（源文件不存在）:',path); return
    os.makedirs(os.path.dirname(out) or '.',exist_ok=True)
    s=open(path,encoding='utf-8',errors='replace').read()
    lines=s.split('\n')
    # index of line starts
    starts=[0]
    for ln in lines: starts.append(starts[-1]+len(ln)+1)
    def lineof(pos):
        import bisect
        return bisect.bisect_right(starts,pos)
    # find enclosing method: search backwards for a line matching ^  (async )?name(  with 2-space indent
    res=[]
    for m in re.finditer(r'Uint8Array\.of\(',s):
        pos=m.start()
        ln=lineof(pos)
        depth=0;i=m.end()-1
        while i<len(s):
            if s[i]=='(':depth+=1
            elif s[i]==')':
                depth-=1
                if depth==0:break
            i+=1
        args=s[m.end():i]
        # find enclosing method name
        name='?'
        for k in range(ln-1,max(0,ln-80),-1):
            l=lines[k-1]
            mm=re.match(r'^  (?:async )?([A-Za-z_$][\w$]*)\s*\(', l)
            if mm: name=mm.group(1); break
            mm=re.match(r'^  (?:static )?([A-Za-z_$][\w$]*)\s*=\s*', l)
            if mm: name=mm.group(1); break
        res.append((ln,name,args.replace('\n',' ').strip()))
    with open(out,'w',encoding='utf-8') as f:
        for ln,name,args in res:
            f.write(f'L{ln}\t{name}\tUint8Array.of({args})\n')
    print(out,len(res))
dump('web_index.pretty.js','data/frames_web.tsv')
dump('app_renderer_index.pretty.js','data/frames_app.tsv')
