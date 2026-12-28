// name: Lantern River
// shelves: Nature, Calm, Adventure
// day: Evening, Night
// effort: 210
// colours: 2a1838 fff0d2 ffc05a c77fb4
// night: yes
// dial: 0
// clock: 0.215 0.135
// widgets: 0.17
// stamp: 15
#define FOCUS .62
static const float DOWN=780;
#define WILLOWS 12
static const float4 WILLOW_AT[12]={float4(755,1232,54,188),float4(625,1232,53,221),float4(62,1232,75,342),float4(392,1232,73,231),float4(337,1232,53,235),float4(139,1232,51,342),float4(0,1232,60,348),float4(192,1232,66,310),float4(260,1232,75,310),float4(467,1232,76,228),float4(545,1232,78,225),float4(680,1232,73,197)};
static const float4 WILLOW_ON[12]={float4(707,172,730,108),float4(747,138,773,108),float4(788,135,824,108),float4(839,149,878,108),float4(897,155,922,108),float4(932,135,956,108),float4(963,135,994,108),float4(1003,149,1034,108),float4(1039,147,1078,108),float4(1094,132,1130,108),float4(1148,155,1184,108),float4(1202,161,1242,108)};
#define IRISS 8
static const float4 IRIS_AT[8]={float4(1110,1582,57,44),float4(1236,1582,52,41),float4(919,1582,73,58),float4(832,1582,85,63),float4(994,1582,68,55),float4(1064,1582,44,45),float4(1169,1582,65,43),float4(1290,1582,44,36)};
static const float4 IRIS_ON[8]={float4(1047,414,1075,467),float4(1106,373,1131,424),float4(1433,397,1465,461),float4(1471,407,1516,485),float4(1540,361,1574,427),float4(1,428,20,477),float4(31,431,64,480),float4(91,473,113,516)};
#define GRASSS 11
static const float4 GRASS_AT[11]={float4(1485,1232,90,113),float4(1577,1232,87,110),float4(1347,1232,136,115),float4(0,1582,114,103),float4(1200,1232,145,126),float4(552,1582,135,81),float4(689,1582,57,75),float4(319,1582,96,90),float4(217,1582,100,92),float4(116,1582,99,102),float4(748,1582,82,75)};
static const float4 GRASS_ON[11]={float4(1531,335,1590,418),float4(1561,395,1633,485),float4(1410,381,1468,476),float4(1419,431,1481,540),float4(1470,390,1553,488),float4(1478,461,1552,553),float4(1591,328,1640,381),float4(1485,328,1512,383),float4(1060,406,1131,508),float4(1039,393,1060,474),float4(1086,393,1156,448)};
#define PETALS 6
static const float4 PETAL_AT[6]={float4(1336,1582,59,34),float4(1543,1582,56,30),float4(0,1687,59,26),float4(1601,1582,56,30),float4(1474,1582,67,32),float4(1397,1582,75,34)};
static const float4 PETAL_ON[6]={float4(158,747,188,760),float4(240,739,269,752),float4(249,822,280,836),float4(509,780,538,792),float4(1318,877,1345,892),float4(1387,900,1428,917)};
#define SWAN V(811,1232),V(233,150),DOWN
#define SWAN_ 811,1232,233,150
#define CYGNET V(417,1582),V(133,84),DOWN
#define CYGNET_ 417,1582,133,84
#define KOI V(1046,1232),V(152,132),DOWN
#define KOI_ 1046,1232,152,132
static const float FLOW=.115;
/// Where the river is: not on the banks and not on the rock at the left
float wet106(V q){
 float far=lerp(478,490,smoothstep(300,700,q.x))+smoothstep(420,0,q.x)*66,right=478+lerp(0,170,saturate((q.x-880)/640));
 return smoothstep(0,14,q.y-max(far,q.x>880?right:0))*smoothstep(1,1.18,length((q-V(88,742))/V(150,78)));
}
/// The place that the current brings here from `by` farther up, or down when it is negative
V stream(V q,float by){float z=312/max(q.y-486,3),k=z/max(z+by,.2);return V(505+(q.x-505)*k,486+(q.y-486)*k);}
/// Lanterns come down the river from under the bridge. `s` is the size: 1 as in the painting, small when far.
float size_(int i){float z=11.2-frac((T*FLOW+i*1.2)/10.8)*10.8;return 1/z;}
/// How far to the right the river has carried it
float lane(float s){float o=max(s-.95,0);return 505+595*s+620*o*sqrt(sqrt(o));}
V place(float s,int i){V a=V(lane(s),488+312*s);return a+V((26*sin(T*.23+i*2.4)+16*sin(i*4.1))*s,(3.2*sin(T*.83+i*1.7))*s);}
/// `d` from the front corner of its raft, in points of the big one
float4 lantern(V d,float s){
 V q=d+V(206,278);
 float4 a=s>.62?float4(0,936,386,290):s>.27?float4(392,936,193,145):float4(592,936,96,72);return part(q*(s>.62?1:s>.27?.5:.25),a.xy,a.zw,DOWN);
}
V move(V u){
 V a=u*0;
 // Willow hair, thin and long: far strands late, near strands early
 a+=hang(u,V(.960,.00),V(.055,.24),.0045,2.5);
 a+=hang(u,V(.080,.19),V(.105,.33),.0050,3.4);
 return a;
}
float gust(){return pow(saturate(sin(T*.29)),6)+.6*pow(saturate(sin(T*.47+2)),8);}
/// Petals ride down the river on the same current as the lanterns, turning slowly
void petal(V q,inout C c){
 V here=0;float size=0;int who=-1;
 [loop]for(int i=0;i<8;i++){
  float z=9.5-frac((T*FLOW+i*1.11)/8.9)*8.9,s=1/z;[branch]if(abs(q.y-488-312*s)>34*s+4||s<.105)continue;float o=(rnd(V(i,7))*2-1);o=sign(o)*(.30+.75*abs(o));
  V at=V(560+470*s+1000*o*s+22*s*sin(T*.4+i*2),488+312*s+3*s*sin(T*.9+i)),d=(q-at)/(s*.95);
  if(abs(d.x)<60&&abs(d.y)<34){here=d;size=s;who=i;}
 }
 [branch]if(who>=0){
  int i=who;float s=size;V d=here;
  int k=i%PETALS;float4 a=PETAL_AT[k];float r=T*(.16+.1*frac(i*.37))*(i&1?1:-1)+i,x=cos(r);
  d=V(d.x*x+d.y*2.2*sin(r),-d.x*.42*sin(r)+d.y*x);
  float4 f=part(d+a.zw/2,a.xy,a.zw,DOWN),h=part(V(d.x,-(d.y-9))+a.zw/2,a.xy,a.zw,DOWN);float seen=smoothstep(.105,.17,s);
  c*=1-.35*h.a*seen;c=lerp(c,f.rgb*(.80+.25*s),f.a*seen);
 }
}
// ---- A swan and her two cygnets swim their own round on the open water left of the lanterns' lane. They never come to a lantern:
// team/layers/paths106.py has the same numbers and proves it. Their round takes half the lanterns' round, on the same clock.
float4 birdat(int n){
 float u=frac(T*(FLOW/10.8)*2.-(n==0?0.:n==1?12.6/46.9565:20.9/46.9565));
 float th=TAU*u+.34*sin(2.*TAU*u);
 V at=V(265.+162.*cos(th),637.-35.7*sin(th)+(n==0?0.:n==1?-1.4:1.4));
 return float4(at,(at.y-488.)/212.,clamp(sin(th)*3.5,-1.,1.));   // place, size, and +1 heading left, -1 heading right
}
// `d` from the waterline under the middle of the bird, in its own size, turned the way the sprite looks
float4 swan(V d,int n){
 float up=smoothstep(-55,-140,d.y),nod=sin(T*(n?1.7:1.05)+n*2);
 d.x-=(n?5:9)*up*nod;d.y-=(n?3:2.5)*up*sin(T*(n?1.7:1.05)+n*2+1);
 d=turn(d,.018*sin(T*1.2+n*1.7));
 float4 a=n?float4(CYGNET_):float4(SWAN_);return part(d+(n?V(66,81):V(116,147)),a.xy,a.zw,DOWN);
}
void over(inout float4 o,C l,float a){o=o*(1-a)+float4(l*a,a);}
// the warm light of all the lanterns that falls on something at `q`
float lamps(V q){
 float l=0;
 [loop]for(int i=0;i<9;i++){float s=size_(i);l+=smoothstep(.09,.11,s)*saturate(s*1.4)*glow(q-place(s,i)+V(0,110*s),170+330*s);}
 return saturate(l);
}
// one bird, its mirror, shadow and the lines on the water behind it; `way` +1 looking left, -1 looking right
void onebird(V q,int n,V at,float s,float way,float speed,float weight,inout float4 o){
 V d=(q-at)/s;d.y-=(1.3*sin(T*2.2+n*2))/s;
 float wide=max(abs(way),.42),sg=way<0?-1.:1.,half_=n?66.:117.;
 [branch]if(abs(d.x)<half_*1.25+40&&d.y>-170&&d.y<175){
  float4 t=o;
  V m=V(d.x*sg/wide,d.y);
  float w=d.x*sg/(n?.6:1.),e=abs(abs(d.y-3)-(w+60)*.17);
  t.rgb+=C(.85,.62,.42)*(n?.11:.17)*smoothstep(5,0,e)*smoothstep(150,40,w)*smoothstep(-70,-30,w)*(.6+.4*sin(w*.16-T*3))*speed;
  [branch]if(d.y>-2){
   V mm=V(m.x+(2+.09*d.y)*sin(d.y*.16-T*2.4+n)+2*sin(d.y*.37+T*3.4),-d.y*1.05);float4 r=swan(mm,n);
   over(t,r.rgb*C(.55,.62,.60),r.a*.62*smoothstep(150,20,d.y)*(.70+.30*sin(d.y*.24-T*2.7))*wet106(q));
  }
  over(t,0,.40*glow(d*V(1,5),n?40:76)*wet106(q));
  float4 f=swan(m,n);f.a*=smoothstep(1.5,-1.5,d.y+1.2*sin(d.x*.12+T*3));
  [branch]if(f.a>.004){
   float warm=lamps(at+V(0,-50*s));
   // cool evening on the whole bird, the lanterns' gold on the side that faces them (they are to the right)
   C lit=lerp(C(.80,.77,.96),C(1.20,.95,.66),warm*(.35+.65*smoothstep(-half_*.7,half_*.7,d.x+.25*(d.y+60))));
   over(t,f.rgb*lit,f.a);
  }
  t.rgb+=C(1,.86,.70)*.30*smoothstep(2.6,.6,abs(d.y-1.2*sin(d.x*.12+T*3)))*smoothstep(half_*.62,half_*.4,abs(d.x))*weight;
  o=lerp(o,t,weight);
 }
}
/// All three as one layer (colour already times cover), the farthest first
float4 swans(V q){
 float4 o=0;
 [branch]if(q.x<680&&q.y>440&&q.y<860){
  float4 b0=birdat(0),b1=birdat(1),b2=birdat(2);
  int i0=(b0.y<=b1.y&&b0.y<=b2.y)?0:(b1.y<=b2.y?1:2),i2=(b0.y>b1.y&&b0.y>b2.y)?0:(b1.y>b2.y?1:2),i1=3-i0-i2;
  [unroll]for(int k=0;k<3;k++){
   int n=k==0?i0:k==1?i1:i2;float4 b=n==0?b0:n==1?b1:b2;
   // While it turns, the one view melts into the other in a short moment
   float other=b.w<0?-1.:1.,mix_=saturate(.5+b.w*other*.5/.07);
   onebird(q,n,b.xy,b.z,b.w,abs(b.w),1.,o);
   [branch]if(abs(b.w)<.07)onebird(q,n,b.xy,b.z,-b.w-.0001*other,abs(b.w),1.-mix_,o);
  }
 }
 return o;
}
/// Now and then a koi leaps, and rings run out where it left the water and where it falls in
void koi(V q,inout C c){
 float t=frac(T/23.+.70)*23;
 // in front of the swans' water and left of the lanterns' lane
 [branch]if(t<6&&q.y>520&&q.x>230&&q.x<830){
  float x=t/1.35;V a=V(625,886),b=V(438,898);
  [unroll]for(int n=0;n<2;n++){
   float z=t-(n?1.30:.05);V d=(q-(n?b:a))*V(1,3.0);float l=length(d);
   if(z>0){c+=C(.92,.70,.48)*.42*exp(-z*.75)*(smoothstep(5,0,abs(l-58*z-8))+.7*smoothstep(4,0,abs(l-58*z+14)))*step(l,190);
    // drops
    [loop]for(int k=0;k<6;k++){V o=V((rnd(V(k,n))*2-1)*85,-150-110*rnd(V(n,k+3)))*z+V(0,260*z*z);V e=q-(n?b:a)-o;c+=C(1,.85,.70)*.8*smoothstep(3.2,1.2,length(e*V(1,.7)))*step(o.y,0);}}
  }
  [branch]if(x<1.12){
   V at=lerp(a,b,x)-V(0,215*4*x*(1-x)*.62-34),d=q-at;d=turn(d,1.15-2.3*x);
   float tail=smoothstep(10,75,d.x+d.y*.5);d.x+=tail*9*sin(t*17);
   float4 f=part(d+V(68,60),KOI);f.a*=step(q.y,lerp(a.y,b.y,x)+2*sin(q.x*.1));
   c=lerp(c,f.rgb*C(.98,.88,.84),f.a);
  }
 }
}
void onelantern(V q0,int i,inout C c){
 float s=size_(i);V at=place(s,i),d=(q0-at)/s;
 float seen=smoothstep(.091,.108,s),f=.86+.09*sin(T*7.3+i*3)+.07*sin(T*12.7+i*5)+.05*sin(T*3.1+i);
   float lean=.030*sin(T*.62+i*1.9);
   // The mirror image breaks on the waves
   if(d.y>-34){
    float w=saturate((d.y+30)/300);V m=V(d.x+(6+26*w)*sin(d.y*.085-T*2.1+i)+(3+10*w)*sin(d.y*.21+T*3.2),-d.y*1.0-8);
    float edge=-26*abs(d.x)/186;                       // the raft's two front sides run back from the corner
    float4 r=lantern(turn(m+V(0,2*edge),-lean),s);
    float bands=.62+.38*sin(d.y*.16-T*2.6+3*sin(d.x*.012+i));
    PAINT(r.rgb*C(1.05,.78,.55)*f,r.a*.80*bands*smoothstep(1,.25,w)*smoothstep(edge-4,edge+6,d.y)*seen);
   }
   float4 l=lantern(turn(d,lean),s);
   C k=l.rgb*lerp(1,f*1.10,smoothstep(.25,.6,l.r));
   k+=C(1,.72,.30)*.45*glow((d-V(-29,-90))*V(1.2,.8),26)*f;
   // Far away they fade into the mist
   c=lerp(c,lerp(k,ink(0xd9a08c),.35*smoothstep(.22,.07,s)),l.a*seen);
   // Water laps at the raft
   c+=C(1,.78,.42)*.30*f*seen*smoothstep(5,0,abs(d.y+30*abs(d.x)/186-6-3*sin(d.x*.06+T*2)))*step(abs(d.x),186);
}
float sway(float y,float root,int w){
 float h=saturate((y-108)/330),k=w*2.399;
 return pow(h,1.35)*(26*wind(k*.35+root*.004,T*1.05-1.5*h)+6*sin(T*1.7+k-3*h)+18*gust()*sin(T*2.6-root*.006-3*h)+2.5*h*sin(T*4.1+k-9*h));
}
void strand(V q0,int w,inout C c){
 float4 at=WILLOW_AT[w],on=WILLOW_ON[w];V m=q0-on.xy;
 float h=saturate((q0.y-108)/330),k=w*2.399,x=sway(q0.y,on.x,w);
 m.x-=x;m.y-=.09*abs(x);float4 f=part(m,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.10*sin(T*.9+k-3*h)),f.a);
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 V k=V(1.777,1);
 C fire=C(1,.56,.18);
 // MIST
 float haze=smoothstep(.34,.44,u.y)*smoothstep(.62,.52,u.y)*smoothstep(.70,.45,u.x);
 [branch]if(haze>0)PAINT(ink(0xb78fc4),.40*haze*smoothstep(.40,.72,mist(p*V(2.4,8)+V(T*.032,0))));
 // THE CURRENT. The painted water itself runs down towards us: two copies in turn, each fades before it has gone too far
 float river=wet106(q0);
 [branch]if(river>0){
  float a=frac(T*.42),b=frac(a+.5),reach=FLOW/.42;V w=ripple(u,.50,.0020)*V(1664,936),qa=stream(q0,(a-.5)*reach)+w,qb=stream(q0,(b-.5)*reach)+w;
  float ka=(1-abs(2*a-1))*wet106(qa)*step(qa.y,935),kb=(1-abs(2*b-1))*wet106(qb)*step(qb.y,935),k0=.02;
  c=lerp(c,(c*k0+art(qa/V(1664,936))*ka+art(qb/V(1664,936))*kb)/(k0+ka+kb),river);
  // Small crests, wide and flat, travel down the river with everything that floats on it
  float s=max((q0.y-486)/312,.012),z=1/s,far=smoothstep(.06,.25,s),l=(q0.x-505)/(312*s);
  float n=N(V(l*3.2+.6*sin(z*5+T*FLOW*5),(z+T*FLOW)*17));
  c*=1+river*far*.50*(n-.5);c+=river*far*smoothstep(.70,.93,n)*(C(.50,.45,.62)*.12+C(1,.66,.24)*.40*saturate((c.r-c.b)*2.5));
  // It parts at the rock on the left and curls away below it
  V r=(q0-V(88,742))/V(150,78);float e=length(r),curl=e-1.10-.05*sin(atan2(r.y,r.x)*7+T*2.6);
  c+=C(.72,.66,.80)*.30*river*smoothstep(.040,0,abs(curl))*smoothstep(.25,.8,N(V(atan2(r.y,r.x)*5-T*1.3,2)))*smoothstep(1.2,.2,r.x);
 }
 // Far ones first
 int first=0;{float m=9;for(int k=0;k<9;k++){float z=size_(k);if(z<m){m=z;first=k;}}}
 [branch]if(u.y>.53)c+=C(1,.70,.26)*.55*glints(u,.52)*saturate((c.r-c.b)*1.6)*smoothstep(.53,.60,u.y);
 [branch]if(q0.y>500)petal(q0,c);
 // the swans lie under the lanterns' light; their paths never meet
 float4 sw=swans(q0);c=c*(1-sw.a)+sw.rgb;
 // Which lanterns lie at this place (the nearest three); they are drawn after the round, which is far cheaper than inside it
 int4 here=-1;
 [loop]for(int j=0;j<9;j++){
  int i=(first+j)%9;float s=size_(i);
  [branch]if(q0.y<488-128*s-10)continue;
  [branch]if(abs(q0.x-lane(s))>470*s+30||q0.y>488+750*s+10)continue;
  V at=place(s,i),d=(q0-at)/s;
  float seen=smoothstep(.091,.108,s),f=.86+.09*sin(T*7.3+i*3)+.07*sin(T*12.7+i*5)+.05*sin(T*3.1+i);
  // Its light on the air and on the water
  c+=fire*seen*f*max(.24*glow(d-V(-10,-120),210)+.10*glow((d-V(-10,120))*V(1,.55),240)-.006,0)*(.55+.45*saturate(s*2));
  if(abs(d.x)<212&&d.y>-286&&d.y<262)here=int4(here.yzw,i);
 }
 [branch]if(here.x>=0)onelantern(q0,here.x,c);
 [branch]if(here.y>=0)onelantern(q0,here.y,c);
 [branch]if(here.z>=0)onelantern(q0,here.z,c);
 [branch]if(here.w>=0)onelantern(q0,here.w,c);
 koi(q0,c);
 // Irises and their leaves on the bank
 float blow=gust();
 [branch]if(u.y>.34&&u.y<.60&&(u.x>.60||u.x<.10)){LEAVES(GRASS,q0,.050,.25+.8*blow,0)LEAVES(IRIS,q0,.12,.2+.8*blow,0)}
 // The willow, strand by strand; the wind runs through it from one side to the other
 [branch]if(q0.x>600&&q0.x<1340&&q0.y>105&&q0.y<500){
  int3 w3=-1;
  [loop]for(int w=0;w<WILLOWS;w++){
   float4 at=WILLOW_AT[w],on=WILLOW_ON[w];V m=q0-on.xy;
   // only those whose own cut-out, swung by the wind, really lies here
   [branch]if(m.x>-46&&m.x<at.z+46&&m.y>-2&&m.y<at.w+8){
    float x=sway(q0.y,on.x,w);if(m.x-x>1&&m.x-x<at.z-2)w3=int3(w3.yz,w);
   }
  }
  [branch]if(w3.x>=0)strand(q0,w3.x,c);
  [branch]if(w3.y>=0)strand(q0,w3.y,c);
  [branch]if(w3.z>=0)strand(q0,w3.z,c);
 }
 [branch]if(u.y>.16)c+=C(1,.82,.40)*.95*sparks(p+1,5)*smoothstep(.16,.4,u.y);
 PAINT(ink(0xf0a8c6),.85*petals(p*1.1,.70)*smoothstep(.05,.3,u.y));
 return c;
}
