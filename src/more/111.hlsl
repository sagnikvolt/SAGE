// name: Koi Dream
// shelves: Calm, Nature
// day: Evening, Night
// effort: 158
// colours: 0b3636 fbeed2 e8bf66 f0b6a6
// night: yes
// dial: 4
// clock: 0.205 0.225
// widgets: 0.19
// stamp: 8
#define FOCUS .66
static const float DOWN=840;
#define PONDS 9
static const float4 POND_AT[9]={float4(254,1550,374,186),float4(944,1243,182,230),float4(981,1550,134,112),float4(630,1550,194,153),float4(749,1243,193,270),float4(1417,1243,220,177),float4(0,1550,252,226),float4(826,1550,153,128),float4(1128,1243,287,230)};
static const float4 POND_ON[9]={float4(1272,-6,1450,55),float4(1488,101,1630,247),float4(1306,154,1374,210),float4(1417,464,1510,535),float4(1477,332,1636,453),float4(1266,321,1379,404),float4(6,667,166,779),float4(181,771,253,832),float4(1334,210,1482,345)};
static const int POND_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,1,2,3,5,7,7,7,7,7,7,7,7,7,7,7,7,8,11,14,18,21,21,21,21,21,21,21,21,21,21,21,21,22,25,29,34,37,37,37,37,37,37,37,37,37,37,37,37,38,40,43,47,50,50,50,50,50,50,50,50,50,50,50,50,51,53,57,61,64,64,64,64,64,64,64,64,64,64,64,64,65,66,69,72,74,75,76,77,77,77,77,77,77,77,77,77,77,77,79,81,83,84,86,88,89,89,89,89,89,89,89,89,89,89,89,89,89,90,92,94,95,95,95,95,95,95,95,95,95,95,95,95,95};
static const int POND_IN[95]={0,0,0,0,1,0,1,0,0,2,8,0,2,8,0,1,2,8,0,1,8,5,2,5,8,2,4,5,8,1,2,4,5,8,1,4,8,5,5,8,4,5,8,1,4,5,8,1,4,8,5,5,8,3,4,5,8,3,4,5,8,3,4,8,5,5,3,4,5,3,4,5,3,4,6,6,6,3,4,3,4,3,4,6,6,7,6,7,7,6,6,7,6,7,7};
#define RED V(0,936),V(778,305),DOWN
#define RED_ 0,936,778,305
#define GOLD V(780,936),V(765,305),DOWN
#define GOLD_ 780,936,765,305
#define INK V(0,1243),V(747,305),DOWN
#define INK_ 0,1243,747,305
// One sector per swimmer. Measured along the centre line, each has 700 px
// of water for a 550 px body, including a clear glide behind the tail.
float4 swimmer(V d,float phase){
 float r=length(d);
 [branch]if(abs(r-334)>165)return 0;
 float lane=frac((phase-atan2(d.y,d.x))/TAU)*3;
 float j=floor(lane),s=frac(lane);
 float drive=sin(T*.67+j*2.1);
 float x=s*700/.76+28*drive;
 float t=saturate(x/755);
 float pulse=T*2.55+.85*drive+j*2;
 float y=(r-334-19*sin(T*.38+j*2.5-t*1.7))/.76;
 y+=(3+48*t*t)*sin(pulse-4.8*t)*(.77+.23*cos(T*.67+j*2.1));
 float fan=smoothstep(92,156,x)*smoothstep(415,255,x)*smoothstep(39,90,abs(y));
 x-=fan*20*sin(pulse*.51+sign(y)*.8);
 y*=1+fan*.10*cos(pulse*.51);
 V st=V(x,152.5+y);
 if(j<.5)return part(st,GOLD);
 if(j<1.5)return part(st,RED);
 return part(st,INK);
}
V move(V u){return 0;}
float ripple(float d,float age){
 float r=d-age*87;
 return smoothstep(0,.42,age)*smoothstep(5.7,2.4,age)*
 (smoothstep(3.4,0,abs(r))+.51*smoothstep(2.6,0,abs(r+19))-.44*smoothstep(6,0,abs(r-5)));
}
C life(V u,V p,C c){
 V q=u*V(1664,936);
 float a=T-15,cycle=TAU*a/60;
 V centre=V(877+88*cos(cycle),463+13*sin(cycle*3));
 float phase=cycle*2-.24+.075*sin(.62*a);
 V d=q-centre;
 // Narrow, broken glints on open wave fronts. Phase increases along y.
 V water=p+V(-.012,.008)*T;
 float web=water.y*14+water.x*3+.54*sin(water.x*13+.19*T)+.29*sin(water.x*31-.28*T);
 float glow=smoothstep(.042,.0,abs(frac(web)-.5))*smoothstep(.47,.81,N(water*17+.035*T));
 c+=C(.012,.036,.032)*glow+.26*C(1,.8,.4)*sparks(p+4,8);
 float4 f=swimmer(d,phase);
 c*=1-.32*swimmer(d-V(15,23),phase).a;
 c=lerp(c,f.rgb*(.96+.19*glow),f.a*.976);
 // A surface kiss at the flower, then another at the far end of the pond.
 float age=frac(a/60)*60;
 float ring=ripple(length(q-V(1265,345)),age)+.66*ripple(length(q-V(576,530)),frac((a-15)/60)*60);
 c+=C(.93,.81,.53)*ring*(.10+.14*N(p*14+.06*T));
 [branch]if((q.x>1230&&q.y<650)||(q.x<355&&q.y>640)){
   int cell=int(q.y/104)*16+int(q.x/104);
   [loop]for(int k=POND_GO[cell];k<POND_GO[cell+1];k++){
     int i=POND_IN[k];float4 loc=POND_ON[i],at=POND_AT[i];
     float lag=age-length(loc.zw-V(1265,345))/87;
     float bob=smoothstep(-.55,.4,lag)*smoothstep(4,0,lag)*sin(4*lag);
     float h=T*.53+1.74*i;
     V drift=V(2.8*sin(h)+3.7*bob,2.6*cos(h*.83+i)-2*bob);
     V z=turn(q-loc.zw-drift,.019*sin(h*.76+i)+.023*bob);
     // Neighbouring pads share the current where one was cut behind another.
     // Keep the cropped edges in frame while the free tips turn.
     V local=q-loc.zw;
     float seam=min(length((q-V(1555,142))/V(140,58)),
                    length((q-V(1515,520))/V(92,105)));
     seam=min(seam,length((q-V(212,829))/V(64,89)));
     V flow=V(2.4*sin(.51*T+q.y*.005),2.6*cos(.43*T+q.x*.006));
     V offset=lerp(-flow,z-local,smoothstep(.74,1.36,seam));
     offset.y=lerp(2,offset.y,smoothstep(0,65,q.y));
     offset.x=lerp(-2,offset.x,smoothstep(0,68,1664-q.x));
     z=local+offset;
     if(i==8){
       float tip=smoothstep(25,112,length(z));
       z.y*=1+tip*(.022*sin(T*.71)+.043*bob);
       z.x*=1+tip*(.012*sin(T*.71+z.x*.017)-.019*bob);
     }
     float4 leaf=part(z+loc.zw-loc.xy,at.xy,at.zw,DOWN);
     c=lerp(c,leaf.rgb*(1+.035*sin(h)+.05*bob),leaf.a);
   }
 }
 float gilt=smoothstep(.16,.39,c.r-c.b)*smoothstep(.05,.18,c.g-c.b);
 return c+C(1,.84,.44)*.26*gilt*pow(saturate(.5+.5*sin(p.x*7+p.y*5-T*.8)),6);
}
