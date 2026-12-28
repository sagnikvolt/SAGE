// name: Potion Kitchen
// shelves: Adventure, Calm
// day: Night, Evening
// effort: 135
// colours: 2b1a18 fbeeda 7fdca0 c98adf
// night: yes
// dial: 3
// clock: 0.165 0.165
// widgets: 0.155
// stamp: 10
#define FOCUS .62
static const float DOWN=708;
#define STALKS 8
static const float4 STALK_AT[8]={float4(724,936,125,255),float4(851,936,135,246),float4(988,936,134,231),float4(577,936,145,285),float4(0,936,277,576),float4(279,936,189,443),float4(470,936,105,399),float4(1124,936,201,201)};
static const float4 STALK_ON[8]={float4(723,74,784,91),float4(826,39,897,57),float4(936,2,1006,22),float4(1059,-6,1127,4),float4(-6,360,96,539),float4(1180,-6,1274,0),float4(1565,-6,1642,0),float4(1469,452,1581,608)};
#define PETALS 37
static const float4 PETAL_AT[37]={float4(0,1514,65,67),float4(67,1514,65,67),float4(134,1514,65,67),float4(201,1514,60,67),float4(1145,1514,54,64),float4(263,1514,65,67),float4(0,1583,60,61),float4(1027,1514,57,65),float4(493,1583,52,57),float4(189,1583,59,60),float4(308,1583,60,59),float4(435,1583,56,58),float4(1086,1514,57,65),float4(62,1583,61,61),float4(330,1514,62,67),float4(394,1514,65,67),float4(461,1514,65,67),float4(1332,1514,63,63),float4(1397,1514,58,63),float4(910,1514,55,66),float4(528,1514,60,67),float4(547,1583,53,56),float4(1615,936,44,64),float4(602,1583,52,56),float4(1614,1514,38,52),float4(125,1583,62,61),float4(590,1514,63,67),float4(250,1583,56,60),float4(1457,1514,60,62),float4(1201,1514,62,64),float4(655,1514,65,67),float4(370,1583,63,59),float4(722,1514,65,67),float4(967,1514,58,66),float4(1265,1514,65,64),float4(789,1514,65,67),float4(856,1514,52,67)};
static const float4 PETAL_ON[37]={float4(97,503,129,516),float4(30,518,62,531),float4(11,466,43,479),float4(117,572,149,585),float4(73,667,98,680),float4(103,642,135,655),float4(136,690,163,702),float4(187,711,217,723),float4(124,747,143,751),float4(159,762,185,775),float4(211,751,243,763),float4(209,834,237,844),float4(165,871,195,884),float4(194,489,226,496),float4(104,409,136,422),float4(49,446,81,459),float4(6,569,38,582),float4(1207,36,1237,49),float4(1264,70,1296,82),float4(1231,109,1256,122),float4(1243,212,1275,225),float4(1180,282,1200,284),float4(1165,353,1185,363),float4(1183,399,1215,408),float4(1160,414,1173,423),float4(1307,12,1339,21),float4(1596,6,1626,19),float4(1565,94,1590,104),float4(1576,223,1603,235),float4(1608,324,1637,334),float4(1551,586,1583,642),float4(1505,572,1535,628),float4(1528,527,1560,583),float4(1492,514,1517,569),float4(1500,454,1532,507),float4(1571,483,1603,539),float4(1618,501,1650,557)};
#define WINGS 1
static const float4 WING_AT[1]={float4(1521,936,92,82)};
static const float4 WING_ON[1]={float4(1377,358,1390,371)};
#define PERCHS 1
static const float4 PERCH_AT[1]={float4(1327,936,192,162)};
static const float4 PERCH_ON[1]={float4(1279,288,1345,433)};
#define EYESS 1
static const float4 EYES_AT[1]={float4(1519,1514,93,62)};
static const float4 EYES_ON[1]={float4(1288,311,1326,345)};
static const int STALK_GO[145]={0,0,0,0,0,0,0,1,3,6,9,11,13,14,15,16,17,17,17,17,17,17,17,18,20,23,26,28,30,31,32,33,34,34,34,34,34,34,34,35,37,40,43,45,47,48,49,50,51,52,53,54,54,54,54,55,56,57,57,57,58,59,60,61,62,63,64,65,65,65,65,65,65,65,65,65,66,67,69,71,73,74,75,76,76,76,76,76,76,76,76,76,76,76,77,78,79,80,81,82,82,82,82,82,82,82,82,82,82,82,83,84,85,86,87,88,88,88,88,88,88,88,88,88,88,88,88,88,88,89,90,91,91,91,91,91,91,91,91,91,91,91,91,91,91};
static const int STALK_IN[91]={0,0,1,0,1,2,1,2,3,2,3,3,5,5,5,6,6,0,0,1,0,1,2,1,2,3,2,3,3,5,5,5,6,6,0,0,1,0,1,2,1,2,3,2,3,3,5,5,5,6,6,4,4,4,0,0,0,5,5,5,6,6,4,4,4,5,5,5,7,6,7,6,7,4,4,4,7,7,7,4,4,4,7,7,7,4,4,4,4,4,4};
static const int PETAL_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,3,7,8,9,11,11,11,11,11,11,11,11,11,11,11,11,15,19,19,21,23,23,23,23,23,23,23,23,23,23,23,23,25,27,27,28,30,31,32,32,32,32,32,32,32,32,32,34,38,40,40,40,41,46,51,52,52,52,52,52,52,52,52,54,57,58,58,62,67,74,80,81,81,81,81,81,81,81,81,81,81,81,81,87,94,99,106,109,109,109,109,109,109,109,109,109,109,109,109,111,113,116,124,129,129,129,129,129,129,129,129,129,129,129,129,129,129,129,133,137,137,137,137,137,137,137,137,137,137,137,137,137,137};
static const int PETAL_IN[137]={17,18,19,17,18,19,25,25,27,26,27,17,18,19,20,17,18,19,20,27,28,27,28,20,21,20,21,28,28,29,14,14,22,24,21,22,23,24,21,23,29,0,1,2,14,15,0,1,13,14,15,13,22,24,22,23,24,23,32,33,34,35,32,33,34,35,36,0,1,2,3,5,15,16,0,1,3,5,13,15,13,30,31,32,33,34,35,30,31,32,33,34,35,36,3,4,5,8,16,3,4,5,6,7,8,10,6,7,10,30,31,30,31,4,5,8,4,5,6,7,8,9,10,11,6,7,9,10,11,9,10,11,12,9,10,11,12};
V move(V u){
 V q=u*V(1664,936);
 float wick=zone(q,V(1438,536),V(19,33))*smoothstep(560,524,q.y);
 V a=wick*V(3*sin(5*T+sin(8*T)),4*sin(6*T));
 float furnace=smoothstep(839,810,q.y)*smoothstep(746,785,q.y);
 float panes=0;
 [unroll]for(int i=0;i<4;i++){
   float x=i==0?780:i==1?826:i==2?894:944;
   panes+=smoothstep(i==0||i==3?17:21,10,abs(q.x-x));
 }
 a+=panes*furnace*V(4*sin(.08*q.y+4*T),11*sin(.137*q.x+5*T+sin(T*2.7)));
 float trees=smoothstep(1312,1338,q.x)*smoothstep(1624,1609,q.x)*smoothstep(313,278,q.y)*smoothstep(0,23,abs(q.x-1428))*smoothstep(4,24,abs(q.y-174+.103*(q.x-1428)))*smoothstep(186,151,length((q-V(1472,211))*V(1,.99)));
 a.x+=trees*2.4*sin(.032*q.y+T*.63);
 return a/V(1664,936);
}
V sway117(V q,int i){
 float y=q.y-STALK_ON[i].w;
 float w=saturate(abs(y)/(i==7?142:i==4?313:245));
 if(i==4)w=.38+.62*w;
 float ph=i*3.6+q.x*.026+y*.012;
 return w*V(3.9*sin(.92*T+i*.55+.45*sin(.41*T))+1.67*sin(ph+T*1.53),1.43*sin(ph+1.2*T));
}
C pearl117(V d,float r){
 V a=d/max(1,r);
 float k=length(a);
 float rim=smoothstep(1.05,.94,k)*smoothstep(.68,1,k);
 return C(.54,1,.81)*(.67*rim+.12*glow(a,.82))+C(1,.95,.7)*(.96*glow(a+V(.44,.55),.17)+.51*glow(a-V(.49,.56),.22)) + C(.59,.32,.83)*glow(a-V(-.61,.3),.27);
}
C life(V u,V p,C c){
 V q=u*V(1664,936);
 float t=60*frac(T/60);
 float f=flame(1,1),h=flame(4,1);
 V stove=q-V(864,814),candle=q-V(1438,541),pot=q-V(990,476);
 c*=1+(f-1)*(.77*glow(stove,161)+.5*glow(q-V(991,621),94))+(h-1)*.66*glow(candle,157);
 c+=C(1,.49,.12)*(.19*f*glow(stove,86)+.23*h*glow(candle,27));
 float boil=1+.17*sin(1.8*T)+.08*sin(4.17*T);
 c+=C(.29,1,.56)*boil*(.25*glow(pot,76)+.16*glow(pot*V(.32,1),12));
 [branch]if(q.y<487&&q.y>140&&abs(pot.x)<245){
   float y=-pot.y;
   float mist=0;
   [unroll]for(int j=0;j<3;j++){
     float s=y*.034-1.18*T+j*.9;
     float x=pot.x-(22+j*7)*sin(s*.7)*smoothstep(0,115,y)-y*.19-17*sin(s+j);
     float w=9+max(y,0)*.069+4*sin(s);
     mist+=exp2(-x*x/(w*w))*(.59+.39*sin(s*.83+j));
   }
   c+=C(.38,.88,.55)*.31*mist*smoothstep(-6,12,y)*smoothstep(293,87,y);
   [loop]for(int n=0;n<8;n++){
      float r=(.5+n)/8,b=frac(T*(.31+.23*frac(r*7.3))+n*.379);
      V d=pot-V(154*(r-.5)+2*b*sin(T*2+n),-b*b*(33+87*frac(7*r)));
      c+=pearl117(d,(4+5*frac(3*r))*smoothstep(0,.26,b))*(1-smoothstep(6,7,t)*smoothstep(15,12,t)*smoothstep(.26,.11,abs(r-.5)))*smoothstep(0,.16,b)*smoothstep(1,.86,b)*smoothstep(483,479,q.y);
   }
 }
 c+=C(.81,1,.47)*sparks(p+2,8)*zone(q,V(1011,363),V(184,158));
 int cell=int(q.x/104)+16*int(q.y/104);
 [loop]for(int k=STALK_GO[cell];k<STALK_GO[cell+1];k++){
   int i=STALK_IN[k];
   float4 a=STALK_AT[i];
   float4 l=part(q-STALK_ON[i].xy-sway117(q,i),a.xy,a.zw,DOWN);
   c=lerp(c,l.rgb,l.a);
 }
 [loop]for(int m=PETAL_GO[cell];m<PETAL_GO[cell+1];m++){
   int i=PETAL_IN[m];
   float4 a=PETAL_AT[i],b=PETAL_ON[i];
   V z=q-b.zw;
   V d=sway117(q,i<17?4:i<26?5:i<30?6:7);
   float4 l=part(q-b.xy-d+.035*sin(T*1.77+i*3.5)*V(-z.y,z.x),a.xy,a.zw,DOWN);
   c=lerp(c,l.rgb*(1+.052*sin(T*1.5+i)),l.a);
 }
 float wake=smoothstep(28.9,29.34,t)-smoothstep(39,43,t);
 float tilt=smoothstep(29.6,31,t)-smoothstep(34,36,t);
 float s=smoothstep(8,29,t);
 V center=V(987+274*s+21*sin(t*.92)*sin(3.14159*s),473-111*s-90*sin(3.14159*s)+13*sin(min(29,t)*1.55)*s);
 float burst=t-29;
 V d=q-center;
 float live=smoothstep(7,9,t)*smoothstep(.14,0,burst);
 c+=pearl117(d,(18+7*s+1.1*sin(T*3))*smoothstep(7,10,t)+max(0,burst)*85)*live*smoothstep(483,479,q.y);
 c+=C(.45,1,.65)*glow(d,51)*(.19*live+.49*exp2(-abs(burst)*6));
 [branch]if(burst>0&&burst<3&&dot(d,d)<40000){
   [loop]for(int j=0;j<13;j++){
     V v=turn(V(1,0),j*2.4);
     V a=d-v*(22+(28+j*6)*(1-exp(-burst*2)))-V(0,16*burst*burst);
     c+=C(.84,1,.52)*glow(a,2.4)*smoothstep(0,.11,burst)*smoothstep(2.4,.61,burst);
   }
 }
 [branch]if(q.x>1240&&q.x<1530&&q.y>255&&q.y<452){
    V d=q-V(1342,368);
    float head=smoothstep(427,366,q.y)*smoothstep(1451,1382,q.x);
    // Wakes twice a minute: once by itself, once when the bubble bursts. Looks, blinks, shakes its feathers, sleeps again
    float wake1=smoothstep(3.6,4.6,t)*smoothstep(12.4,11.4,t),wake2=smoothstep(29,29.14,t)*smoothstep(46.4,45.4,t);
    float shrug=smoothstep(7,7.5,t)*smoothstep(9.1,8.5,t)+smoothstep(37.2,37.7,t)*smoothstep(38.8,38.3,t)+.8*smoothstep(39.3,39.7,t)*smoothstep(41,40.3,t);
    V puff=V(1372,434);float shake=shrug*sin(T*34)*1.5*smoothstep(434,330,q.y);
    V q1=(q-puff)/(1+V(.075,.060)*shrug)+puff+V(shake,0);
    tilt-=.8*smoothstep(4.8,5.4,t)*smoothstep(7,6.4,t);
    V z=q1+head*(turn(d,.185*tilt-.045*wake)-d+V(4*tilt,9*wake+1.4*wake*sin(2*T)));
    z.x-=.034*(q.x-1358)*sin(2*T)*zone(q,V(1351,398),V(96,37));
    c*=1-.48*glow((q-V(1361,435))*V(.073,1),5);
    float4 a=part(z-PERCH_ON[0].xy,PERCH_AT[0].xy,PERCH_AT[0].zw,DOWN);
    float4 e=part(z-EYES_ON[0].xy,EYES_AT[0].xy,EYES_AT[0].zw,DOWN);
    // The lids come down over the eyes from above; heavy before it sleeps
    float open=wake1*(1-.62*smoothstep(9.6,10.6,t)*step(t,20))+wake2*(1-.60*smoothstep(43.4,44.8,t));
    static const float BLINK[7]={5.7,6.3,9.3,31.6,35.2,35.7,42.6};
    [unroll]for(int n=0;n<7;n++)open*=smoothstep(.04,.17,abs(t-BLINK[n]));
    float lid=354-29*open;c=lerp(c,lerp(a.rgb,e.rgb,e.a*smoothstep(lid-1.5,lid+1.5,z.y)*step(.02,open))*(1+.12*(h-1)),a.a);
    // The wing: lifted from the shoulder, shaken, folded again
    V w=turn(z-V(1390,371),shrug*(.21+.10*sin(T*15)))/V(1+.02*shrug,1+.06*shrug)+V(1390,371);
    float4 f=part(w-WING_ON[0].xy,WING_AT[0].xy,WING_AT[0].zw,DOWN);
    c=lerp(c,f.rgb*(1+.12*(h-1)+.10*shrug),f.a);
 }
 c+=C(1,.86,.90)*.55*gleam(p,70)*(zone(u,V(.92,.42),V(.057,.08))+zone(u,V(.80,.60),V(.075,.08))+zone(u,V(.22,.60),V(.13,.12)));
 return c;
}
