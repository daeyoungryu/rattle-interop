"""Compile and exercise this package on Linux. No data files or network APIs."""
import argparse, json, math, os, subprocess, tempfile
from pathlib import Path
BASE=Path(__file__).resolve().parent
CASES=json.loads(r'''[{"request":{"package":"visvalingamwyatt","args":[[[0,0],[1,2],[2,0]]]},"expected":["inf",2,"inf"]}]''')
LIB='rattle_visvalingamwyatt'
def same(a,b):
    if type(a) in (float,int) and type(b) in (float,int):
        return a==b if type(a)==type(b)==int else math.isclose(a,b,rel_tol=1e-12,abs_tol=1e-13)
    if isinstance(a,list) and isinstance(b,list):
        return len(a)==len(b) and all(same(i,j) for i,j in zip(a,b))
    return type(a)==type(b) and a==b
def execute(*cmd, data=None):
    return subprocess.run([str(c) for c in cmd], input=data, stdout=subprocess.PIPE,
                          check=True, timeout=360, cwd=BASE).stdout
def main():
    if not __debug__:raise RuntimeError('Run without -O')
    parser=argparse.ArgumentParser()
    parser.add_argument('--worker',type=Path, help='Trusted absolute path to the Rattle worker from this package')
    args=parser.parse_args()
    options=[]
    if args.worker is not None:
        if not args.worker.is_absolute() or not args.worker.is_file() or not os.access(args.worker,os.X_OK):
            parser.error('Use the absolute path to a trusted worker')
        os.environ['RATTLE_VISVALINGAMWYATT_WORKER']=str(args.worker)
        options=['--features','rattle-worker']
    execute('cargo','build','--locked','--release',*options)
    path=Path(os.environ.get('CARGO_TARGET_DIR',BASE/'target'))
    target=(BASE/path/'release').resolve()
    with tempfile.TemporaryDirectory() as work:
        d=Path(work)
        sources={
            'c':r'''#include "rattle_visvalingamwyatt.h"
#include <stdio.h>
int main(void) {
    uint8_t s[65536];
    size_t n=fread(s,1,sizeof s,stdin);
    rattle_visvalingamwyatt_buffer b={0};
    if (rattle_visvalingamwyatt_invoke(1,s,n,&b)) return 1;
    fwrite(b.data,1,b.len,stdout);
    rattle_visvalingamwyatt_free(&b);
    return 0;
}''',
            'cpp':r'''#include "rattle_visvalingamwyatt.hpp"
#include <iostream>
#include <iterator>
int main(){
    std::string q{std::istreambuf_iterator<char>(std::cin),{}};
    std::cout << rattle_visvalingamwyatt::json(q);
}''',
            'rs':r'''use std::io::{Read,Write};
fn main(){
    let mut q=Vec::new();
    std::io::stdin().read_to_end(&mut q).unwrap();
    assert!(rattle_visvalingamwyatt::json(b"{}").is_err());
    std::io::stdout().write_all(&rattle_visvalingamwyatt::json(&q).unwrap()).unwrap();
}''',
            'java':r'''import org.rattle.visvalingamwyatt.RattleVisvalingamwyatt;
import static java.nio.charset.StandardCharsets.UTF_8;
class Check{
    public static void main(String[] args)throws Exception{
        String q=new String(System.in.readAllBytes(),UTF_8);
        System.out.write(RattleVisvalingamwyatt.json(q).getBytes(UTF_8));
    }
}'''}
        for lang,txt in sources.items():(d/('Check.'+lang)).write_text(txt,encoding='utf8')
        for cc,lang,std in [('cc','c','c11'),('c++','cpp','c++17')]:
            execute(cc,'-std='+std,'-Werror','-Wall','-I.',d/('Check.'+lang),'-L'+str(target),
                    '-Wl,-rpath,'+str(target),'-l'+LIB,'-o',d/lang)
        execute('rustc','--edition=2021',d/'Check.rs','--crate-name','check','--extern',
                LIB+'='+str(target/('lib'+LIB+'.rlib')),'-L','dependency='+str(target/'deps'),'-o',d/'rs')
        (d/'Compile.java').write_text('''class Compile {
    public static void main(String[] a){
        if(javax.tools.ToolProvider.getSystemJavaCompiler().run(null,null,null,a)!=0)
            throw new AssertionError();
    }
}''',encoding='utf8')
        execute('java',d/'Compile.java','-encoding','UTF-8','-d',d,'RattleVisvalingamwyatt.java',d/'Check.java')
        for x in CASES:
            req=json.dumps(x['request'],ensure_ascii=False).encode()
            for cmd in ([d/'c'],[d/'cpp'],[d/'rs'],['java','-Xcheck:jni','-Djava.library.path='+str(target),'-cp',d,'Check']):
                result=json.loads(execute(*cmd,data=req))
                if not same(result,x['expected']):raise AssertionError((cmd,result,x['expected']))
        print(LIB, 'Rattle' if options else 'Rust', len(CASES),'examples passed in Rust, C, C++ and Java')
if __name__=='__main__':main()
