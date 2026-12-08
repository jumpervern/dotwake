// Canvas command adapter for the embedded offline GIF runtime. All movement,
// masking, glyph choice and demo positions are driven by the browser engine.
const art=JSON.parse(sceneJSON);
function atob(text) {const alphabet='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/', out=[];let bits=0,n=0;
 for(const ch of text){if(ch==='=')break;const k=alphabet.indexOf(ch);if(k<0)throw Error('Invalid packed points');n=n*64+k;bits+=6;if(bits>=8){bits-=8;out.push(String.fromCharCode(n>>bits));n&=(1<<bits)-1;}}return out.join('');}
const levels=new Map(Array.from({length:256},(_,i)=>['rgb('+art.ink.map((v,k)=>Math.round(art.paper[k]+(v-art.paper[k])*i/255)).join(',')+')',i]));
let tape=new Float32Array(100000), used=0;
function cmd(op,a=0,b=0,c=0,d=0,e=0){
 if(used+6>tape.length){let t=new Float32Array(tape.length*2);t.set(tape);tape=t;}tape[used++]=op;tape[used++]=a;tape[used++]=b;tape[used++]=c;tape[used++]=d;tape[used++]=e;
}
function context(id){let level=0,oval=null;return {
 set fillStyle(s){level=levels.get(s)??0},setTransform(){}, beginPath(){oval=null},moveTo(){},
 ellipse(x,y,rx,ry){oval=[x,y,rx,ry]},fill(){if(oval)cmd(id?1:2,...oval,level)},
 fillRect(){cmd(id?3:4,level)}, drawImage(){cmd(5)}, save(){cmd(6)},restore(){cmd(9)},
 arc(x,y,r){cmd(7,x,y,r)},clip(){cmd(8)},fillText(ch,x,y){cmd(10,x,y,parseFloat(this.font),ch.charCodeAt(0),level)}
}}
const main=context(0);const scene=halftoneScene(art,()=>({getContext:()=>context(1)}));
function nextFrame(i,n,w,h){used=0;const u=i/n,t=u*art.period;
 if(u>=.18&&u<.43){let f=(u-.18)/.25,A=art.demo[0],B=art.demo[1];scene.mark(A[0]+(B[0]-A[0])*f,A[1]+(B[1]-A[1])*f,t)}
 if(i===Math.ceil(n*.43))scene.leave(t);
 const water=Math.max(0,Math.min(Math.ceil(n*.53),n-2-Math.ceil(2.3*n/art.period)));
 if(art.waterDemo&&i===water)scene.ripple(...art.waterDemo,t);
 scene.frame(main,w,h,t);return tape.subarray(0,used);
}
