// name: Winter Cabin
// shelves: Nature, Calm
// day: Night, Evening
// effort: 136
// colours: 141f4a f3f4ff ffbf66 6fd8b4
// night: yes
// dial: 0
// clock: 0.185 0.170
// widgets: 0.17
// stamp: 14
#define FOCUS .66
static const float DOWN=336;
#define STALKS 25
static const float4 STALK_AT[25]={float4(811,1145,45,78),float4(1137,936,72,139),float4(64,1145,86,121),float4(921,1145,91,63),float4(210,1145,63,94),float4(1537,936,85,126),float4(0,1145,62,126),float4(1211,936,77,136),float4(1430,936,105,129),float4(652,1145,89,84),float4(367,1145,104,87),float4(1081,1145,79,56),float4(1162,1145,94,50),float4(858,1145,61,68),float4(743,1145,66,84),float4(1014,1145,65,61),float4(152,1145,56,111),float4(1290,936,56,132),float4(1348,936,80,131),float4(462,936,114,184),float4(129,936,119,197),float4(0,936,127,207),float4(885,936,122,146),float4(1009,936,126,143),float4(275,1145,90,91)};
static const float4 STALK_ON[25]={float4(-6,764,10,839),float4(22,703,35,837),float4(48,726,57,835),float4(67,779,83,833),float4(182,777,218,851),float4(229,744,250,865),float4(286,738,297,860),float4(302,726,315,857),float4(331,729,348,854),float4(368,768,376,851),float4(411,762,431,851),float4(488,792,505,850),float4(511,810,546,850),float4(635,828,663,879),float4(673,819,695,888),float4(698,843,718,890),float4(1249,814,1280,917),float4(1294,793,1312,916),float4(1329,784,1346,909),float4(1393,714,1413,895),float4(1432,697,1455,887),float4(1458,687,1472,883),float4(1488,740,1496,878),float4(1511,741,1544,867),float4(1566,779,1585,858)};
static const int STALK_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,5,9,13,14,14,14,14,14,14,14,14,14,17,22,26,30,35,40,46,51,55,59,61,61,61,61,62,65,70,76,81,85,90,95,101,106,110,114,116,116,116,116,117,120,125,131,136};
static const int STALK_IN[136]={1,2,1,2,5,5,6,7,8,5,6,7,8,8,19,20,21,19,20,21,22,23,20,21,22,23,0,1,2,3,1,2,3,4,5,4,5,6,7,8,5,6,7,8,9,10,8,9,10,11,12,10,11,12,13,12,13,14,15,14,15,16,16,17,18,17,18,19,20,21,19,20,21,22,23,24,20,21,22,23,24,0,1,2,3,1,2,3,4,5,4,5,6,7,8,5,6,7,8,9,10,8,9,10,11,12,10,11,12,13,12,13,14,15,14,15,16,16,17,18,17,18,19,20,21,19,20,21,22,23,24,20,21,22,23,24};
#define ADULT V(473,1145),V(177,84),DOWN
#define ADULT_ 473,1145,177,84
#define PINION V(742,936),V(141,163),DOWN
#define PINION_ 742,936,141,163
#define CHICK V(578,936),V(162,180),DOWN
#define CHICK_ 578,936,162,180
#define PLUME V(250,936),V(210,184),DOWN
#define PLUME_ 250,936,210,184
V move(V u){
 V q=u*V(1664,936);
 float sky=smoothstep(498,430,q.y)*smoothstep(250,530,q.x)*smoothstep(1550,1450,q.x);
 sky*=1-smoothstep(1400,1430,q.x)*smoothstep(158,201,q.y);
 sky*=1-smoothstep(881,962,q.x)*smoothstep(220,318,q.y);
 sky*=1-smoothstep(1000,1040,q.x)*smoothstep(180,236,q.y);
 V a=sky*V(21*sin(T*.24+u.y*8)+12*sin(T*.37+u.x*16),11*sin(T*.28+u.x*9));
 float fir=zone(q,V(1578,186),V(113,402))+zone(q,V(1442,290),V(60,106))+zone(q,V(1064,342),V(55,155))+zone(q,V(965,443),V(63,156))+zone(q,V(867,527),V(51,100));
 fir+=zone(q,V(1006,611),V(61,64))+zone(q,V(1370,652),V(62,38))+zone(q,V(1600,613),V(97,94));
 fir+=smoothstep(540,631,q.y)*smoothstep(730,656,q.y)*smoothstep(940,730,q.x);
 a.x+=fir*(3.8*wind(u.x*4,T*.73)+.85*sin(q.y*.082+T*1.45));
 a.y+=fir*.95*sin(q.x*.072+T*1.3);
 return a/V(1664,936);
}
void feather(V d,float beat,float side,inout C c){
 float h=beat+.12*side;
 d.x+=side*18;
 d.x-=.07*abs(d.y);
 d.y/=(h<0?-1:1)*max(.035,abs(h));
 float4 f=part(d+V(19,146),PINION);
 c=lerp(c,f.rgb*C(.72,.79,.98)*(.86+.13*side+.12*beat),f.a);
}
C life(V u,V p,C c){
 V q=u*V(1664,936);
 float t=T%60;
 [branch]if(q.y<505){
 float curtain=smoothstep(495,420,q.y)*smoothstep(300,520,q.x)*smoothstep(1520,1410,q.x)*smoothstep(.04,.20,max(c.g-c.r,.8*(c.r-c.g))+.32*(light(c)-.30));
 float slant=p.x+.32*p.y;
 float ray=N(V(slant*32+T*.30,T*.13));
 curtain*=1-smoothstep(905,1020,q.x)*smoothstep(175,240,q.y);
 C night=lerp(C(.078,.12,.29),C(.26,.32,.52),smoothstep(0,470,q.y));
 c+=max(c-night,0)*curtain*(.92*(ray-.46)+.2*sin(T*.37+p.x*3));
 c+=C(.84,.93,1)*.8*stars(p)*smoothstep(484,405,q.y)*smoothstep(930,695,q.x);
 }
 [branch]if(q.x>1210&&q.x<1500&&q.y<308){
 float lift=saturate((306-q.y)/165);
 V d=q-V(1260,122);
 d.x+=lift*(17*sin(q.y*.053+T*1.6)+19*sin(T*.65));
 d.y+=lift*10*sin(T*1.24+q.y*.048);
 float4 f=part(d,PLUME);
 c=lerp(c,f.rgb,f.a*(.84+.23*sin(q.y*.113+T*2.8))*smoothstep(121,176,d.y+122)*smoothstep(210,178,d.x));
 }
 [branch]if(q.y>345&&q.x>780){
 C amber=C(1,.58,.20);
 c+=amber*(.17*glow(q-V(1268,573),64)*flame(1,.85)+.18*glow(q-V(1203,440),31)*flame(2,.7)+.15*glow(q-V(1468,582),39)*flame(3,.7)+.34*glow(q-V(1188,562),21)*flame(4,.83));
 c+=amber*.097*glow((q-V(1111,695))*V(.36,1),53)*flame(4,.78);
 }
 // The parent banks low over the valley before climbing out.
 [branch]if(t>6&&t<40){
 float s=(t-6)/34;
 V at=V(1890-2130*s,246+347*sin(3.141593*s*s)+27*sin(10*s));
 float stroke=sin(T*7.6+sin(T*1.9));
 float flap=lerp(.34,.12+.84*stroke,smoothstep(-.6,.33,sin(T*.92)));
 at.y+=5*flap;
 float sz=.39+.39*sin(3.14159*s);
 V d=turn((q-at)/sz,.31*cos(3.14159*s*s)*s+.09*cos(10*s));
 [branch]if(dot(d,d)<52000){
 feather(d,flap,-1,c);
 float4 f=part(d+V(73,42),ADULT);
 c=lerp(c,f.rgb*C(.78,.82,.99),f.a);
 feather(d,flap,1,c);
 }
 c*=1-.19*glow((q-V(at.x,746))*V(.48,1),38)*smoothstep(445,595,at.y);
 }
 [branch]if(q.y>660){
 c+=C(.39,.67,.88)*.05*smoothstep(660,790,q.y)*(.55+.45*sin(p.x*6-T*.37));
 V z=q-V(538,849);
 [branch]if(abs(z.x)<112){
 float peek=smoothstep(20,24,t)*(1-smoothstep(37,43,t));
 float tilt=.24*smoothstep(25,29,t)-.43*smoothstep(30,34,t)+.19*smoothstep(37,41,t);
 float edge=smoothstep(3,-3,z.y-.18*z.x+1.8*sin(z.x*.18));
 V d=z+V(0,29+13*peek+2*sin(T*1.87));
 d.y-=peek*9*smoothstep(18,47,d.y);
 d=turn(d,tilt*smoothstep(24,-12,d.y));
 float4 f=part(d/.67+V(81,90),CHICK);
 c*=1-.32*glow((z-V(0,1))*V(.36,1),16);
 c=lerp(c,f.rgb*C(.76,.8,.97)*(.84+.16*edge),f.a*edge);
 }
 LEAVESG(STALK,q,.044,.12,V(0,0))
 }
 PAINT(C(.95,.97,1),.56*snow(p*1.15+2));
 return c;
}
