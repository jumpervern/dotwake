function halftoneScene(a,factory){
 const {w,h}=a,T=Math.PI*2,clamp=(x,l=0,r=1)=>Math.min(r,Math.max(l,x));
 const colors=Array.from({length:256},(_,i)=>'rgb('+a.ink.map((v,k)=>Math.round(a.paper[k]+(v-a.paper[k])*i/255)).join(',')+')');
 const raw=Uint8Array.from(atob(a.dots),c=>c.charCodeAt(0)),dv=new DataView(raw.buffer),still=[],live=[];
 for(let o=0;o<raw.length;o+=10){let g=a.groups[raw[o+9]],x=dv.getUint16(o,true)/8,y=dv.getUint16(o+2,true)/8;
  (g.m==='none'?still:live).push({x,y,rx:dv.getUint16(o+4,true)/20,ry:dv.getUint16(o+6,true)/20,c:raw[o+8],g,i:o/10,s:(o*1031%7207)/7207,proj:(x*Math.cos(g.d)+y*Math.sin(g.d))/w});}
 const waterRows=[];let r=0;if(a.runs.length)for(let y=0;y<h;y++){while(r+1<a.runs.length&&a.runs[r+1][0]<=y)r++;waterRows.push(a.runs[r][1]);}
 function wet(x,y){let row=waterRows[Math.floor(y)];if(row)for(let k=0;k<row.length;k+=2)if(x>=row[k]&&x<row[k+1])return true;return false;}
 const dots='01:+/=*';let pointer=null,trail=[],waves=[],cache=null,lastW=0,lastH=0;
 function mark(x,y,t){if(pointer&&Math.hypot(x-pointer.x,y-pointer.y)>12){trail.push({...pointer,t});if(trail.length>5)trail.shift()}pointer={x,y};}
 function leave(t){if(pointer)trail.push({...pointer,t});pointer=null;if(trail.length>5)trail.shift()}
 function ripple(x,y,t){if(!wet(x,y))return false;waves.push({x,y,t});if(waves.length>4)waves.shift();return true}
 function draw(c,x,y,rx,ry,v){c.fillStyle=colors[clamp(Math.round(v),0,255)];c.beginPath();c.ellipse(x,y,rx,ry,0,0,T);c.fill()}
 function frame(c,W,H,t,quiet=false){
  const sx=W/w,sy=H/h;if(W!==lastW||H!==lastH){lastW=W;lastH=H;cache=factory(W,H);let d=cache.getContext('2d');d.fillStyle=colors[0];d.fillRect(0,0,W,H);d.setTransform(sx,0,0,sy,0,0);for(const p of still)draw(d,p.x,p.y,p.rx,p.ry,p.c);}
  c.setTransform(1,0,0,1,0,0);c.drawImage(cache,0,0);c.setTransform(sx,0,0,sy,0,0);const phase=T*t/a.period,R=Math.min(w,h)*.086;
  trail=trail.filter(f=>t-f.t<.84);const fields=quiet?[]:trail.map(f=>({...f,k:(1-(t-f.t)/.84)**2}));if(pointer&&!quiet)fields.push({...pointer,k:1});
  function paint(p,x,y,col,rad=1){let best=0,dx=0,dy=0;
   for(const f of fields){let vx=x-f.x,vy=y-f.y,dd=vx*vx+vy*vy;if(dd>=R*R)continue;let l=Math.sqrt(dd),k=(1-l/R)**1.5*f.k;if(k>best){best=k;dx=vx/(l||1);dy=vy/(l||1)}}
   if(best){x+=dx*R*.30*best;y+=dy*R*.30*best;col+=best*45;rad*=1+.4*best;}
   if(best>.12&&p.s<.28){c.fillStyle=colors[clamp(Math.round(col),0,255)];c.fillText(dots[(p.i+Math.floor(t*5))%dots.length],x,y);}
   else draw(c,x,y,p.rx*rad,p.ry*rad,col);
  }
  c.font=Math.max(7,w*.012)+'px monospace';c.textAlign='center';c.textBaseline='middle';
  if(fields.length){c.save();c.beginPath();for(const f of fields){c.moveTo(f.x+R,f.y);c.arc(f.x,f.y,R,0,T)}c.clip();c.fillStyle=colors[0];c.fillRect(0,0,w,h);
   for(const p of still)if(fields.some(f=>Math.abs(p.x-f.x)<R+5&&Math.abs(p.y-f.y)<R+5))paint(p,p.x,p.y,p.c);c.restore();}
  for(const p of live){let x=p.x,y=p.y,col=p.c,rad=1;let g=p.g,q=phase+T*g.ph;
   if(!quiet){if(g.m==='sway'){let lever=(g.p[1]-p.y)/(h*.24);x+=g.a*lever*Math.sin(q);y+=g.a*.19*(p.x-g.p[0])/(w*.21)*Math.sin(q);}
    else if(g.m==='sweep'){let k=(.5+.5*Math.cos(T*p.proj-q))**9;col-=Math.min(100,g.a*8)*k;rad*=1-Math.min(.5,g.a*.036)*k;}
    else if(g.m==='pulse'){let k=.5+.5*Math.cos(q);rad*=1+.035*g.a*k;col+=g.a*4*k;}
    else if(g.m==='flow'){x+=g.a*Math.sin(.026*x+.13*y-q);y+=g.a*.18*Math.sin(.021*x+.07*y+q);if(!wet(x,y))continue;col+=18*Math.sin(.03*x+.06*y-q);}}
   paint(p,x,y,col,rad);
  }
  waves=waves.filter(f=>t-f.t<2.3);if(!quiet)for(const f of waves){const age=t-f.t;for(let j=0;j<3;j++){let age2=age-j*.14;if(age2<=0)continue;let rad=age2*w*.14,N=Math.max(9,Math.ceil(rad*1.65));for(let i=0;i<N;i++){let ang=i/N*T,x=f.x+rad*Math.cos(ang),y=f.y+rad*.30*Math.sin(ang);if(wet(x,y))draw(c,x,y,.85,.62,235*(1-age/2.3));}}}
  c.setTransform(1,0,0,1,0,0);
 }
 return {frame,mark,leave,ripple};
}
