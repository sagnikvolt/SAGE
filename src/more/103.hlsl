// name: Bookshop Rain
// shelves: City lights, Calm
// day: Evening, Night
// effort: 275
// colours: 14233b fff0d8 ffc06a 5f8f93
// night: yes
// dial: 3
// clock: 0.80 0.17
// widgets: 0.82
// stamp: 15
#define FOCUS .42
static const float DOWN=500;
#define IVYS 58
static const float4 IVY_AT[58]={float4(1514,1349,32,36),float4(0,1399,41,35),float4(1369,1349,39,37),float4(315,1349,48,46),float4(1244,1349,39,38),float4(465,1349,48,44),float4(914,1349,42,41),float4(865,1349,47,42),float4(1139,1268,55,51),float4(1196,1268,51,51),float4(1089,1268,48,52),float4(103,1349,54,47),float4(979,1268,57,53),float4(675,1349,38,43),float4(440,1268,49,58),float4(1249,1268,55,51),float4(1369,1268,60,50),float4(1041,1349,40,40),float4(0,1349,50,48),float4(1285,1349,35,38),float4(377,1268,61,59),float4(1206,1349,36,39),float4(1410,1349,38,37),float4(1306,1268,61,51),float4(1083,1349,40,40),float4(715,1349,45,43),float4(547,1268,55,57),float4(365,1349,47,45),float4(515,1349,51,44),float4(142,1399,31,32),float4(500,1399,35,27),float4(43,1399,40,35),float4(568,1349,45,44),float4(1548,1349,50,36),float4(85,1399,55,35),float4(1125,1349,37,40),float4(958,1349,37,41),float4(491,1268,54,58),float4(1576,1268,52,49),float4(1431,1268,45,50),float4(159,1349,59,47),float4(1164,1349,40,40),float4(615,1349,58,44),float4(1478,1268,47,50),float4(762,1349,56,43),float4(1322,1349,45,38),float4(52,1349,49,48),float4(1450,1349,25,37),float4(414,1349,49,45),float4(820,1349,43,43),float4(918,1268,59,54),float4(240,1399,33,30),float4(997,1349,42,41),float4(1630,1268,28,39),float4(1477,1349,35,37),float4(1600,1349,36,36),float4(310,1399,28,28),float4(340,1399,36,28)};
static const float4 IVY_ON[58]={float4(48,-6,66,3),float4(0,121,24,126),float4(14,249,34,255),float4(-6,172,18,176),float4(78,150,95,159),float4(68,15,90,24),float4(45,58,67,61),float4(142,83,163,90),float4(109,45,135,55),float4(171,50,196,56),float4(41,116,62,126),float4(94,102,120,110),float4(170,103,197,114),float4(124,160,142,168),float4(147,135,168,144),float4(83,175,110,179),float4(37,204,67,205),float4(142,200,163,208),float4(94,230,118,237),float4(136,256,153,260),float4(58,260,88,268),float4(107,287,125,290),float4(130,308,149,312),float4(77,326,108,330),float4(134,359,153,365),float4(119,392,140,399),float4(70,397,97,408),float4(50,446,73,456),float4(84,467,110,472),float4(121,495,136,498),float4(77,517,94,519),float4(34,549,55,553),float4(220,102,242,109),float4(265,82,286,87),float4(308,66,335,72),float4(325,103,343,110),float4(332,146,351,153),float4(357,47,381,53),float4(365,95,392,106),float4(406,65,428,72),float4(391,15,418,22),float4(511,69,530,75),float4(440,-6,465,-2),float4(490,14,516,23),float4(459,45,487,51),float4(567,25,588,32),float4(534,42,558,50),float4(593,94,604,99),float4(618,19,640,24),float4(594,59,615,62),float4(643,68,671,75),float4(724,143,740,145),float4(685,112,706,116),float4(768,137,780,143),float4(745,162,762,170),float4(797,167,817,170),float4(903,136,916,138),float4(895,173,915,178)};
#define FERNS 13
static const float4 FERN_AT[13]={float4(1611,936,51,73),float4(275,1399,33,30),float4(287,1268,88,61),float4(1339,936,90,84),float4(1185,936,152,87),float4(138,1268,147,64),float4(761,1268,155,55),float4(604,1268,155,56),float4(1029,936,154,93),float4(0,1268,136,79),float4(776,936,101,110),float4(704,936,70,115),float4(652,936,50,120)};
static const float4 FERN_ON[13]={float4(248,668,292,672),float4(289,666,292,672),float4(294,666,292,672),float4(205,665,292,672),float4(136,653,292,672),float4(296,653,292,672),float4(139,620,292,672),float4(297,617,292,672),float4(140,580,292,672),float4(292,594,292,672),float4(195,563,292,672),float4(290,558,292,672),float4(272,553,292,672)};
#define HOLLYS 8
static const float4 HOLLY_AT[8]={float4(1638,1349,22,23),float4(175,1399,29,32),float4(206,1399,32,31),float4(537,1399,21,22),float4(220,1349,47,47),float4(269,1349,44,47),float4(1527,1268,47,50),float4(1038,1268,49,53)};
static const float4 HOLLY_ON[8]={float4(944,409,955,415),float4(953,425,966,437),float4(928,443,943,454),float4(988,483,998,489),float4(966,500,990,518),float4(981,544,1000,560),float4(909,487,931,507),float4(936,463,962,483)};
#define PLANT V(0,936),V(185,330),DOWN
#define PLANT_ 0,936,185,330
#define LAMP V(581,936),V(69,124),DOWN
#define LAMP_ 581,936,69,124
#define BARS V(354,936),V(225,157),DOWN
#define BARS_ 354,936,225,157
#define CAT V(879,936),V(94,104),DOWN
#define CAT_ 879,936,94,104
#define HEAD V(1431,936),V(88,84),DOWN
#define HEAD_ 1431,936,88,84
#define DOZE V(1521,936),V(88,84),DOWN
#define DOZE_ 1521,936,88,84
#define TAIL V(378,1399),V(120,28),DOWN
#define TAIL_ 378,1399,120,28
#define CHILD V(187,936),V(165,196),DOWN
#define CHILD_ 187,936,165,196
#define LEG V(975,936),V(52,100),DOWN
#define LEG_ 975,936,52,100
/// Drops that burst on the wet stones: a small crown, a bead that jumps, a ring that runs out. Nearer means bigger.
float burst(V q,float seed,float many){
 float a=0,row=log((q.y-655)/281)/log(.84);
 [unroll]for(int k=0;k<2;k++){
  float j=floor(row)-k+.5,y=655+281*pow(.84,j),z=(y-655)/281,wide=74*z,o=rnd(V(j,seed))*wide,i=floor((q.x+o)/wide);
  float r=rnd(V(i,j+seed*7)),clock=T*(.62+.5*r)+r*13,n=floor(clock),f=frac(clock);V h=V(rnd(V(i+n*3.1,j+seed)),rnd(V(j+n*1.7,i-seed)));
  V d=(q-V((i+.22+.56*h.x)*wide-o,y+(h.y-.5)*22*z))/z;
  float on=step(rnd(V(n+i,j*3+seed)),many);
  float ring=smoothstep(1.7/z,0,abs(length(d*V(1,2.9))-6-44*f))*(1-f)*(1-f)*1.05;
  float g=saturate(f/.30),high=20*sin(3.1416*g)*(1-.3*g),crown=0;
  [branch]if(g<1&&abs(d.x)<14&&d.y<4&&d.y>-34){
   float2 e=V(d.x+(r-.5)*3-(d.x>0?1:-1)*(2.5+(d.x>0?6*r+2:8-6*r)*g)*saturate(-d.y/16+.3),d.y);crown=smoothstep(1.5,.4,abs(e.x))*smoothstep(1,-1,d.y)*smoothstep(0,7,d.y+high*(d.x>0?.35+.6*h.x:.95-.6*h.x));
   crown=max(crown,smoothstep(1.4,.4,abs(d.x))*smoothstep(1,-1,d.y)*smoothstep(-high*.55,-high*.55+4,d.y));
   crown=max(crown,smoothstep(2.0,.8,length(d-V(2*sin(r*40),-high*1.35))));
  }
  a+=on*(ring+.62*crown*(1-g*g));
 }
 return a;
}
/// Everything here happens in rounds of 72 seconds: a child comes up the street, stops to greet the cat in the window, and goes on.
float now(){return frac(T/72)*72;}
float gust(){return pow(saturate(sin(T*.29)),6)+.6*pow(saturate(sin(T*.47+2)),8);}
/// The way after `t` seconds of walking that begins and ends softly; `len` steps of a second
float ramp(float t){t=max(t,0);return t<.6?t*t/1.2:t-.3;}
/// Where the child is (x), how far it has walked (y, in points) and how much it walks (z)
#define PACE 88.
float3 child(float t){
 float w=ramp(t-5)-ramp(t-18.6)+ramp(t-28)-ramp(t-37.4),go=max(smoothstep(5,5.5,t)*smoothstep(19.2,18.7,t),smoothstep(28,28.5,t)*smoothstep(38,37.5,t));
 return float3(1766-PACE*w,PACE*w,go);
}
/// The street rises towards the lane: where its stones are under the child
float ground(float x){return 880+30*smoothstep(520,0,x);}
/// Every flame has its own temper: it breathes, trembles, and now and then nearly goes out
float lamp(float k){
 float a=T*1.3+k*5,dip=pow(saturate(.5+.5*sin(T*.71+k*4)*sin(T*.43+k*9)),9);
 return 1+  .13*sin(a+1.7*sin(a*.61))+.11*sin(a*3.7+2*sin(a*1.3))+.08*sin(a*6.1+k)-dip*(.42+.16*sin(a*4.3));
}
V move(V u){
 V a=u*0;
 a+=grow(u,V(.518,.76),V(.036,.10),.0028,2.6);
 a+=hang(u,V(.955,.46),V(.050,.24),.0024,4.0);
 // Only the hem of the awning stirs: it hangs from its fold and a gust lifts it a little, all of it together
 float x=u.x*1664,fold=lerp(217,257,saturate((x-516)/300)),h=saturate((u.y*936-fold)/42);
 a.y+=h*h*smoothstep(fold+62,fold+48,u.y*936)*smoothstep(505,560,x)*smoothstep(822,800,x)*(.0016*gust()*(1.2+sin(x*.011-T*1.3))+.0004*sin(T*.9+x*.012));
 return a;
}
/// The cat behind the glass. It looks after the child, blinks, and dozes off when nobody is there.
void cat(V q,inout C c,float t){
 [branch]if(q.x>236&&q.x<432&&q.y>398&&q.y<552){
  C glass=c;float3 k=child(t);
  float seen=smoothstep(6,9,t)*smoothstep(38.5,36,t),nap=smoothstep(44,48,t)*smoothstep(70,67,t);
  float side=clamp((k.x-312)/420,-1,1)*seen+(1-seen)*(1-nap)*.8*sin(T*.4),br=sin(T*1.5);
  // Its tail lies on the sill and curls up at the end
  V o=V(338,531),w=V(q.x-o.x,o.y-q.y);float bend=(.55+.40*sin(T*1.3)+.25*sin(T*2.9)*(1-nap))/78,a0=.02,s,v;w-=V(-sin(a0),cos(a0))/bend;
  s=(atan2(w.x,-w.y)-a0)/bend;v=1/bend-length(w);
  if(s>0&&s<80&&abs(v)<11){float4 f=part(V((80-s)/80*120,14-v*1.5),TAIL);c=lerp(c,f.rgb*C(.98,.76,.52),f.a);}
  c*=1-.35*glow((q-V(312,543))*V(1,5),44);
  V d=q-V(312,545);d.x/=1+.012*br*smoothstep(0,-90,d.y);
  float4 b=part(d+V(47,102),CAT);C warm=C(1.02,.80,.56);c=lerp(c,b.rgb*warm*lerp(.80,1.05,smoothstep(0,-90,d.y)),b.a);
  // The head turns: it moves aside and tilts
  V h=q-V(312+6*side,461+5*nap+1.2*br);h=turn(h,.10*side+.05*sin(T*.7)*(1-nap)+.13*nap);
  float greet=smoothstep(19,20,t)*smoothstep(27.5,26.5,t);h=turn(h,.12*greet*sin(T*2.2));
  float shut=max(nap,max(smoothstep(.12,.05,abs(frac(T/4.3)-.5)*4.3),smoothstep(.5,.2,abs(t-24))));
  h.x/=1-.07*abs(side);h+=V(44,50);float4 f;
  if(shut>.5)f=part(h,DOZE);else f=part(h,HEAD);
  c=lerp(c,f.rgb*warm*1.06,f.a);
  c+=C(1,.70,.35)*.05;                                  // the glass
  float4 r=part(q-V(215,395),BARS);c=lerp(c,r.rgb,r.a);
 }
}
/// One foot of the child, `i` 0 far or 1 near. x: before or behind the hip, y: how high, z: how it tilts, w: how far the step is (0..1 stands, 1..2 swings)
#define STEP 46.
float4 foot(int i,float walk,float go){
 float f=frac(walk/(2*STEP)+.5*i)*2;
 [flatten]if(f<1)return float4((f-.5)*STEP*go,0,.42*smoothstep(.80,1,f)*go,f);          // stands still on the stones while the child goes over it
 float g=f-1,e=smoothstep(0,1,g);return float4((.5-e)*STEP*go,15*sin(3.1416*g)*go,(.42*(1-g)*cos(g*1.2)-.26*smoothstep(.45,.9,g)*smoothstep(1,.92,g))*go,f);
}
/// The child; `d` from the stones under it
float4 kid(V d,float walk,float go,float joy){
 float s=frac(walk/STEP),bob=2.6*sin(3.1416*s)*go,high=84.6+bob;float4 o=0;V b=d+V(0,joy);float tuck=saturate(joy/14);
 [unroll]for(int i=0;i<2;i++){
  float4 a=foot(i,walk,go);a.y+=6*tuck;a.z+=.35*tuck;V hip=b-V(i?4:-5,-high);
  float ankle=high-22-a.y,k=saturate(hip.y/ankle);V l;
  V e=hip-V(a.x,ankle);
  e=turn(e-V(-9*step(.001,a.z),18),-a.z*smoothstep(-8,4,e.y))+V(-9*step(.001,a.z),18);
  float knee=-(.55*a.y+3*go)*sin(3.1416*k);
  l=hip.y<ankle?V(hip.x-a.x*k-knee,hip.y/ankle*(74-6)*.92-(74-6)*.92):e;
  float4 f=part(V(27,74)+l/.92,LEG);f.rgb*=i?1:.68;o=float4(lerp(o.rgb,f.rgb,f.a),max(o.a,f.a));
 }
 V t=turn(b-V(0,-high+8),.030*sin(walk/STEP*3.1416)*go-.05*go+.03*sin(T*.9));
 float4 f=part(t+V(82,186),CHILD);return float4(lerp(o.rgb,f.rgb,f.a),max(o.a,f.a));
}
void walker(V q,inout C c,float t,float wet){
 [branch]if(t<4.5||t>38.5)return;
 float3 k=child(t);V at=V(k.x,ground(k.x)),d=q-at;
 float hop=frac((t-22)/.95),joy=t>22&&t<24.85?17*4*hop*(1-hop)*smoothstep(0,.02,hop):0;
 [branch]if(abs(d.x)<140&&d.y>-300&&d.y<70){
  // Its image in the wet street begins at the soles and is broken by the drops
  [branch]if(d.y>-2){float far=saturate(d.y/60);V m=V(d.x+far*(5*sin(q.y*.35+T*3)+3*sin(q.y*.8-T*4)),-d.y*(1.25+1.6*far)-joy*2);float4 r=kid(m,k.y,k.z,joy);c=lerp(c,r.rgb*C(.55,.55,.66),r.a*.62*smoothstep(62,4,d.y));}
  // The dark under the child, and darkest where a boot stands
  float air=saturate(joy/17);
  c*=1-.34*(1-.4*air)*glow((d-V(2,2))*V(1,5),46);
  [unroll]for(int i=0;i<2;i++){float4 a=foot(i,k.y,k.z);float up=saturate((a.y+joy)/16);c*=1-lerp(.72,.18,up)*exp(-dot((d-V(a.x-5,1))*V(1,3.4),(d-V(a.x-5,1))*V(1,3.4))/lerp(300,620,up));}
  float4 f=kid(d,k.y,k.z,joy);
  C l=f.rgb*lerp(C(.62,.66,.84),C(1.02,.88,.72),smoothstep(1250,800,q.x))*lerp(1,.72,smoothstep(-70,0,d.y));
  // Rain bursts on the umbrella
  V r=V(d.x*.2,(d.y+.0016*d.x*d.x)*.2),b=floor(r);float z=rnd(b+floor(T*9+7*rnd(b)));l+=C(.7,.8,1)*.5*step(.90,z)*smoothstep(.34,.1,length(frac(r)-.5))*smoothstep(-215,-250,d.y);
  c=lerp(c,l,f.a);
 }
 // Where a boot comes down, water jumps and a ring runs out
 float n=floor(k.y/STEP),x=frac(k.y/STEP);bool land=t>22&&t<25.6;if(land)x=saturate(((t-22)%.95)/.95);
 V s=(q-V(land?at.x:1766-n*STEP-STEP*.5-6,at.y+2));float l=length(s*V(1,3.2)),j=land?1.3*step(.95,t-22):k.z;
 c+=C(.75,.85,1)*j*(1-x)*(1-x)*(.30*smoothstep(0,.12,x)*smoothstep(4.5,0,abs(l-16-46*x))*(.5+.5*N(s*.13+n))+.7*smoothstep(2.4,.8,length(V(abs(s.x)-14-30*x,s.y+(land?26:13)*4*x*(1-x)*1.6)))*step(x,.6));
}
C life(V u,V p,C c){
 V q=u*V(1664,936);float t=now(),blow=gust();
 cat(q,c,t);
 [branch]if(q.x<945&&q.y<590)LEAVES(IVY,q,.10,.25+.9*blow,0)
 float wet=smoothstep(.79,.86,u.y+.10*smoothstep(.55,.8,u.x));
 c+=C(.70,.80,1)*.20*rain(p)*(.25+.75*cool(c))*(1-.6*wet);
  // where the ground is: pavement and street, not the shop, the pots or the wall
 [branch]if(q.y>705){
  float stone=smoothstep(0,9,q.y-(q.x<500?lerp(812,790,q.x/500):q.x<800?752:q.x<1060?742:708)-max(q.x-1480,0)*.42);
  C w=C(.74,.84,1)*.62*(burst(q,3,.95));w*=.55+.75*light(c);c+=w*stone;
 }
 // Light that runs over wet stone
 c+=C(1,.66,.28)*.60*glints(u,.78)*wet*smoothstep(.10,.42,c.r)*saturate(c.r-c.b+.25);
 V k=V(1.777,1);
 c+=C(1,.66,.30)*(.15*glow((u-V(.200,.40))*k,.11)+.15*glow((u-V(.497,.43))*k,.09))*flame(1,.15);
 // The street lamps burn with gas: each flickers for itself, and so does its light on the walls and the stones
 [branch]if(q.x>1040){
  static const float4 LAMP_AT[4]={float4(1512,462,1.0,1480),float4(1186,592,.52,1185),float4(1344,637,.36,1346),float4(1295,655,.34,1297)};
  float gold=smoothstep(.06,.30,c.r-c.b);
  [loop]for(int i=0;i<4;i++){
   float4 a=LAMP_AT[i];V d=q-a.xy;[branch]if(abs(d.x)>330*a.z)continue;float f=lamp(i+1.3);
   float near_=glow(d,95*a.z),road=smoothstep(690,712,q.y)*smoothstep(62*a.z+12,20*a.z,abs(q.x-a.w));
   c*=1+(f-1)*(.95*saturate(1.7*near_)+.85*road*gold);
   c+=C(1,.70,.34)*f*f*(.40*glow(d,30*a.z)+.17*glow(d,130*a.z)+.03*road);
  }
 }
 // Mist that moves up the lane
 float far=smoothstep(.62,.72,u.x)*smoothstep(.20,.45,u.y)*smoothstep(.80,.62,u.y);
 PAINT(ink(0x6f86ac),.34*far*smoothstep(.42,.72,mist(p*V(2.4,5)+V(T*.035,T*.01))));
 // Fern: the fronds nod, each for itself
 [branch]if(q.x>120&&q.x<460&&q.y>540&&q.y<750)[loop]for(int i=0;i<FERNS;i++){
  float4 at=FERN_AT[i],on=FERN_ON[i];V m=q-on.xy;
  [branch]if(m.x>-18&&m.y>-18&&m.x<at.z+18&&m.y<at.w+18){
   V d=q-on.zw;float l=length(d)/150,k=i*1.9;d=turn(d,l*(.10*wind(k,T*1.3-1.4*l)+.035*sin(T*2.1+k)+.09*blow*sin(T*4.6-2.6*l+k)));
   float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.08*sin(T*1.4+k-3*l)),f.a);
  }
 }
 // Hollyhocks: the stalks bend, the flowers nod on them
 [branch]if(q.x>860&&q.x<1065&&q.y>330&&q.y<672){
  float h=saturate((648-q.y)/290),w=h*h*(11*wind(1.9,T*1.1-h)+8*blow*sin(T*3.1-2*h));
  float4 f=part(q-V(870+w,340),PLANT);c=lerp(c,f.rgb,f.a);
  LEAVES(HOLLY,q,.13,.2+blow,V(w,0))
 }
 // A brass lantern hangs from the iron arm, swings on its ring, and lights the wall beside it
 [branch]if(q.x>690&&q.x<1390&&q.y<600){
  float f=lamp(9.4),a=.050*sin(T*1.7)*(.5+.5*sin(T*.21))+.10*blow*sin(T*1.9);V o=V(1040,171),d=turn(q-o,a);
  C glow_=C(1,.66,.30)*f*(.34*glow(d-V(0,78),46)+.16*glow(d-V(0,78),150));
  c+=glow_*(.45+1.2*light(c));
  [branch]if(abs(d.x)<48&&d.y>-8&&d.y<136){
   float link=max(smoothstep(1.6,.5,abs(length((d-V(0,5))*V(1.7,1))-6)),smoothstep(1.6,.5,abs(length((d-V(0,14))*V(1.7,1))-6)));c=lerp(c,ink(0x4a3524),link);
   float4 l=part(d+V(34.5,-16),LAMP);float hot=max(smoothstep(.25,.6,l.r-l.b),smoothstep(.55,.75,light(l.rgb)));l.rgb*=lerp(.62,.55+.62*f,hot);c=lerp(c,l.rgb,l.a);c+=C(1,.72,.36)*.32*f*glow(d-V(0,78),17)*l.a;
  }
 }
 // Drops fall from the edge of the awning
 [branch]if(q.x>445&&q.x<815&&q.y>240&&q.y<735){
  float id=floor(q.x/31),r=rnd(V(id,3)),x=(id+.2+.6*r)*31,edge=lerp(262,300,saturate((x-520)/290)),f=frac(T*(.42+.25*r)+r*9),y=edge+(f<.35?6*f/.35:6+640*(f-.35)*(f-.35)/.4);
  V d=q-V(x,y);c+=C(.85,.92,1)*.75*smoothstep(1.7,.5,length(V(d.x,d.y/(1.6+7*max(f-.35,0)))))*step(y,722-.0*x);
 }
 walker(q,c,t,wet);
 // Rain in front of everything
 c+=C(.70,.80,1)*.10*rain(p*1.1+3)*smoothstep(1300,500,q.x);
 return c;
}
