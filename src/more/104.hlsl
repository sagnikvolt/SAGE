// name: Moon Garden
// shelves: Nature, Calm
// day: Night
// effort: 205
// colours: 12233f f1f6ff c9dcff 7f9fd6
// night: yes
// dial: 2
// clock: 0.155 0.235
// widgets: 0.17
// stamp: 21
#define FOCUS .55
static const float DOWN=336;
#define CUPS 3
static const float4 CUP_AT[3]={float4(617,1224,64,30),float4(1315,936,104,57),float4(550,1224,65,32)};
static const float4 CUP_ON[3]={float4(786,728,818,743),float4(907,791,960,819),float4(1245,727,1278,743)};
#define LILYS 3
static const float4 LILY_AT[3]={float4(490,1224,58,34),float4(50,1224,75,47),float4(740,936,124,72)};
static const float4 LILY_ON[3]={float4(497,577,525,611),float4(1001,612,1039,656),float4(1415,712,1477,786)};
#define ROSES 22
static const float4 ROSE_AT[22]={float4(576,936,84,88),float4(304,936,270,234),float4(0,936,302,286),float4(662,936,76,74),float4(127,1224,46,46),float4(1193,936,68,61),float4(277,1224,43,39),float4(1263,936,50,60),float4(1007,936,63,63),float4(442,1224,46,36),float4(175,1224,48,46),float4(866,936,74,66),float4(1072,936,50,63),float4(403,1224,37,37),float4(322,1224,37,38),float4(1124,936,67,63),float4(361,1224,40,38),float4(225,1224,50,46),float4(1487,936,58,56),float4(942,936,63,65),float4(1421,936,64,57),float4(1547,936,48,54)};
static const float4 ROSE_ON[22]={float4(80,377,124,456),float4(105,467,240,673),float4(219,648,369,911),float4(509,700,546,766),float4(1024,106,1046,147),float4(1063,135,1098,188),float4(1085,66,1107,98),float4(1122,97,1145,149),float4(1154,109,1188,164),float4(1166,49,1190,80),float4(1027,222,1051,260),float4(1029,246,1066,303),float4(1007,273,1031,328),float4(975,236,994,267),float4(980,334,997,365),float4(1048,380,1080,436),float4(1467,89,1487,122),float4(1490,137,1515,176),float4(1521,134,1550,183),float4(1479,195,1516,251),float4(1565,248,1598,308),float4(1391,324,1415,370)};
static const int ROSE_GO[145]={0,0,0,0,0,0,0,0,0,0,1,6,10,10,11,12,12,12,12,12,12,12,12,12,12,12,15,22,27,27,29,33,36,36,36,36,36,36,36,36,36,36,42,47,48,48,50,55,59,60,61,61,61,61,61,61,61,61,65,69,69,69,70,72,73,75,77,78,79,79,79,79,79,79,80,81,81,81,81,81,81,82,84,86,88,89,90,90,90,90,90,90,90,90,90,90,90,91,93,95,97,99,101,101,101,101,101,101,101,101,101,101,101,101,102,103,104,106,108,108,108,108,108,108,108,108,108,108,108,108,109,110,111,112,113,113,113,113,113,113,113,113,113,113,113};
static const int ROSE_IN[113]={4,4,6,7,8,9,6,7,8,9,16,16,4,5,10,4,5,6,7,8,9,10,5,6,7,8,9,16,19,16,17,18,19,17,18,19,5,10,11,12,13,14,5,10,11,12,14,5,19,21,17,18,19,20,21,17,18,19,20,0,0,11,12,14,15,11,12,14,15,21,20,21,20,0,1,0,1,1,1,15,15,1,1,2,1,2,1,2,2,2,1,1,2,1,2,1,2,2,3,2,3,2,2,2,2,3,2,3,2,2,2,2,2};
#define WING V(1597,936),V(48,48),DOWN
#define WING_ 1597,936,48,48
#define BEETLE V(0,1224),V(48,48),DOWN
#define BEETLE_ 0,1224,48,48
float perch(float t){return smoothstep(16,20,t)*(1-smoothstep(27,29,t));}
float angle104(int i,float t){
 float a=(i<4?.038:.10)*wind(i*.79,T);
 if(i==0)a+=.082*perch(t)-.045*glow(V(t-29,0),.6);
 return a;
}
float shore(V q){
 float edge=345+204*smoothstep(630,718,q.y)+196*smoothstep(760,864,q.y);
 return smoothstep(2,21,q.y-556-max(q.x-690,0)*.062)*smoothstep(0,32,q.x-edge);
}
V drift104(V q){
 float near=smoothstep(387,296,q.x-max(q.y-640,0)*1.38)*smoothstep(310,461,q.y);
 float hedge=smoothstep(248,431,q.y)*smoothstep(565,490,q.y)*smoothstep(710,560,q.x);
 float arch=zone(q,V(1050,270),V(97,270))+zone(q,V(1144,92),V(137,92))+zone(q,V(1567,215),V(110,195));
 float bank=smoothstep(381,495,q.y)*smoothstep(574+.056*(q.x-790),518+.056*(q.x-790),q.y)*smoothstep(720,837,q.x)*(1-smoothstep(1150,1250,q.x)*smoothstep(1430,1325,q.x));
 float trees=zone(q,V(886,240),V(124,251))+zone(q,V(505,371),V(106,95))+zone(q,V(1540,38),V(230,88));
 trees+=zone(q,V(1340,305),V(130,148))+zone(q,V(1600,350),V(66,93));
 bank+=zone(q,V(1091,550),V(59,48))+zone(q,V(1482,548),V(68,75));
 float k=near*5+hedge*3.2+arch*2.8+bank*4+trees*3.6;
 return k*V(wind(q.x*.002+q.y*.001,T)+.19*sin(q.x*.061+T*1.6),.32*sin(T*1.41+q.x*.026));
}
V move(V u){
 V q=u*V(1664,936);
 [branch]if(q.y<550)return drift104(q)/V(1664,936);
 float water=shore(q);
 float pads=zone(q,V(1095,648),V(216,49))+zone(q,V(505,635),V(186,67))+zone(q,V(1504,815),V(330,159));
 return drift104(q)/V(1664,936)+water*((1-.78*saturate(pads))*ripple(u,.58,.0031)+V(.0014*sin(q.y*.039+T+u.x*17),.0016*sin(T*1.2+q.x*.024)));
}
void fire104(V d,float phase,float closed,inout C c){
 [branch]if(dot(d,d)<4900){
 float f=.66+.29*sin(T*2.7+phase)+.10*sin(T*4.2+phase);
 C amber=C(1,.64,.15);
 c+=amber*f*(.26*glow(d,22)+.47*glow(d,9));
 [unroll]for(int j=0;j<2;j++){
 V b=V(d.x*(j==0?1:-1),d.y+2);
 b=turn(b,lerp(.04+.43*sin(T*10+phase),.47,closed));
 float4 w=part(b*3.6+V(7,41),WING);
 c=lerp(c,w.rgb,w.a*.85);
 }
 float4 a=part(d*4+24,BEETLE);
 c=lerp(c,a.rgb,a.a);
 d.y-=2;
 c+=amber*f*(.92*glow(d,4.8)+.33*glow(d*V(.18,1),1.25));
 }}
void pool104(int i,V q,inout C c){
 float4 at=CUP_AT[i],on=CUP_ON[i];
 float t=T*(.17+i*.023)+i*2;
 V center=on.zw+V(51*sin(t),9*cos(t*1.6)+1.5*sin(T*2+i));
 V d=q-center;
 [branch]if(abs(d.x)<172&&abs(d.y)<60){
 float size=i==1?1:.65;
 V r=(d-V(0,14*size))*V(1,5.4)/size;
 float len=length(r);
 float wave=frac(len/46-T*.37+i*.33);
 float band=glow(V((wave-.45)*11,0),1);
 c+=C(.45,.64,.93)*band*.27*smoothstep(28,59,len)*smoothstep(157,63,len)*(.7+.3*sin(r.x*.12+T));
 c*=1-.38*glow(r,41);
 float a=.13*sin(t*1.5)+.047*sin(2*T+i);
 V b=d;b.y=28*size-b.y;b.x+=3*sin(q.y*.87+T*2);
 float4 f=part(turn(b,a)+on.zw-on.xy,at.xy,at.zw,DOWN);
 c=lerp(c,f.rgb,.26*f.a*smoothstep(13*size,18*size,d.y)*smoothstep(58,37,d.y));
 f=part(turn(d,a)+on.zw-on.xy,at.xy,at.zw,DOWN);
 c=lerp(c,f.rgb,f.a);
 }}
C life(V u,V p,C c){
 V q=u*V(1664,936);
 float t=T%60;
 V m=q-V(645,157);
 c+=C(.56,.72,1)*(.089+.025*sin(T*.46))*glow(m,220);
 [branch]if(q.y<345&&q.x<856)c+=C(.84,.9,1)*stars(p)*smoothstep(344,205,q.y)*smoothstep(84,125,length(m))*smoothstep(855,707,q.x);
 float fog=smoothstep(248,365,q.y)*smoothstep(562,421,q.y)*smoothstep(150,390,q.x);
 [branch]if(fog>0){PAINT(ink(0x91b6e1),.33*fog*mist(p*V(2.2,8)+V(T*.048,0)));}
 [branch]if(q.y>550){
 c+=C(.87,.94,1)*shore(q)*(.12+.61*glow(V(q.x-678,0),61))*glints(u,.59);
 [loop]for(int i=0;i<3;i++){
 pool104(i,q,c);
 float4 at=LILY_AT[i],on=LILY_ON[i];
 V d=q-on.zw;
 [branch]if(abs(d.x)<77&&abs(d.y)<87){
 d-=V(2*sin(T+i),1.6*sin(T*1.4+i));
 float4 f=part(turn(d,.065*wind(i,T))+on.zw-on.xy,at.xy,at.zw,DOWN);
 c=lerp(c,f.rgb,f.a);
 }
 }}
 int e=cell(q);
 [branch]if(ROSE_GO[e]<ROSE_GO[e+1]){
 V z=q+drift104(q);
 [loop]for(int n=ROSE_GO[e];n<ROSE_GO[e+1];n++){
 int j=ROSE_IN[n];float4 at=ROSE_AT[j],on=ROSE_ON[j];
 V d=z-on.xy;
 [branch]if(all(d>-16)&&all(d<at.zw+16)){
 float4 a=part(turn(z-on.zw,angle104(j,t))+on.zw-on.xy,at.xy,at.zw,DOWN);
 c=lerp(c,a.rgb*(1+.032*sin(j+T*1.3)),a.a);
 }}
 }
 [branch]if(q.y>80&&q.y<844){
 V pivot=ROSE_ON[0].zw;
 V tip=pivot+turn(V(122,378)-pivot,-angle104(0,t));
 tip-=5*smoothstep(310,461,tip.y)*V(wind(tip.x*.002+tip.y*.001,T)+.19*sin(tip.x*.061+T*1.6),.32*sin(T*1.41+tip.x*.026));
 V pos=lerp(V(1510,371),tip,smoothstep(0,20,t));
 pos+=V(37*sin(t*1.19),-137+55*cos(t*.81))*smoothstep(0,5,t)*smoothstep(20,15,t);
 pos=lerp(pos,V(910,718),smoothstep(27,41,t));
 pos+=V(30*sin(t),-156+41*sin(t*1.55))*smoothstep(27,31,t)*smoothstep(41,36,t);
 pos=lerp(pos,V(1510,371),smoothstep(42,60,t));
 pos+=V(48*sin(t),106+42*cos(t))*smoothstep(42,47,t)*smoothstep(60,55,t);
 fire104((q-pos)*.76,0,perch(t),c);
 fire104((q-V(870+124*sin(T*.31),448+63*cos(T*.49)+13*sin(T*1.33)))*1.25,3,0,c);
 fire104((q-V(1416+116*cos(T*.27),431+82*sin(T*.35)+15*sin(T*1.47)))*1.4,5,0,c);
 fire104((q-V(529+78*sin(T*.44),495+46*cos(T*.58)))*1.52,2,0,c);
 c+=C(1,.63,.17)*glow((q-V(pos.x,1444-pos.y))*V(.54,1),19)*smoothstep(633,718,pos.y)*(.34+.15*sin(T*2.7));
 V ring=(q-V(910,722))*V(1,5);
 c+=C(.73,.84,1)*.25*glow(V(length(ring)-max(0,t-41)*27,0),3)*smoothstep(41,41.5,t)*smoothstep(45,42,t);
 }
 [branch]if(u.y>.31)c+=C(1,.81,.4)*.72*sparks(p+3,4)*smoothstep(.31,.52,u.y);
 return c;
}
