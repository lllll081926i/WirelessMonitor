import re,sys,os,json
SOURCES=[('raw/pretty/web_index.pretty.js','raw/classes/web'),
         ('raw/pretty/app_renderer_index.pretty.js','raw/classes/app')]
def extract(path,outdir):
    s=open(path,encoding='utf-8',errors='replace').read()
    os.makedirs(outdir,exist_ok=True)
    res=[]
    for m in re.finditer(r'(?m)^\s*(?:class\s+([A-Za-z_$][\w$]*)\s*(?:extends\s+[\w$.]+)?\s*\{)', s):
        name=m.group(1); start=m.start(1)
        # find body start
        b=s.index('{',m.end()-1)
        depth=0;i=b
        while i<len(s):
            c=s[i]
            if c=='{':depth+=1
            elif c=='}':
                depth-=1
                if depth==0: break
            i+=1
        body=s[m.start():i+1]
        line=s[:m.start()].count('\n')+1
        fn=f"{outdir}/{name}@{line}.js"
        open(fn,'w',encoding='utf-8').write(body)
        res.append((name,line,len(body),fn))
    return res
if __name__=='__main__':
    for path,outdir in SOURCES:
        if not os.path.exists(path):
            print('跳过（源文件不存在）:', path)
            continue
        r=extract(path,outdir)
        print(path,len(r))
        for name,line,ln,fn in r: print(' ',name,line,ln)
