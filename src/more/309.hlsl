// name: Sky Isles
// effort: 225
// A new painting for the older wallpaper of this name.
#define FOCUS .7
static const float DOWN=1224;
#define STRANDS 4
static const float4 STRAND_AT[4]={float4(247,1736,64,137),float4(808,1736,49,115),float4(54,1736,91,168),float4(531,1736,63,122)};
static const float4 STRAND_ON[4]={float4(488,598,520,600),float4(568,639,590,642),float4(914,637,965,640),float4(1092,648,1128,650)};
#define TUFTS 29
static const float4 TUFT_AT[29]={float4(859,1736,107,114),float4(968,1736,100,114),float4(103,1908,91,100),float4(1043,2011,110,65),float4(1106,1736,118,112),float4(1226,1736,106,111),float4(600,1908,123,96),float4(1467,1736,129,108),float4(296,2011,107,83),float4(196,1908,92,99),float4(290,1908,118,98),float4(482,1908,116,97),float4(726,1736,80,117),float4(91,2011,112,84),float4(410,1908,70,98),float4(1498,2011,93,62),float4(0,2098,106,61),float4(1155,2011,104,64),float4(1437,1908,116,86),float4(714,2011,69,71),float4(1555,1908,90,86),float4(347,2098,72,52),float4(1598,1736,65,86),float4(1226,1908,72,87),float4(523,2011,63,77),float4(588,2011,64,73),float4(790,2098,46,46),float4(654,2011,58,73),float4(108,2098,52,61)};
static const float4 TUFT_ON[29]={float4(833,279,882,329),float4(980,231,1026,276),float4(834,329,866,381),float4(873,367,926,418),float4(934,268,998,329),float4(1006,270,1056,328),float4(902,224,963,261),float4(867,302,937,367),float4(990,331,1051,386),float4(1036,241,1083,270),float4(938,330,998,382),float4(878,261,937,312),float4(1564,301,1601,365),float4(1480,301,1542,330),float4(1478,347,1499,401),float4(1546,385,1600,415),float4(1488,391,1532,442),float4(1538,299,1588,308),float4(1487,352,1549,392),float4(824,378,876,412),float4(780,382,825,425),float4(821,416,880,459),float4(758,382,776,433),float4(1274,319,1315,351),float4(1255,336,1282,374),float4(1286,363,1331,408),float4(1255,322,1263,331),float4(1255,361,1286,414),float4(1312,332,1356,369)};
#define SPIKES 8
static const float4 SPIKE_AT[8]={float4(1070,1736,34,113),float4(0,1736,52,170),float4(147,1736,48,139),float4(197,1736,48,138),float4(785,2011,31,71),float4(841,1908,124,91),float4(1261,2011,87,64),float4(838,2098,60,45)};
static const float4 SPIKE_ON[8]={float4(1632,669,1645,775),float4(1596,665,1618,830),float4(1559,701,1588,838),float4(1528,729,1560,862),float4(1512,783,1540,850),float4(1424,686,1497,770),float4(1108,852,1186,892),float4(1195,826,1222,870)};
#define GREENS 16
static const float4 GREEN_AT[16]={float4(410,1736,119,123),float4(596,1736,128,118),float4(725,1908,114,95),float4(898,2011,143,69),float4(0,1908,101,101),float4(818,2011,78,70),float4(421,2098,162,51),float4(1300,1908,135,87),float4(1334,1736,131,110),float4(678,2098,110,47),float4(967,1908,125,88),float4(405,2011,116,83),float4(1094,1908,130,88),float4(205,2011,89,84),float4(0,2011,89,85),float4(1142,2098,52,34)};
static const float4 GREEN_ON[16]={float4(1404,819,1453,926),float4(1444,803,1507,874),float4(1233,847,1290,912),float4(1438,873,1519,967),float4(1518,826,1582,899),float4(1592,813,1655,857),float4(1169,891,1263,967),float4(1280,855,1340,942),float4(1302,813,1369,893),float4(1120,895,1182,950),float4(1340,854,1400,952),float4(1367,812,1411,855),float4(1162,854,1231,920),float4(1581,832,1642,918),float4(1547,857,1593,967),float4(1120,908,1128,969)};
#define FLOWERS 14
static const float4 FLOWER_AT[14]={float4(1243,2098,31,26),float4(1196,2098,45,34),float4(1112,2098,28,35),float4(943,2098,43,40),float4(988,2098,39,36),float4(900,2098,41,43),float4(226,2098,53,54),float4(1276,2098,31,26),float4(1593,2011,58,62),float4(1427,2011,69,63),float4(162,2098,62,56),float4(281,2098,64,54),float4(1350,2011,75,64),float4(585,2098,55,50)};
static const float4 FLOWER_ON[14]={float4(1218,801,1230,824),float4(1317,787,1339,816),float4(1228,856,1243,884),float4(1178,870,1198,903),float4(1213,906,1233,934),float4(1481,876,1501,912),float4(1381,769,1407,819),float4(1455,755,1476,788),float4(1466,754,1490,812),float4(1418,764,1450,816),float4(1398,815,1430,865),float4(1279,816,1311,862),float4(1317,822,1355,881),float4(1293,878,1321,922)};
#define SIT V(642,2098),V(34,48),DOWN
#define SIT_ 642,2098,34,48
#define HOP V(1029,2098),V(55,36),DOWN
#define HOP_ 1029,2098,55,36
#define WING V(1086,2098),V(24,36),DOWN
#define WING_ 1086,2098,24,36
#define BALLOON V(313,1736),V(95,128),DOWN
#define BALLOON_ 313,1736,95,128
#define HUB V(.8180,.2510)
/// The sails, seen from the front. x: cloth, y: wood
V sails(V d){
 V o=0;float r=length(d);
 [branch]if(r<.218){
  V q=turn(d,T*.38+.35);
  q=abs(q.x)>abs(q.y)?(q.x>0?q:-q):(q.y>0?V(q.y,-q.x):V(-q.y,q.x));
  float cloth=aa(max(abs(q.x-.123)-.078,abs(q.y-.0185)-.0145));
  float lath=min(abs(frac((q.x-.045)/.0195+.5)-.5)*.0195,abs(q.y-.0185));
  o.x=cloth;
  o.y=max(bar(q,V(0,0),V(.206,0),.0023),max(.62*cloth*aa(lath-.0007),.70*cloth*aa(-(max(abs(q.x-.123)-.0768,abs(q.y-.0185)-.0133)))));
  o.y=max(o.y,disc(d,.0105));
 }
 return o;
}
float fall(V u){return max(max(zone(u,V(.450,.815),V(.034,.175)),zone(u,V(.520,.830),V(.012,.150))),zone(u,V(.814,.725),V(.018,.110)));}
/// Flowers that hang from the island and its trees, in the wind
V sway(V u){
 V a=u*0;
 a+=hang(u,V(.948,.590),V(.022,.110),.0060,3);
 return a;
}
/// From the screen to the island as it was painted: it floats up and down and rolls a little
V isle(V q){V d=q-V(1050,620)-V(5*sin(T*.23),11*sin(T*.47));return turn(d,.0055*sin(T*.31+1))+V(1050,620);}
/// A fall between its left and right edge, from the lip into the clouds without a break. `l`: x at the lip, in the middle and at the foot
float2 pour(V v,float top,float3 l,float3 r,float id){
 float y=(v.y-top)/90,a=lerp(l.x,l.y,saturate(y)),b=lerp(r.x,r.y,saturate(y));y=saturate((v.y-top-90)/170);a=lerp(a,l.z,y);b=lerp(b,r.z,y);
 float w=b-a,x=(v.x-a)/w,fast=T*3.1,far=(v.y-top)/100;
 float s=N(V(x*w*.42+id*9,far*1.5-fast*.55))*.55+N(V(x*w*.95+id*5,far*2.7-fast))*.45;
 float edge=smoothstep(-.02,.16,x+.10*(s-.5))*smoothstep(1.02,.84,x+.10*(s-.5));
 float thin=smoothstep(60,250,v.y-top);                // further down it frays into veils
 return float2(edge*lerp(1,smoothstep(.22,.62,s),.75*thin),s);
}
V move(V u){
 V a=u*0;
 [branch]if(u.x<.45){
 a.y+=.0095*sin(T*.50)*zone(u,V(.143,.590),V(.095,.125))+.0080*sin(T*.44+2)*zone(u,V(.226,.660),V(.045,.060));
 a.y+=.0060*sin(T*.40+4)*zone(u,V(.395,.465),V(.055,.060));}
 return a;
}
float gust(){return pow(saturate(sin(T*.31)),6)+.6*pow(saturate(sin(T*.53+2)),8);}
/// The top of the near wall of the bridge and the path on both sides: the rabbit runs on it from the garden (0) to the brook (1)
V way(float a){
 static const V P[10]={V(1135,541),V(1105,530),V(1078,518),V(1052,503),V(1030,493),V(1005,486.5),V(982,487),V(950,494.5),V(915,511),V(880,526)};
 float s=clamp(a,0,.9999)*9;int i=(int)s;return lerp(P[i],P[i+1],s-i);
}
void rabbit(V q,inout C c){
 [branch]if(q.x>840&&q.x<1180&&q.y>425&&q.y<570){
  // Ten short hops over, with a rest on top of the bridge to look at the view; later ten back
  float t=frac(T/46+.1)*46,h=2.1*clamp(t-6,0,2.8572)+2.1*clamp(t-17,0,1.9048);bool home=t>27;
  if(home)h=10-2.1*clamp(t-27,0,4.7620);
  bool run=(t>6&&t<8.8571)||(t>17&&t<18.9047)||(t>27&&t<31.7619);
  // One hop: it crouches, springs, flies and lands; only in the air does it get forward
  float f=run?frac((home?10-h:h)+1e-4):0,fly=saturate((f-.26)/.58),n=home?10-floor(10-h+1e-4):floor(h+1e-4);
  V at=way((n+(home?-fly:fly))/10),to=way((n+(home?-1:1))/10);
  float air=4*fly*(1-fly),low=run?smoothstep(0,.13,f)*smoothstep(.28,.16,f)+smoothstep(.82,.90,f)*smoothstep(1,.93,f):0;
  if(!run)at=way(round(h)/10);
  float up=9.5*air;V d=q-at;
  // Its shadow stays on the stones: tight and dark under the paws, wide and faint while it flies
  float2 e=d-V(home?-1:1,.5);float lean=(to.y-way(n/10).y)/(to.x-way(n/10).x+1e-3);if(run)e.y-=e.x*lean*.8;
  c*=1-lerp(.46,.20,air)*exp(-(e.x*e.x/lerp(130,190,air)+e.y*e.y/lerp(9,15,air)));
  c*=1-.16*glow(e*V(1,2.6),19);
  d.y+=up;d.x*=home?1:-1;float4 r;
  if(run&&air>.02){
   float tilt=-.30*(1-2*fly)*step(.001,air);d=turn(d,-tilt);d.y/=1-.16*low;d.x/=1+.09*low-.05*air;r=part(d+V(27,33),HOP);
  }else{ // sitting: it breathes, twitches its ears and looks up; between two hops it gathers itself
   d.y/=1-.20*low;d.x/=1+.10*low;
   float ear=smoothstep(-26,-44,d.y),tw=pow(saturate(sin(T*1.3)),20)*sin(T*31);
   d.x-=ear*(2.2*tw+1.2*sin(T*.9));d.y/=1+.018*sin(T*3.2);
   r=part(d+V(17,45),SIT);
  }
  r.rgb*=lerp(1,.86,smoothstep(-9,0,d.y));
  c=lerp(c,r.rgb*C(1.04,.98,.97),r.a);
 }
}
void balloon(V q,inout C c){
 V at=V(610+190*sin(T*.043+1.9),205+38*sin(T*.071)+7*sin(T*.45)),d=q-at;
 [branch]if(abs(d.x)<70&&abs(d.y)<85){
  d=turn(d-V(0,-60),.05*sin(T*.45+1)+.03*sin(T*.83))+V(0,-60);
  float4 f=part(d+V(47,64),BALLOON);f.rgb+=C(1,.62,.25)*.38*glow(d-V(0,18),34)*pow(saturate(sin(T*.6)),6)*(.8+.2*sin(T*19));
  c=lerp(c,f.rgb,f.a*.97);
 }
}
/// A butterfly visits the flowers one after the other; sitting, it opens and shuts its wings slowly
void butterfly(V q,int n,inout C c){
 static const V F[6]={V(1355,846),V(1490,780),V(1622,672),V(1407,786),V(1321,896),V(1583,708)};
 float t=T/(8.5+n)+n*.37,k=floor(t),f=frac(t)*(8.5+n),fly=saturate(f/3.4),e=smoothstep(0,1,fly);int i=(int)(k*(n==1?5:1)+n*2)%6,j=(int)((k+1)*(n==1?5:1)+n*2)%6;
 V a=F[i],b=F[j],at=lerp(a,b,e)+sin(3.1416*e)*V(26*sin(f*2.6+n),-62-16*sin(f*3.9+n*2)),d=q-at;
 [branch]if(dot(d,d)<34*34){
  bool up=fly<1;float beat=up?abs(sin(T*21+n)):.55+.45*sin(T*1.7+n);beat=lerp(.16,1,beat);
  d=turn(d,.30*sign(b.x-a.x)*(up?1:.6)+(up?.12*sin(T*21+n):0));
  V w=V(abs(d.x)/beat,d.y);float4 g=part((w+V(0,16))*1.15,WING);
  C l=n==1?lerp(light(g.rgb),g.rgb,.35)*C(.72,.86,1.20):n==2?g.rgb*C(1.06,1.0,.80):g.rgb;l*=.80+.28*beat;c=lerp(c,l,g.a);
  V e=d/936;c=lerp(c,ink(0x6a4538),max(bar(e,V(0,-.0075),V(0,.009),.0011),.7*max(bar(e,V(0,-.0075),V(-.0045,-.016),.0003),bar(e,V(0,-.0075),V(.0045,-.016),.0003))));
 }
}
C life(V u,V p,C c){
 V k=V(1.777,1),q0=u*V(1664,936);
 // The clouds go by behind the island, the nearer the faster; far isles and the flowers in front stay
 float go=smoothstep(.17,.40,u.y)*(1-zone(u,V(.143,.590),V(.115,.150)))*(1-zone(u,V(.226,.660),V(.060,.080)))*(1-zone(u,V(.395,.465),V(.075,.090)))*(1-zone(u,V(.286,.500),V(.070,.055)))*(1-smoothstep(1.22,1.38,u.x*.62+u.y));
 [branch]if(go>.01){
  float deep=smoothstep(.1,1,u.y),x=frac(T/6.5),z=frac(x+.5);V o=V(.030+.060*deep,-.004)*go;
  V e=u+o*(x-.5),f=u+o*(z-.5);e.x=1-abs(1-e.x);f.x=1-abs(1-f.x);
  c=lerp(c,lerp(art(e),art(f),smoothstep(.12,.88,abs(2*x-1))),smoothstep(0,.3,go));
 }
 // The water of the small isle
 float w=zone(u,V(.161,.610),V(.009,.075))*smoothstep(.42,.62,light(c));
 [branch]if(w>0)c*=1+w*.40*(N(V(u.x*260,u.y*15-T*2.4))*.6+N(V(u.x*430,u.y*31-T*3.7))*.4-.47);
 // Clouds change their light
 float warm=smoothstep(.45,.75,light(c)),air=mist(p*V(1.2,2.8)+V(-T*.030,T*.002));
 c+=C(1,.70,.50)*.13*warm*(air-.48)*smoothstep(.42,.30,u.x+.1*u.y);
 [branch]if(u.y<.45)PAINT(ink(0x7c5a7a),.60*birds(p+V(.3,-.02),53));
 // The airship sails right over the sky and goes behind the island
 {
  float way=frac(T/96.+.52);V at=V(1300-1420*way,330-70*way+9*sin(T*.42)),d=(q0-at)/(1.15+.75*way);
  [branch]if(abs(d.x)<40&&abs(d.y)<26){d=turn(d,.035*sin(T*.42+1.2));float4 f=part((d+V(38,24))*3,V(1210,936),V(228,144),DOWN);c=lerp(c,f.rgb*1.03,f.a);
   V r=d-V(30.5,-.5);c=lerp(c,ink(0x7a4f45),.75*smoothstep(1.1,.5,abs(r.x))*smoothstep(5.4,4.6,abs(r.y))*(.55+.45*sin(T*23)));}
 }
 balloon(q0,c);
 // The great island
 V v=isle(q0),s0=v/V(1664,936);
 [branch]if(v.x>440&&v.y>96){
  float4 f=part(v+sway(s0)*V(1664,936)-V(450,104),V(0,936),V(1200,796),DOWN);C l=f.rgb;
  float fa=fall(s0)*smoothstep(.42,.62,light(l));
  [branch]if(fa>0)l*=1+fa*.55*(N(V(s0.x*260,s0.y*15-T*3.0))*.6+N(V(s0.x*430,s0.y*31-T*4.6))*.4-.47);
  float veil=0,white=0;
  [branch]if(v.x>690&&v.x<890&&v.y>625){
   float2 p1=pour(v,618,float3(726,713,707),float3(741,739,739),1),p2=pour(v,612,float3(762,748,743),float3(790,784,783),2),p3=pour(v,632,float3(860,858,856),float3(868,869,870),3);
   veil=max(max(p1.x,p2.x),p3.x*.85);white=p1.x>p2.x?p1.y:p2.y;if(v.x>840)white=p3.y;
   veil*=smoothstep(648,700,v.y)*smoothstep(900,790,v.y);
  }
  float brook=max(zone(s0,V(.520,.590),V(.060,.040)),zone(s0,V(.470,.645),V(.040,.030)))*smoothstep(.45,.62,light(l))*smoothstep(.35,.2,l.r-l.b);
  [branch]if(brook>0)l*=1+brook*.35*(N(V(s0.x*150+T*1.6,s0.y*210-T*2))-.5);
  float lit=smoothstep(.30,.50,l.r-l.b)*smoothstep(.55,.72,light(l))*max(zone(s0,V(.700,.480),V(.060,.060)),zone(s0,V(.852,.390),V(.018,.10)));
  l+=C(1,.62,.24)*.28*lit*flame(floor(s0.x*20),1);
  V d=(s0-HUB)*k,sh=0,s=0;
  [branch]if(dot(d,d)<.060){sh=sails(d-V(-.012,.014));s=sails(d);}
  float wall=smoothstep(.055,.045,abs(d.x)-.10*max(d.y,0))*smoothstep(-.035,-.025,d.y);
  l*=1-.22*max(sh.x,sh.y)*wall;
  c=lerp(c,l,f.a);
  PAINT(lerp(ink(0xc6a3c4),ink(0xfff0ec),smoothstep(.28,.70,white)),.88*veil);
  [branch]if(abs(s0.x-.703)<.05&&s0.y<.33)PAINT(ink(0xfff1ee),.55*steam((s0-V(.7030,.328))*k,1));
  PAINT(lerp(ink(0xffe3c6),ink(0xeab69c),smoothstep(-.1,.18,d.x+d.y)),.93*s.x);
  PAINT(lerp(ink(0x8a5b40),ink(0x5a3830),smoothstep(-.05,.12,d.y)),s.y);
  PAINT(ink(0xc99463),disc(d+V(.002,.003),.0045));
  float blow=gust();
  // Every tuft of the trees moves for itself
  [branch]if(v.y<470&&v.x>750)LEAVES(TUFT,v,.052,.25+.7*blow,0)
  rabbit(v,c);
  // Strands of flowers swing below the edge, their ends last
  [branch]if(v.y>590&&v.y<810&&v.x<1160)[loop]for(int i=0;i<STRANDS;i++){
   float4 at=STRAND_AT[i],on=STRAND_ON[i];V m=v-on.xy;
   [branch]if(m.x>-34&&m.x<at.z+34&&m.y>-4&&m.y<at.w+6){
    float h=saturate((v.y-on.w)/130),k=i*2.3,w=pow(h,1.4)*(15*wind(k,T*1.2-1.5*h)+4*sin(T*1.9+k-3*h)+11*blow*sin(T*3.3+k-3.2*h));
    m.x-=w;m.y-=.10*abs(w);float4 f=part(m,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.07*sin(T*1.3+k-4*h)),f.a);
   }
  }
 }
 // Mist where the water falls into the clouds, and clouds that pass before its foot
 float spray=zone(u,V(.455,.950),V(.110,.100));
 [branch]if(spray>0)PAINT(ink(0xfff0f2),.55*spray*smoothstep(.35,.7,mist(p*5+V(0,T*.12))));
 PAINT(ink(0xf6cfd8),.62*smoothstep(.42,.74,air+.10*N(p*V(6,9)+V(-T*.16,0))-.05)*smoothstep(.72,.95,u.y)*(1-smoothstep(1.24,1.40,u.x*.62+u.y)));
 [branch]if(u.x>.35)PAINT(ink(0xffc4d0),.85*petals(p*1.05+2,.90)*smoothstep(.35,.55,u.x));
 [branch]if(u.y>.40)c+=C(1,.88,.60)*.45*sparks(p+6,6.5)*smoothstep(.40,.65,u.y);
 // The garden in front: lupins bend from the foot, tufts and blossoms swing on their stems
 [branch]if(q0.x>1085&&q0.y>630){
  float blow=gust();
  [loop]for(int i=0;i<SPIKES;i++){
   float4 at=SPIKE_AT[i],on=SPIKE_ON[i];V m=q0-on.xy;
   [branch]if(m.x>-30&&m.x<at.z+30&&m.y>-14&&m.y<at.w+8){
    V d=q0-on.zw;float l=saturate(length(d)/150),k=i*1.7;d=turn(d,.035*sin(T*1.1+k)*(1+l)+l*(.12*wind(k,T*1.2-l)+.09*blow*sin(T*3.7-2.4*l+k)));
    float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb,f.a);
   }
  }
  LEAVES(GREEN,q0,.045,.2+.8*blow,0)
  LEAVES(FLOWER,q0,.13,.2+.8*blow,0)
  [unroll]for(int n=0;n<3;n++)butterfly(q0,n,c);
 }
 return c;
}
