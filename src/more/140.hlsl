// name: Kitten Cafe
// shelves: Calm
// day: Morning, Afternoon
// effort: 137
// colours: fffaf0 45432f a8483f 8fa283
// night: no
// dial: 1
// clock: 0.185 0.150
// widgets: 0.15
// stamp: 11
#define FOCUS .62
static const float DOWN=452;
#define LEAFS 40
static const float4 LEAF_AT[40]={float4(1623,936,35,53),float4(297,1339,54,46),float4(406,1339,57,43),float4(1286,1267,48,49),float4(58,1339,54,48),float4(567,1267,53,59),float4(948,1267,50,51),float4(766,1339,38,34),float4(1548,936,73,71),float4(243,1267,68,62),float4(114,1267,71,67),float4(599,1339,41,37),float4(786,1267,58,55),float4(806,1339,35,34),float4(313,1267,47,62),float4(1142,936,66,90),float4(846,1267,50,54),float4(417,1267,47,61),float4(1210,936,75,76),float4(114,1339,46,48),float4(254,1339,41,47),float4(353,1339,51,46),float4(843,1339,32,34),float4(1336,1267,50,49),float4(1388,1267,46,49),float4(465,1339,31,38),float4(162,1339,39,48),float4(731,1339,33,35),float4(877,1339,42,32),float4(498,1339,49,38),float4(1232,1267,52,50),float4(682,1267,55,57),float4(739,1267,45,56),float4(898,1267,48,53),float4(362,1267,53,62),float4(549,1339,48,38),float4(203,1339,49,48),float4(1436,1267,46,49),float4(187,1267,54,65),float4(622,1267,58,59)};
static const float4 LEAF_ON[40]={float4(944,28,970,35),float4(906,19,915,58),float4(854,17,905,48),float4(828,51,868,72),float4(793,76,839,88),float4(1013,66,1026,75),float4(1040,18,1042,26),float4(894,65,900,80),float4(855,69,895,83),float4(921,68,960,78),float4(967,27,1001,41),float4(850,143,884,164),float4(783,187,832,211),float4(896,239,928,262),float4(924,237,931,261),float4(906,133,946,153),float4(964,182,973,188),float4(946,212,968,220),float4(973,116,1006,129),float4(855,277,896,298),float4(1368,-6,1400,2),float4(1426,-6,1434,34),float4(1358,256,1386,263),float4(1402,211,1406,226),float4(1339,194,1369,203),float4(1374,309,1378,318),float4(1340,311,1376,321),float4(1371,117,1400,140),float4(1396,122,1402,142),float4(1330,103,1376,129),float4(1298,146,1346,167),float4(1410,91,1438,100),float4(1382,141,1400,145),float4(1419,44,1439,54),float4(1367,41,1410,60),float4(1573,-6,1574,8),float4(1520,-6,1562,8),float4(1498,28,1537,51),float4(1563,12,1570,15),float4(1524,55,1543,60)};
#define BLOOMS 8
static const float4 BLOOM_AT[8]={float4(921,1339,47,32),float4(1450,936,96,73),float4(466,1267,99,60),float4(1287,936,60,74),float4(1349,936,99,74),float4(684,1339,45,36),float4(642,1339,40,37),float4(970,1339,34,32)};
static const float4 BLOOM_ON[8]={float4(384,288,409,316),float4(434,302,471,361),float4(334,324,385,374),float4(319,366,361,417),float4(405,366,448,424),float4(283,356,314,384),float4(514,372,521,403),float4(550,416,556,431)};
static const int LEAF_GO[145]={0,0,0,0,0,0,0,0,4,12,22,26,26,30,38,47,52,52,52,52,52,52,52,52,57,67,77,80,80,85,95,100,101,101,101,101,101,101,101,101,103,109,115,116,116,121,128,129,129,129,129,129,129,129,129,129,130,132,133,133,133,136,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139,139};
static const int LEAF_IN[139]={2,3,4,8,0,1,2,3,4,7,8,9,0,1,2,5,6,7,8,9,10,18,5,6,10,18,20,27,29,34,20,21,27,28,29,31,33,34,21,28,31,33,35,36,37,38,39,35,36,37,38,39,3,4,8,11,12,0,3,4,7,8,9,11,12,15,17,0,5,7,8,9,10,15,16,17,18,5,10,18,24,27,29,30,34,23,24,27,28,29,30,31,32,33,34,23,28,31,33,39,39,12,19,12,13,14,15,17,19,13,14,15,16,17,18,18,22,24,25,26,30,22,23,24,25,26,30,32,23,19,14,19,14,22,25,26,22,25,26};
static const int BLOOM_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,4,7,8,8,8,8,8,8,8,8,8,8,8,8,8,11,17,22,26,26,26,26,26,26,26,26,26,26,26,26,26,28,31,33,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36,36};
static const int BLOOM_IN[36]={2,0,1,2,0,1,2,1,2,3,5,0,1,2,3,4,5,0,1,2,4,6,1,4,6,7,3,5,3,4,5,4,6,4,6,7};
#define EOL V(790,936),V(119,142),DOWN
#define EOL_ 790,936,119,142
#define EOR V(1028,936),V(112,123),DOWN
#define EOR_ 1028,936,112,123
#define EBL V(677,936),V(111,146),DOWN
#define EBL_ 677,936,111,146
#define EBR V(911,936),V(115,136),DOWN
#define EBR_ 911,936,115,136
#define HALFOL V(1000,1267),V(64,50),DOWN
#define HALFOL_ 1000,1267,64,50
#define SHUTOL V(1066,1267),V(64,50),DOWN
#define SHUTOL_ 1066,1267,64,50
#define HALFOR V(1132,1267),V(48,50),DOWN
#define HALFOR_ 1132,1267,48,50
#define SHUTOR V(1182,1267),V(48,50),DOWN
#define SHUTOR_ 1182,1267,48,50
#define HALFBL V(1484,1267),V(56,48),DOWN
#define HALFBL_ 1484,1267,56,48
#define SHUTBL V(1542,1267),V(56,48),DOWN
#define SHUTBL_ 1542,1267,56,48
#define HALFBR V(1600,1267),V(56,48),DOWN
#define HALFBR_ 1600,1267,56,48
#define SHUTBR V(0,1339),V(56,48),DOWN
#define SHUTBR_ 0,1339,56,48
#define HO V(0,936),V(335,329),DOWN
#define HO_ 0,936,335,329
#define HB V(337,936),V(338,304),DOWN
#define HB_ 337,936,338,304
#define PAW V(0,1267),V(112,70),DOWN
#define PAW_ 0,1267,112,70
static const float2 EOL_AT_=float2(641,339),EOL_PIV=float2(712,432);
static const float2 EOR_AT_=float2(765,291),EOR_PIV=float2(822,381);
static const float2 EBL_AT_=float2(917,335),EBL_PIV=float2(970,428);
static const float2 EBR_AT_=float2(1063,372),EBR_PIV=float2(1118,444);
static const float2 OL_AT_=float2(750,429),OL_MID=float2(782,454);
static const float2 OR_AT_=float2(824,412),OR_MID=float2(848,437);
static const float2 BL_AT_=float2(965,454),BL_MID=float2(993,478);
static const float2 BR_AT_=float2(1044,468),BR_MID=float2(1072,492);
static const float2 HO_AT_=float2(608,265);
static const float2 HB_AT_=float2(876,308);
static const float2 PAW_AT_=float2(1280,636);
static const V BOARD140=V(1664,936);
/// Where the butterfly is that the two awake kittens watch: it flutters to and fro above their heads.
V mote140(float t){
 return V(955+175*sin(t*.42)+55*sin(t*1.07+1.7),232+38*sin(t*.66+.6)+14*sin(t*1.73));
}
/// 0 open, 1 half, 2 shut: one blink `x` seconds after it starts.
float quick140(float x){return x<0?0:(x<.08?x/.08*2:(x<.15?2:max(0,2-(x-.15)/.15*2)));}
float slow140(float x){return x<0?0:2*smoothstep(0,.45,x)*smoothstep(1.55,1.05,x);}
/// Each kitten blinks at times of its own: mostly once, now and then twice, now and then slowly and happily.
float lids140(float every,float seed){
 float t=T+seed*3.1,i=fmod(floor(t/every),512),x=t-floor(t/every)*every;
 float r=rnd(V(i,seed)),kind=rnd(V(seed,i+7));
 x-=.3+(every-2.4)*r;
 if(kind<.17)return slow140(x);
 return max(quick140(x),kind>.78?quick140(x-.40):0);
}
/// A twitch now and then: a quick flick, a soft return, sometimes twice.
float flick140(float x){
 if(x<0||x>.62)return 0;
 return x<.07?smoothstep(0,.07,x):(x<.36?1-smoothstep(.10,.36,x)*1.10:-.10*(1-smoothstep(.36,.62,x)));
}
float twitch140(float every,float seed){
 float t=T+seed*5.3,i=fmod(floor(t/every),512),x=t-floor(t/every)*every-.2-(every-1.2)*rnd(V(i,seed));
 float a=flick140(x);
 if(rnd(V(seed,i+3))>.6&&x>.24)a=flick140(x-.24)+a*(1-smoothstep(.24,.32,x));
 return a;
}
/// Rises with the breath: `at`, `size` the back and head of a kitten, nothing at its paws.
float chest140(V q,V at,V size,float still){
 V d=(q-at)/size;return smoothstep(1.35,.45,dot(d,d))*smoothstep(still,still-85,q.y);
}
float breathe140(float seconds,float phase){float a=T*TAU/seconds+phase;return .5-.5*cos(a+.35*sin(a));}
V move(V u){return 0;}
/// As the kit's leafy, but a leaf turns its face away less, so that it never leaves its place bare.
float4 leafy140(V d,int i,float amp,float blow,float4 at,V held,float down){
 float k=i*2.399,swing=amp*(wind(k*.13+held.x*.01,T*1.1)+.35*sin(T*(1.7+.5*frac(k))+k)+blow*.5*sin(T*(3.1+frac(k*1.7))+k)),face=.5+.5*sin(T*(.8+.35*frac(k*.7))+k*1.9);
 d=turn(d,swing);d.x/=1-.05*face;
 float4 f=part(d+held,at.xy,at.zw,down);f.rgb*=1.03-.06*face;return f;
}
#define leafy leafy140
/// An eye with its lid at `k`: the painted half-shut and shut eyes come down from above.
C eye140(C c,V q,V at,V mid,float4 half_,float4 shut,float k){
 [branch]if(k>.01&&abs(q.x-mid.x)<32&&abs(q.y-mid.y)<28){
  float4 h=part(q-at,half_.xy,half_.zw,DOWN),s=part(q-at,shut.xy,shut.zw,DOWN);
  float top=mid.y-19;
  float a1=h.a*smoothstep(2.5,-2.5,q.y-lerp(top,mid.y+22,saturate(k)));
  c=lerp(c,h.rgb,a1);
  float a2=s.a*smoothstep(2.5,-2.5,q.y-lerp(top,mid.y+22,saturate(k-1)));
  c=lerp(c,s.rgb,a2*step(1.001,k));
 }
 return c;
}
float4 ear140(V q,V at,float4 pc,V piv,float ang){
 V e=piv+turn(q-piv,ang);
 return part(e-at,pc.xy,pc.zw,DOWN);
}
/// A small white butterfly: `d` from its middle, `open` how far its wings are spread.
C butterfly140(C c,V d,float open){
 V m=V(abs(d.x),d.y);
 float w=.45+.55*open;
 float fore=(length(turn(m-V(11*w,-7-3*(1-open)),.45)/V(12.5*w,9.5))-1)*9.5*sqrt(w);
 float hind=(length(turn(m-V(8*w,6),-.5)/V(9*w,7.5))-1)*7.5*sqrt(w);
 float e=min(fore,hind);
 C wing=lerp(C(1,.97,.88),C(.80,.73,.55),smoothstep(13,0,m.x/w))*lerp(.86,1.02,smoothstep(8,-10,m.y));
 wing=lerp(wing,C(.86,.68,.42),.55*smoothstep(3.4,.8,length(V(m.x/w-13,m.y+8))));
 wing=lerp(wing,C(.74,.64,.46),smoothstep(-3.5,.4,e)*.45);
 c=lerp(c,wing,saturate(.5-e*.6)*.94);
 C dark=C(.45,.34,.24);
 c=lerp(c,dark,.8*saturate(1.8-length(d-V(0,clamp(d.y,-6,8)))));
 V a=V(abs(d.x),d.y);V t=V(7,-15);V s0=V(1,-6);
 c=lerp(c,dark,.45*saturate(1.1-length(a-lerp(s0,t,saturate(dot(a-s0,t-s0)/dot(t-s0,t-s0))))));
 c=lerp(c,dark,.5*saturate(1.6-length(a-t)));
 return c;
}
C life(V u,V p,C c){
 V q=u*BOARD140;
 V hcur=mote140(T),hlag=mote140(T-.7);
 [branch]if(q.x>540&&q.x<1500&&q.y>270&&q.y<730){
  // Breath: each kitten by itself; paws and chins on paws do not move
  V w=q;
  float bo=chest140(q,V(725,500),V(175,210),650),bb=chest140(q,V(1035,500),V(150,190),645),bc=chest140(q,V(1310,555),V(170,130),668);
  w.y+=3.4*breathe140(3.4,0)*bo*(1-bb)+3.0*breathe140(3.0,2.1)*bb+5.2*breathe140(5.6,1.0)*bc*(1-bb);
  // The two awake heads turn after the speck, rigid on their necks
  float wo=part(q-HO_AT_,HO).a,wb=part(q-HB_AT_,HB).a;
  V po=V(775,535),pb=V(1035,558);
  float lo=clamp((hlag.x-890)/180,-1,1),lb=clamp((mote140(T-.95).x-1010)/180,-1,1);
  float ao=(.062*lo+.006*sin(T*.71))*wo,ab=(.065*lb+.006*sin(T*.53+2))*wb;
  w=po+turn(w-po,-ao);w=pb+turn(w-pb,-ab);
  w-=V(4.2*lo,2.6*clamp((hlag.y-232)/50,-1,1))*wo;
  w-=V(4.0*lb,2.4*clamp((hlag.y-232)/50,-1,1))*wb;
  // Pupils glide: the pupil moves whole, the ring of the eye takes it up
  float ko=lids140(5.1,1),kb=lids140(6.3,2);
  V g=V(clamp((hcur.x-hlag.x)/45+(hcur.x-930)/200,-1,1),clamp((hcur.y-232)/50,-1,1))*V(2.6,1.4);
  V w0=w;
  w-=g*(1-saturate(ko*3))*(smoothstep(14,6,length(w0-V(784,452)))+smoothstep(12,5,length(w0-V(846,434))));
  w-=g*(1-saturate(kb*3))*(smoothstep(14,6,length(w0-V(996,479)))+smoothstep(14,6,length(w0-V(1070,492))));
  // The sleeper's ears flick: they sit on its own fur, so they turn with the fur round them
  float c1=twitch140(8.7,5),c2=twitch140(13.3,6);
  {V pv=V(1234,552);float z=smoothstep(1.3,.6,length((w-V(1216,508))/V(46,54)));w=pv+turn(w-pv,.19*c1*z);}
  {V pv=V(1384,592);float z=smoothstep(1.3,.6,length((w-V(1413,546))/V(46,54)));w=pv+turn(w-pv,-.18*c2*z);}
  c=art(w/BOARD140);
  V e=w0;
  c=eye140(c,e,OL_AT_,OL_MID,float4(HALFOL_),float4(SHUTOL_),ko);
  c=eye140(c,e,OR_AT_,OR_MID,float4(HALFOR_),float4(SHUTOR_),ko);
  c=eye140(c,e,BL_AT_,BL_MID,float4(HALFBL_),float4(SHUTBL_),kb);
  c=eye140(c,e,BR_AT_,BR_MID,float4(HALFBR_),float4(SHUTBR_),kb);
  // Ears, one at a time, each turning at its root
  float4 f;
  f=ear140(w,EOL_AT_,float4(EOL_),EOL_PIV,.20*twitch140(6.4,1));c=lerp(c,f.rgb,f.a);
  f=ear140(w,EOR_AT_,float4(EOR_),EOR_PIV,-.18*twitch140(8.9,2));c=lerp(c,f.rgb,f.a);
  f=ear140(w,EBL_AT_,float4(EBL_),EBL_PIV,.19*twitch140(7.7,3));c=lerp(c,f.rgb,f.a);
  f=ear140(w,EBR_AT_,float4(EBR_),EBR_PIV,-.20*twitch140(5.8,4));c=lerp(c,f.rgb,f.a);
  // The sleeper stretches a paw: it slides out, the toes spread, it draws back
  float s=frac((T+9)/19)*19,st=smoothstep(0,1.3,s)*smoothstep(4.6,2.8,s);
  [branch]if(q.x>1270&&q.x<1400&&q.y>630&&q.y<710){
   V m=V(1372,668),d=w-m;d-=V(-7,2.2)*st;d=m+d/V(1+.05*st,1+.08*st*(.6+.4*sin(T*5)*smoothstep(1.3,2,s)*smoothstep(3,2.3,s)))-V(1280,636);
   float4 pw=part(d,PAW);c=lerp(c,pw.rgb,pw.a*smoothstep(0,.08,st));
  }
 }
 LEAVESG(LEAF,q,.060,.35,0)
 LEAVESG(BLOOM,q,.038,.2,0)
 // The butterfly the two watch
 {
  V d=q-hcur;d.y+=4*sin(T*13);
  [branch]if(dot(d,d)<1600){
   V v=mote140(T+.15)-mote140(T-.15);
   c=butterfly140(c,turn(d,-clamp(v.x*.035,-.5,.5)),abs(sin(T*9.5+.8*sin(T*1.7))));
  }
 }
 V k=V(1.777,1),sq=(u-V(.158,.612))*k;
 c+=.30*C(1,.99,.93)*(steam(sq,0)+.7*steam(sq+V(.016,0),2.1));
 // Leaves outside play with the sun on wall and table
 float sun=smoothstep(.50,.72,light(c))*smoothstep(.55,.75,u.x+.25*(u.y-.6));
 float dance=N(V(p.x*7+.25*sin(T*.5),p.y*9+.22*sin(T*.37+1)))-.5;
 c*=1+.22*sun*dance*(1-zone(u,V(.62,.58),V(.30,.22)));
 c+=C(1,.93,.72)*.15*beams(p,V(.95,.05),2)*smoothstep(.45,.75,u.x);
 c+=C(1,.98,.90)*.55*sparks(p+4,6.5)*smoothstep(.40,.62,u.x)*smoothstep(.95,.7,u.y);
 c+=C(1,1,1)*.55*gleam(p,75)*zone(u,V(.722,.33),V(.055,.11));
 return c;
}
