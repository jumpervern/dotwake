'use strict';
const fs=require('fs'),path=require('path'),vm=require('vm'),{createCanvas}=require('@napi-rs/canvas');
const [datafile,dir,width,frames]=process.argv.slice(2),a=JSON.parse(fs.readFileSync(datafile,'utf8'));
const factory=vm.runInThisContext('('+fs.readFileSync(path.join(__dirname,'../assets/scene.js'),'utf8')+')'),s=factory(a,createCanvas);
const w=Number(width),h=Math.round(w*a.h/a.w),can=createCanvas(w,h),ctx=can.getContext('2d'),n=Number(frames);
const waterFrame=Math.max(0,Math.min(Math.ceil(n*.53),n-2-Math.ceil(2.3*n/a.period)));
for(let i=0;i<n;i++){let u=i/n,t=a.period*u;
 if(u>=.18&&u<.43){let f=(u-.18)/.25,A=a.demo[0],B=a.demo[1];s.mark(A[0]+(B[0]-A[0])*f,A[1]+(B[1]-A[1])*f,t)}
 if(i===Math.ceil(n*.43))s.leave(t);
 if(a.waterDemo&&i===waterFrame)s.ripple(...a.waterDemo,t);
 s.frame(ctx,w,h,t);fs.writeFileSync(path.join(dir,String(i).padStart(4,'0')+'.png'),can.toBuffer('image/png'))}
