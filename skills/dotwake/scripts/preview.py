"""Render an offline HTML's scene data with this skill's own local renderer and encode a looping GIF."""
import argparse,json,math,os,tempfile,subprocess,shutil,re
from pathlib import Path
from PIL import Image
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('page',type=Path);p.add_argument('gif',type=Path);p.add_argument('--width',default=400,type=int);p.add_argument('--fps',default=15,type=int);a=p.parse_args()
 if a.gif.exists():p.error('Choose an unused GIF destination')
 if not 160<=a.width<=900 or not 5<=a.fps<=30:p.error('width 160–900, fps 5–30')
 s=re.search(r'<script id="art" type="application/json">([^<]+)</script>',a.page.read_text())
 if not s:p.error('Missing dotwake scene')
 data=json.loads(s[1]);n=round(a.fps*data['period'])
 if not 3<=data['period']<=20:p.error('Invalid period')
 node=os.environ.get('HALFTONE_NODE') or shutil.which('node')
 if not node:p.error('Node unavailable')
 palette=[]
 for i in range(256):palette.extend(round(x+(y-x)*i/255) for x,y in zip(data['paper'],data['ink']))
 pp=Image.new('P',(1,1));pp.putpalette(palette)
 with tempfile.TemporaryDirectory(prefix='halftone-') as tmp:
  root=Path(tmp);raw=root/'scene.json';raw.write_text(s[1]);subprocess.run([node,str(Path(__file__).with_name('frames.cjs')),str(raw),str(root),str(a.width),str(n)],check=True)
  frames=[]
  for f in sorted(root.glob('*.png')):
   with Image.open(f) as im:frames.append(im.convert('RGB').quantize(palette=pp,dither=Image.Dither.NONE))
  ticks=round(100*data['period']);dur=[10*(round((i+1)*ticks/n)-round(i*ticks/n)) for i in range(n)]
  dest=root/'clip.gif';frames[0].save(dest,save_all=True,append_images=frames[1:],duration=dur,loop=0,disposal=1,optimize=True);a.gif.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(dest,a.gif)
if __name__=='__main__':main()
