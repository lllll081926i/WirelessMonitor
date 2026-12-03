import re,json,os
SRC=os.environ.get('VGN_PRETTY','raw/pretty/web_index.pretty.js')
OUT=os.path.join('data','enums.json')
if not os.path.exists(SRC):
    raise SystemExit('源文件不存在：%s（见 docs/15 §9.8）' % SRC)
src=open(SRC,encoding='utf-8',errors='replace').read()
out={}
for m in re.finditer(r'([A-Za-z_$][\w$]*) = \(\(e\) => \(', src):
    name=m.group(1); start=m.end()
    end=src.find('('+name+' || {})',start)
    if end<0: continue
    body=src[start:end]
    pairs={n:int(v) for n,v in re.findall(r'e\[\(?e\.(\w+)\s*=\s*(-?\d+)\)?\]',body)}
    pairs.update({n:int(v) for n,v in re.findall(r'e\[(\w+)\s*=\s*(-?\d+)\]',body)})
    if len(pairs)>=2: out[name]=pairs
json.dump(out,open(OUT,'w',encoding='utf-8'),indent=1,ensure_ascii=False)
print('enums',len(out))
for k,v in out.items(): print(' ',k,len(v))
