"""Materializa adaptadores por projeto. Python 3.11+."""
import argparse,json,tomllib
from pathlib import Path
def quote(v):
 return json.dumps(v,ensure_ascii=False)
def render():
 data=json.loads(Path(__file__).with_name("fonte.json").read_text(encoding="utf8"))
 files={}
 for group in ["skills","personas"]:
  for v in data[group].values():
   n=v["name"]
   if not n.startswith("ps5-") or not n.replace("-","").isalnum(): raise ValueError(n)
   md="---\nname: "+n+"\ndescription: "+quote(v["description"])+"\n---\n\n"+v["body"]+"\n"
   if group=="skills":
    for folder in [".agents",".claude"]:
     files[folder+"/skills/"+n+"/SKILL.md"]=md
   else:
    files[".claude/agents/"+n+".md"]=md
    t="name = "+quote(n)+"\ndescription = "+quote(v["description"])+"\ndeveloper_instructions = "+quote(v["body"])+"\n"
    if tomllib.loads(t)["name"]!=n: raise ValueError(n)
    files[".codex/agents/"+n+".toml"]=t
 if len(files)!=58: raise ValueError("Catálogo incompleto")
 return files
if __name__=="__main__":
 p=argparse.ArgumentParser()
 p.add_argument("project",type=Path)
 p.add_argument("--cli",choices=["ambos","claude","codex"],default="ambos")
 p.add_argument("--apply",action="store_true")
 a=p.parse_args()
 root=a.project.resolve(strict=True)
 if not root.is_dir() or root==Path.home().resolve() or root.parent==root: p.error("Informe a pasta do projeto.")
 todo=[]
 for rel,body in render().items():
  if a.cli!="ambos" and (a.cli=="claude")!=rel.startswith(".claude/"): continue
  f=root/rel
  if f.resolve()!=f or any(q.exists() and not q.is_dir() for q in f.parents): p.error("Caminho inseguro "+rel)
  if f.exists():
   if f.is_file() and f.read_bytes()==body.encode(): continue
   p.error("Conflito, nenhum arquivo gravado: "+rel)
  todo.append((f,body))
 for f,body in todo:
  print(f.relative_to(root))
  if a.apply:
   f.parent.mkdir(parents=True,exist_ok=True)
   with f.open("xb") as stream: stream.write(body.encode())
 print(len(todo),"criados" if a.apply else "previstos")
