"""Compile semantic photo layers into a value study, print and optional standalone scene."""
import argparse,base64,html,json,math,re,struct
from pathlib import Path
import numpy as np
from PIL import Image,ImageDraw,ImageOps,ImageFilter
ROOT=Path(__file__).resolve().parents[1]
def rgb(s):
 if not isinstance(s,str) or not re.fullmatch(r'#[a-fA-F0-9]{6}',s):raise ValueError('Expected #RRGGBB')
 return [int(s[i:i+2],16) for i in (1,3,5)]
def render(photo,recipe,out,mode):
 a=json.loads(recipe.read_text(encoding='utf8')); paper=rgb(a.get('paper','#F8F3E8'));ink=rgb(a.get('ink','#194D99'))
 if paper==ink:raise ValueError('Paper and ink must differ')
 with Image.open(photo) as src:
  img=ImageOps.exif_transpose(src).convert('RGBA');bg=Image.new('RGBA',img.size,(*paper,255));bg.alpha_composite(img);img=bg.convert('RGB')
 sw,sh=a.get('space',img.size);w=int(a.get('width',720));h=round(w*sh/sw)
 if not 240<=w<=1400 or not 100<=h<=3200 or abs(sw/sh/(img.width/img.height)-1)>.02:raise ValueError('Check design dimensions and oriented source aspect')
 sx,sy=w/sw,h/sh
 def xy(p):return [p[0]*sx,p[1]*sy]
 conf=a['layers'];n=len(conf)
 if not 1<=n<=120:raise ValueError('Supply 1–120 intentional layers')
 if out.exists() and (not out.is_dir() or any(out.iterdir())):raise ValueError('Pick a new or empty output directory')
 coverage=Image.new('L',(w,h));d=ImageDraw.Draw(coverage)
 for i,c in enumerate(conf):
  if 'poly' in c:d.polygon([tuple(xy(p)) for p in c['poly']],fill=i+1)
  else:d.rectangle((0,0,w,h),fill=i+1)
 ids=np.array(coverage);field=np.zeros((h,w),'f');gray=img.convert('L').resize((w,h),Image.Resampling.LANCZOS)
 palette=np.rint(np.array(paper)+(np.array(ink)-paper)*np.arange(256)[:,None]/255).astype(np.uint8)
 groups=[];dots=[]; values_art=None
 ss=3; art=Image.new('RGB',(w*ss,h*ss),tuple(paper));pen=ImageDraw.Draw(art)
 def point(x,y,rx,ry,q,g):
  if not (0<=x<w and 0<=y<h and q>0):return
  j=int(np.clip(round(q*255),0,255));dots.append((round(x*8),round(y*8),max(1,min(65535,round(rx*20))),max(1,min(65535,round(ry*20))),j,g))
  pen.ellipse(((x-rx)*ss,(y-ry)*ss,(x+rx)*ss,(y+ry)*ss),fill=tuple(map(int,palette[j])))
 period=float(a.get('period',8))
 if not 3<=period<=20:raise ValueError('period must be 3–20 s')
 for i,c in enumerate(conf):
  motion=c.get('motion','none')
  if motion not in ('none','sway','sweep','pulse','flow'):raise ValueError('Unknown motion')
  groups.append(dict(m=motion,a=float(c.get('amp',3)),p=xy(c.get('pivot',[sw/2,sh/2])),d=math.radians(c.get('direction',0)),ph=float(c.get('phase',0))))
  inside=ids==i+1
  if not inside.any():continue
  lo,hi,v0,v1,g=c.get('tone',[10,225,0,.92,1.2]);step=float(c.get('step',5));bl=float(c.get('blur',2))
  if not (0<=lo<hi<=255 and 0<=v0<=v1<=1 and 0<g<=6 and 1.5<=step<=40 and 0<=bl<=50):raise ValueError('Invalid tone, step or blur for '+c.get('name',str(i)))
  lum=np.asarray(gray.filter(ImageFilter.GaussianBlur(bl)),dtype='f')
  t=np.clip((hi-lum)/(hi-lo),0,1)**g;b=c.get('bands',0)
  if b:
   if not 2<=b<=32:raise ValueError('bands must be 2–32')
   t=np.rint(t*(b-1))/(b-1)
  vals=v0+(v1-v0)*t;field[inside]=vals[inside]
  ys,xs=np.nonzero(inside);ang=math.radians(c.get('angle',0));C,S=math.cos(ang),math.sin(ang)
  ext=[(x*C+y*S,-x*S+y*C) for x in (min(xs),max(xs)) for y in (min(ys),max(ys))]
  pitch=step*.90;asp=float(c.get('aspect',1))
  if not .35<=asp<=3:raise ValueError('aspect outside .35–3')
  for row in range(math.floor(min(p[1] for p in ext)/pitch)-1,math.ceil(max(p[1] for p in ext)/pitch)+2):
   vv=(row+.5)*pitch
   for col in range(math.floor(min(p[0] for p in ext)/step)-2,math.ceil(max(p[0] for p in ext)/step)+2):
    uu=(col+.35+(row%2)*.5)*step;x=uu*C-vv*S;y=uu*S+vv*C
    if not (0<=x<w and 0<=y<h):continue
    xx,yy=int(x),int(y)
    if not inside[yy,xx]:continue
    val=float(vals[yy,xx])
    if val<.045:continue
    rad=step*(.085+.41*val**.73);q=.26+.74*val**.55
    point(x,y,rad*math.sqrt(asp),rad/math.sqrt(asp),q,i)
 groups.append(dict(m='none',a=0,p=[0,0],d=0,ph=0))
 valim=Image.fromarray(palette[np.rint(field*255).astype('B')]);vd=ImageDraw.Draw(valim)
 for m in a.get('marks',[]):
  pts=[xy(p) for p in m['path']];step=float(m.get('step',3));rr=float(m.get('radius',.9));q=float(m.get('strength',.65));gi=int(m.get('layer',n));at=0
  if len(pts)<2 or not(1<=step<=40 and 0<rr<=10 and 0<=q<=1 and 0<=gi<=n):raise ValueError('Invalid accent')
  vd.line([tuple(p) for p in pts],fill=tuple(map(int,palette[round(q*255)])),width=max(1,round(rr*1.7)))
  for (x,y),(X,Y) in zip(pts,pts[1:]):
   l=math.hypot(X-x,Y-y)
   if l==0:continue
   while at<=l:point(x+(X-x)*at/l,y+(Y-y)*at/l,rr,rr,q,gi);at+=step
   at-=l
 if not dots:raise ValueError('No visible ink: inspect subject polygons and tones')
 out.mkdir(parents=True,exist_ok=True);valim.save(out/'values.png');art.resize((w*2,h*2),Image.Resampling.LANCZOS).save(out/'print.png')
 if mode=='static':return
 runs=[];prev=None;wi=[i+1 for i,c in enumerate(conf) if c.get('motion')=='flow']
 if wi:
  for y,row in enumerate(np.isin(ids,wi)):
   r=np.flatnonzero(np.diff(np.r_[False,row,False])).tolist()
   if r!=prev:runs.append([y,r]);prev=r
 title=str(a.get('title','半调点阵'));demo=[xy(p) for p in a.get('demo',[[sw*.45,sh*.47],[sw*.55,sh*.52]])];wd=xy(a['waterDemo']) if 'waterDemo' in a else None
 if len(demo)!=2:raise ValueError('demo takes two points')
 if wd and (not 0<=wd[0]<w or not 0<=wd[1]<h or ids[int(wd[1]),int(wd[0])] not in wi):raise ValueError('waterDemo must be inside visible flow layer')
 enc=base64.b64encode(b''.join(struct.pack('<HHHHBB',*p) for p in dots)).decode()
 data=dict(w=w,h=h,paper=paper,ink=ink,period=period,groups=groups,dots=enc,demo=demo,waterDemo=wd,runs=runs)
 blob=json.dumps(data,separators=(',',':'))
 tpl=(ROOT/'assets/page.html').read_text();tpl=tpl.replace('%%ENGINE%%',(ROOT/'assets/scene.js').read_text()).replace('%%DATA%%',blob).replace('%%TITLE%%',html.escape(title,quote=True)).replace('%%PAPER%%','#'+bytes(paper).hex()).replace('%%INK%%','#'+bytes(ink).hex()).replace('%%RATIO%%',str(w/h))
 (out/'interactive.html').write_text(tpl,encoding='utf8')
if __name__=='__main__':
 pr=argparse.ArgumentParser(description=__doc__);pr.add_argument('photo',type=Path);pr.add_argument('recipe',type=Path);pr.add_argument('out',type=Path);pr.add_argument('--mode',choices=['static','interactive'],default='interactive');args=pr.parse_args();render(args.photo,args.recipe,args.out,args.mode)
