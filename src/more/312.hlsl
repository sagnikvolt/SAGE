// name: Wish Festival
// effort: 200
// shelves: Adventure, Calm
// day: Evening, Night
// colours: 110f25 ffb36f bcddee fff5ef
// night: yes
// dial: 3
// clock: 0.20 0.25
// widgets: 0.20
// stamp: 15
#define FOCUS .62
static const float DOWN=292;
#define LEAFS 56
static const float4 LEAF_AT[56]={float4(320,1166,77,57),float4(190,1166,59,58),float4(1292,1166,72,34),float4(1408,1166,30,16),float4(1031,1166,75,39),float4(616,1088,73,69),float4(0,1088,97,76),float4(544,1166,48,54),float4(770,1166,71,52),float4(911,1166,64,48),float4(1024,1088,83,65),float4(544,1088,70,72),float4(1315,1088,78,63),float4(251,1166,67,58),float4(1548,1088,67,59),float4(1395,1088,80,63),float4(977,1166,52,45),float4(1186,1166,64,37),float4(1477,1088,69,62),float4(925,1088,97,66),float4(399,1166,69,56),float4(843,1166,66,52),float4(1134,936,77,86),float4(745,936,40,94),float4(1213,936,86,83),float4(594,1166,58,54),float4(1252,1166,38,36),float4(358,1088,85,73),float4(0,1166,118,60),float4(470,1166,72,56),float4(446,936,69,108),float4(445,1088,97,73),float4(1109,1088,66,64),float4(1150,1166,34,38),float4(1108,1166,40,39),float4(1415,936,92,80),float4(814,1088,109,68),float4(120,1166,68,59),float4(1509,936,64,79),float4(1301,936,112,83),float4(1008,936,79,88),float4(654,1166,52,53),float4(1617,1088,46,57),float4(99,1088,86,74),float4(182,936,119,128),float4(517,936,88,98),float4(1575,936,87,79),float4(838,936,119,93),float4(1366,1166,40,31),float4(708,1166,60,53),float4(1177,1088,104,64),float4(187,1088,52,74),float4(607,936,136,95),float4(303,936,141,121),float4(691,1088,121,69),float4(241,1088,115,74)};
static const float4 LEAF_ON[56]={float4(928,-2,970,13),float4(995,-2,1021,13),float4(1044,-2,1079,8),float4(1106,-2,1130,6),float4(808,-2,848,6),float4(868,-2,904,29),float4(907,30,951,67),float4(892,70,915,100),float4(752,56,787,78),float4(712,88,742,106),float4(816,53,857,80),float4(782,82,819,122),float4(1043,78,1086,112),float4(999,116,1031,138),float4(968,139,1002,161),float4(906,159,947,186),float4(1052,136,1079,154),float4(1284,-2,1317,10),float4(1282,43,1310,64),float4(1210,53,1266,80),float4(1196,100,1233,125),float4(1303,94,1343,116),float4(1243,100,1282,141),float4(1626,5,1657,39),float4(1580,-2,1625,19),float4(1486,18,1516,51),float4(1528,52,1551,71),float4(1531,16,1577,48),float4(1507,94,1558,119),float4(1563,154,1598,177),float4(1597,141,1637,205),float4(1489,184,1549,205),float4(1579,217,1615,241),float4(1632,282,1651,302),float4(1570,309,1589,329),float4(1543,238,1587,274),float4(1476,277,1540,309),float4(1598,314,1642,347),float4(1602,354,1633,382),float4(1502,358,1574,386),float4(1587,428,1646,479),float4(1614,576,1645,602),float4(1620,620,1645,641),float4(1580,521,1633,559),float4(1506,520,1579,608),float4(1489,607,1536,657),float4(1570,624,1614,660),float4(1502,672,1557,715),float4(1460,731,1478,750),float4(1445,745,1476,769),float4(1365,715,1437,742),float4(1614,753,1639,789),float4(1517,779,1582,804),float4(1337,817,1419,870),float4(1395,803,1448,824),float4(1262,864,1326,918)};
#define LAMPS 3
static const float4 LAMP_AT[3]={float4(1089,936,43,88),float4(787,936,49,94),float4(959,936,47,92)};
static const float4 LAMP_ON[3]={float4(1259,316,1279,318),float4(1228,438,1252,441),float4(1162,590,1185,592)};
static const int LEAF_GO[145]={0,0,0,0,0,0,0,2,7,15,23,28,33,39,42,47,53,53,53,53,53,53,53,55,59,65,72,76,80,85,87,94,103,103,103,103,103,103,103,103,103,104,106,107,108,109,110,116,125,125,125,125,125,125,125,125,125,125,125,125,125,125,126,130,138,138,138,138,138,138,138,138,138,138,138,138,138,138,138,141,146,146,146,146,146,146,146,146,146,146,146,146,146,146,146,150,157,157,157,157,157,157,157,157,157,157,157,157,157,158,161,168,175,175,175,175,175,175,175,175,175,175,175,175,175,177,182,191,196,196,196,196,196,196,196,196,196,196,196,196,197,199,202,205,207};
static const int LEAF_IN[207]={8,9,4,8,9,10,11,0,4,5,6,7,8,10,11,0,1,2,5,6,7,12,13,1,2,3,12,13,3,12,19,20,22,17,18,19,20,21,22,17,18,21,24,25,26,27,28,23,24,25,26,27,28,8,9,8,9,10,11,6,7,8,10,11,15,6,7,12,13,14,15,16,12,13,14,16,12,19,20,22,18,19,20,21,22,18,21,24,26,27,28,29,31,32,23,24,26,27,28,29,30,31,32,15,14,15,14,22,22,36,29,31,32,34,35,36,29,30,31,32,33,34,35,36,37,36,34,35,36,39,33,34,35,36,37,38,39,40,39,43,44,38,39,40,43,44,43,44,45,46,40,41,42,43,44,45,46,50,48,49,50,44,45,46,47,48,49,50,41,42,44,45,46,47,51,50,53,48,49,50,53,54,45,46,47,48,49,50,52,53,54,45,46,47,51,52,55,53,55,53,54,55,52,53,54,51,52};
#define SIT V(129,936),V(51,140),DOWN
#define SIT_ 129,936,51,140
#define ARM V(1283,1088),V(30,64),DOWN
#define ARM_ 1283,1088,30,64
#define PAPER V(0,936),V(127,150),DOWN
#define PAPER_ 0,936,127,150
/// Rounds of 56 seconds: one lantern of the many loses its way and comes to the railing. The kitten taps it, and off it goes to the others.
float now(){return frac(T/56+.30)*56;}
float gust(float x){return pow(saturate(sin(T*.31-x*2)),6)+.6*pow(saturate(sin(T*.47+2-x*2)),8);}
/// Way of the lost lantern: xy its middle, z its size, w how it leans
float4 lost(float t){
 float a=saturate(t/21),b=saturate((t-24.2)/19);a=a*a*(3-2*a);
 V at=lerp(V(700,742),V(1229,614),a)+V(26*sin(T*.5)*(1-a),-70*sin(3.1416*a)+5*sin(T*1.1));
 float s=lerp(.10,.52,pow(a,1.5));
 at=lerp(at,V(1050,-120),b*b*(1.8-.8*b))+V(-120*sin(3.1416*pow(b,.6)),0);
 float hit=t>24?exp(-(t-24)*.8)*sin((t-24)*4.2):0;
 return float4(at,s*(1-.25*b),-.50*hit+.06*sin(T*.9));
}
/// A paper lantern. `d` from its middle, in points of a lantern 150 high; it glows from its flame.
void paper(V d,float lean,float phase,float seen,inout C c){
 d=turn(d,lean);float fl=1+.10*sin(T*7.3+phase*9)*sin(T*3.1+phase*5)+.06*sin(T*13+phase);
 c+=C(1,.52,.20)*(.30*glow(d-V(0,18),95)+.10*glow(d,210))*fl*seen;
 [branch]if(abs(d.x)<66&&abs(d.y)<78){
  // The flame licks; the paper breathes with the warm air
  float low=smoothstep(40,62,d.y);d.x+=low*1.6*sin(T*9+phase+d.y*.2);d.x/=1+.015*sin(T*1.3+phase);
  float4 f=part(d+V(63.5,75),PAPER);f.rgb*=lerp(1.02,1.24,smoothstep(-60,60,d.y))*fl;f.rgb=f.rgb*C(1.06,.86,.66)+C(.12,.05,.0);c=lerp(c,f.rgb,f.a*seen);
 }
}
static const V LOT[16]={V(0.236,0.052),V(0.103,0.488),V(0.396,0.925),V(0.155,0.325),V(0.067,0.769),V(0.402,0.227),V(0.918,0.671),V(0.800,0.116),V(0.765,0.555),V(0.222,0.943),V(0.537,0.413),V(0.277,0.854),V(0.173,0.282),V(0.106,0.699),V(0.214,0.155),V(0.927,0.568)};
/// How far each is on its way, 0 to 1
float onway(int i){return frac(T/112+i*.0625+.022*LOT[i].x);}
/// The many: they rise from the island and go up to the right, each on its own way. xy place, z size
C one(int i){
 float r=LOT[i].x,q=LOT[i].y,t=onway(i),k=pow(t,1.5);
 V at=V(480+220*(q-.5),694-26*r)+V((250+440*q)*k+30*sin(T*.21+i*2)*t,-(720+170*(1-q))*k-140*t*(1-t));
 return C(at,.035+.36*k*(.6+.7*r));
}
void many(V q,inout C c){
 [branch]if(q.x<330||q.x>1440||q.y<360-1.6*(q.x-330)||q.y>800-.62*(q.x-560))return;
 [loop]for(int i=0;i<16;i++){
  C l=one(i);float t=onway(i),seen=smoothstep(0,.05,t)*smoothstep(1,.97,t);V d=(q-l.xy)/l.z;
  [branch]if(dot(d,d)<330*330){
   [branch]if(l.z<.075){float f=1+.15*sin(T*5+i*3);c+=C(1,.55,.22)*seen*f*(.35*glow(d,120));c=lerp(c,C(1,.80,.42)*f,seen*smoothstep(62,40,length(d*V(1.1,.9))));}
   else paper(d,.10*sin(T*.7+i*1.7),i,seen,c);
  }
 }
}
/// Their light on the lake: a broken streak below each
void mirrored(V q,V at,float s,float seen,inout C c){
 float y=762+(757-at.y)*.34,far=1+(y-757)*.02,x=q.x-at.x+(3+far*2.5)*sin(q.y*.55-T*2.1+at.x)+2*sin(q.y*1.3+T*1.7);
 c+=C(1,.50,.17)*seen*exp(-pow(x/(3+34*s),2))*exp(-pow((q.y-y)/(16+90*s),2))*(.25+.75*smoothstep(.35,.75,N(V(q.x*.03,q.y*(.42-.0009*(q.y-757))-T*1.6))))*(.28+.9*s);
}
/// The kitten on the railing. `d` from where it sits.
void kitten(V d,float t,inout C c){
 [branch]if(abs(d.x)>46||d.y<-84||d.y>44)return;
 float reach=smoothstep(23.2,23.75,t)*smoothstep(25.5,24.7,t);
 // The rail lies in its shadow
 c*=1-.45*glow((d-V(0,3))*V(1,5),24);
 V e=d;float up=smoothstep(0,-66,e.y),tail=smoothstep(4,36,e.y);
 // It breathes, leans after the light, and its tail hangs and swings
 float look=.05*smoothstep(12,22,t)-.10*smoothstep(24.6,32,t)+.03*smoothstep(36,42,t)+.03*sin(T*.6);
 e.x-=tail*tail*(7*sin(T*1.5)+3*sin(T*2.9+1)+9*reach*sin(T*11))*1.0;
 e=lerp(e,turn(e-V(0,-30),look*up)+V(0,-30),up);e.y/=1+.018*sin(T*2.1)*(1-tail);e.y+=reach*2.5*up;
 // One ear twitches
 float twitch=pow(saturate(sin(T*.83)),24)*sin(T*31);e.x+=twitch*2.2*smoothstep(-58,-70,e.y);
 C tone=C(.80,.78,.86);
 float4 a=part(e*1.25+V(25,90),SIT);
 // The foreleg turns in the shoulder, from behind the chest up to the paper
 [branch]if(reach>0){V S=V(-9.2,-36);float4 b=part((turn(e-S,1.75*(1-reach)-.22*smoothstep(23.8,24.05,t)*smoothstep(24.5,24.1,t))+S)*1.25+V(33.5,90),ARM);a=float4(lerp(b.rgb,a.rgb,a.a),max(a.a,b.a));}
 // The lantern's light falls on it when it is near
 float warm=smoothstep(14,21,t)*smoothstep(29,24.5,t);
 a.rgb*=tone+warm*C(.40,.20,.02)*smoothstep(14,-22,e.x);
 c=lerp(c,a.rgb,a.a);
}
V move(V u){
 V a=u*0;
 // The lake, but not the rocks
 float rock=smoothstep(.63,.60,u.x-.25*smoothstep(.885,.90,u.y));
 [branch]if(u.y>.812&&rock>0)a+=ripple(u,.812,.0024)*rock;
 return a;
}
C life(V u,V p,C c){
 V q=u*V(1664,936);float t=now(),lake=smoothstep(757,760,q.y);
 // Night sky: stars, and thin cloud that drifts before the last light
 float sky=smoothstep(.62,.35,u.y)*smoothstep(.10,.02,max(c.r-c.b*.55,0))*step(q.x,1500);
 [branch]if(sky>0)c+=C(.80,.88,1)*(.85*stars(p)+.45*stars(p*1.7+3))*sky*smoothstep(.5,.30,c.b);
 [branch]if(q.y>430&&q.y<700&&q.x<1230){
  float band=smoothstep(430,540,q.y)*smoothstep(700,640,q.y);c*=1+.42*band*(mist(V(p.x*2.2-T*.013,p.y*11))-.47)*smoothstep(1230,1130,q.x);
 }
 // Mist lies between the hills and moves on
 [branch]if(q.y>600&&q.y<770&&q.x<1230){float m=smoothstep(600,690,q.y)*smoothstep(770,745,q.y)*smoothstep(1230,1120,q.x);
  PAINT(ink(0x5a6fa6),.44*m*smoothstep(.40,.74,mist(V(p.x*2.6+T*.022,p.y*9)))*(1-smoothstep(.10,.35,c.r-c.b)));}
 // Windows on the island: people come and go
 [branch]if(q.y>600&&q.y<757&&q.x<1040){float lit=smoothstep(.12,.40,c.r-c.b);[branch]if(lit>0&&(q.x<700||q.y>694)){V h=floor(q/V(17,13));float n=rnd(h);c*=1+lit*(.16*sin(T*(1.1+2*n)+n*40)+.10*sin(T*5.7+n*90)*step(.6,n)-.55*step(.90,rnd(h+floor(T*.09+n*7))));}}
 // The lamps of the great house breathe
 [branch]if(q.x>1130&&q.y>250&&q.y<720){float lit=smoothstep(.25,.6,c.r-c.b)*smoothstep(1130,1160,q.x);c*=1+lit*(.07*sin(T*.9+floor(q.y/150)*2)+.05*sin(T*3.7+floor(q.x/90)));}
 // Light on the lake is broken by every wave
 [branch]if(lake>0){
  float gold=smoothstep(.10,.35,c.r-c.b),w=N(V(q.x*.035+T*.3,(q.y-757)*(.46-.0011*(q.y-757))-T*1.5));
  c*=1+lake*(gold*(1.1*w-.55)+(1-gold)*.42*(w-.5));
  c+=C(.30,.42,.78)*.20*glints(u,.81)*lake*(1-gold);
  [branch]if(q.x<1330&&q.y<900){[loop]for(int i=0;i<16;i++){C l=one(i);[branch]if(abs(q.x-l.x)<60){float k=onway(i);mirrored(q,l.xy,l.z,smoothstep(0,.05,k)*smoothstep(1,.7,k)*step(q.x-.25*max(q.y-820,0),1060),c);}}}
 }
 // The great house stands before the lanterns: they pass behind it
 C behind=c;float house=smoothstep(0,3,max(q.x-1262-2.1*max(292-q.y,0),0)*step(q.y,310)+max(q.x-1212,0)*step(310,q.y)*step(q.y,560)+max(q.x-1135,0)*step(560,q.y));
 // The great bough hangs nearer than any lantern
 float bough=q.y<250&&q.x>860?smoothstep(.185,.125,behind.b):0;
 [branch]if(house<1&&q.y<757){many(q,c);c=lerp(c,behind,max(house,bough));}
 // The three lamps under the eaves swing in the wind, the tassel after the lamp
 [branch]if(q.x>1085&&q.x<1380&&q.y>250&&q.y<730)[loop]for(int i=0;i<LAMPS;i++){
  float4 at=LAMP_AT[i],on=LAMP_ON[i];V d=q-on.zw;[branch]if(abs(d.x)<98&&d.y>-68&&d.y<130){
   float w=.075*wind(i*1.3,T*.9)+.05*gust(.8)*sin(T*2.2+i);V e=turn(d,w);e=lerp(e,turn(e-V(0,46),.10*sin(T*1.9-1+i*2)+.8*w)+V(0,46),smoothstep(44,56,e.y));
   float fl=1+.12*sin(T*3.3+i*5)*sin(T*1.7+i);c+=(i==1?C(1,.16,.06):C(1,.58,.22))*.30*glow(d-V(0,30),40)*fl;
   float4 f=part(e+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*fl,f.a);
  }
 }
 // The kitten, and the lantern that comes to it
 kitten(q-V(1283,668),t,c);
 {float4 l=lost(t);float seen=smoothstep(0,2.5,t)*smoothstep(43.5,41,t);V d=(q-l.xy)/l.z;
  [branch]if(seen>0&&dot(d,d)<420*420)paper(d,l.w,7,seen*(1-bough),c);
  [branch]if(seen>0&&lake>0&&abs(q.x-l.x)<70)mirrored(q,l.xy,l.z,seen*smoothstep(30,22,t)*step(q.x-.25*max(q.y-820,0),1055),c);}
 // Leaves that come loose, turn over and over, and go down to the lake
 [loop]for(int k=0;k<5;k++){
  float r=rnd(V(k,5)),s=frac(T/(17+7*r)+k*.23),z=rnd(V(k,floor(T/(17+7*r)+k*.23)));
  V at=V(900+520*z-190*s+46*sin(s*13+k),40+60*r+790*s+16*sin(s*26+k));V d=q-at;
  [branch]if(dot(d,d)<34*34){
   int j=k*3+3;float4 a=LEAF_AT[j],on=LEAF_ON[j];float fl=sin(T*1.9+k*2);d=turn(d,T*(.5+.4*r)+1.6*sin(s*13));d.x/=.30+.70*abs(fl);
   float4 f=part(d*1.7+on.zw-on.xy,a.xy,a.zw,DOWN);c=lerp(c,f.rgb*(fl>0?1:.62),f.a*smoothstep(0,.04,s)*smoothstep(1,.95,s));
  }
 }
 // The maple: every leaf turns on its own stem
 float blow=gust(u.x);
 [branch]if(q.x>700&&(q.y<240||q.x>1250))LEAVESG(LEAF,q,.105,.35+1.0*blow,0)
 return c;
}
