// name: Summer Hill
// shelves: Nature, Calm
// day: Morning, Afternoon
// effort: 212
// colours: ffffff 0f3f86 e22617 2f9a5a
// night: no
// dial: 5
// clock: 0.180 0.160
// widgets: 0.16
// stamp: 25
#define FOCUS .66
float hill(V u){return smoothstep(0,.05,u.y-(.925-.425*u.x));}
static const float DOWN=448;
#define BLOOMS 19
static const float4 BLOOM_AT[19]={float4(572,936,78,52),float4(484,936,86,55),float4(845,936,88,43),float4(714,936,70,44),float4(986,936,75,36),float4(652,936,60,45),float4(1309,936,45,26),float4(1356,936,41,26),float4(1063,936,51,32),float4(1157,936,36,29),float4(1399,936,37,26),float4(1438,936,33,25),float4(1274,936,33,27),float4(1116,936,39,31),float4(786,936,57,44),float4(1473,936,33,25),float4(1195,936,41,29),float4(935,936,49,37),float4(1238,936,34,28)};
static const float4 BLOOM_ON[19]={float4(994,844,1033,869),float4(1326,808,1368,835),float4(1445,734,1487,756),float4(1479,775,1515,797),float4(1542,711,1579,729),float4(900,874,930,897),float4(696,837,717,850),float4(753,861,775,876),float4(433,900,458,917),float4(459,865,477,879),float4(497,843,515,857),float4(556,813,572,825),float4(587,801,603,816),float4(1050,878,1069,893),float4(1092,841,1120,864),float4(1145,860,1159,873),float4(1168,808,1189,822),float4(1208,883,1233,902),float4(1256,900,1272,914)};
static const int BLOOM_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,3,4,4,4,4,4,5,8,10,11,11,12,15,17,18,21,24,26,26,26,26,27,30,34,37,39,40,43,48,53,56,58,59,60};
static const int BLOOM_IN[60]={2,2,4,4,10,10,11,12,6,12,6,0,0,14,16,14,16,1,1,2,3,2,3,4,3,4,8,8,9,10,9,10,11,12,6,7,12,6,7,5,0,5,13,0,13,14,15,16,14,15,16,17,18,1,17,18,1,3,3,3};
#define DRESS V(0,936),V(286,446),DOWN
#define DRESS_ 0,936,286,446
#define SAIL V(288,936),V(96,138),DOWN
#define SAIL_ 288,936,96,138
#define BLUE V(386,936),V(96,124),DOWN
#define BLUE_ 386,936,96,124
/// The girl. Wind takes the ribbon, the hair and the dress; the further from her, the wider they swing.
void girl(V q,inout C c){
 V d=q-V(1190,320);[branch]if(d.x<-20||d.y<-20||d.x>330||d.y>450)return;
 float gust=.72+.28*wind(2,T*.8)+.18*sin(T*.37);
 V m=q-V(1240,748);m=turn(m,.010*sin(T*.7)+.006*wind(1,T));m.y*=1+.0035*sin(T*1.5);m+=V(1240,748);
 float nod=smoothstep(39,42,T%60)*(1-smoothstep(44,48,T%60));
 m=V(1265,440)+turn(m-V(1265,440),.078*nod*smoothstep(497,410,m.y));
 float r=smoothstep(1312,1452,m.x)*smoothstep(335,362,m.y)*smoothstep(500,440,m.y)*smoothstep(.0,1.,(m.x-1300)/60);
 float h=smoothstep(1276,1378,m.x)*smoothstep(398,440,m.y)*smoothstep(528,490,m.y);
 float s=smoothstep(1236,1450,m.x)*smoothstep(545,625,m.y),low=smoothstep(560,740,m.y);
 r*=1-.8*smoothstep(400,440,m.y)*smoothstep(1400,1360,m.x);
 V o=0;
 o.y+=r*gust*(15*sin(m.x*.047-T*5.2)+5*sin(m.x*.083-T*7.7+1));o.x+=r*4*sin(T*3.1);
 o+=(1-r)*h*gust*V(3.4*sin(m.y*.09-T*3.4),9*sin(m.x*.052-T*3.9+m.y*.02)+3*sin(m.x*.11-T*5.6));
 o+=s*gust*V(9*sin(m.y*.034-T*2.5),13*sin(m.x*.033-T*3.1+m.y*.012)+4*sin(m.x*.071-T*4.7));
 o.x+=low*3.4*sin(m.y*.03-T*1.9+m.x*.02);
 float4 f=part(m+o-V(1190,320),DRESS);
 // Folds catch the light as they run through the cloth
 float fold=sin(m.x*.033-T*3.1+m.y*.012+1.2);f.rgb*=1+.05*s*fold;
 c=lerp(c,f.rgb,f.a);
}
/// A sailing boat far out: it goes along and heels over a little
void sail(V q,V at,float size,float speed,float phase,inout C c){
 float way=frac(T*speed+phase),dir=speed<0?-1:1;V d=(q-V(lerp(-20,at.x,way),at.y))/size;
 [branch]if(abs(d.x)<17&&abs(d.y)<24){d=turn(d,.05*sin(T*1.1+phase*20)+.05);d.y+=.7*sin(T*1.6+phase*9);float4 f=part((V(-d.x*dir,d.y)+V(16,23))*3,SAIL);c=lerp(c,f.rgb,f.a*smoothstep(1,.93,way)*(.75+.25*size));}
}
V meadowWind(V u){
 V a=u*0;
 // Wind runs up the hill
 float g=hill(u);
 float near=smoothstep(.55,1,u.y);
 float t=T%60;
 float dip=5*smoothstep(22,22.6,t)*(1-smoothstep(32,32.5,t))-2.4*zone(V(t,0),V(32.65,0),V(.38,1));
 a.y-=dip/936*zone(u*V(1664,936),V(1033,869),V(55,64));
 a.x+=.0016*g*sin(u.x*145+u.y*39-T*3.5)*near;
 a.x+=.0016*zone(u,V(.125,.84),V(.19,.13))*wind(9,T);
 float bay=smoothstep(.561,.59,u.y)*smoothstep(.34,.29,u.x+.5*(u.y-.60))*smoothstep(.83,.76,u.y);
 a.y+=bay*.0018*sin(u.y*233+T*2.3+u.x*35);
 a.x+=g*(.0022+.0078*near)*wind(u.x*3-u.y*2,T*1.25)*(.65+.35*sin(u.x*26-T*2.1+u.y*17));
 a.y+=g*.0012*near*sin(u.x*30-T*2.2);
 return a;
}
V move(V u){
 V a=meadowWind(u);
 [branch]if(u.y>.7)return a;
 // Tree, clouds that swell
 a+=zone(u,V(.945,.350),V(.070,.150))*V(.0026*wind(4,T),.0014*wind(5,T))+zone(u,V(.680,.590),V(.060,.085))*V(.0014*wind(6,T),.0008*wind(6.6,T));
 float cloud=smoothstep(.47,.36,u.y)*smoothstep(.22,.40,u.x)*(1-smoothstep(.71,.73,u.x)*smoothstep(.30,.34,u.y));
 a+=cloud*.0190*V(N(u*V(5,7)+V(T*.075,T*.05))-.5,.8*(N(u*V(5,7)+V(T*.075,9+T*.05))-.5));
 // The clouds tower up and wander, the higher the faster; the far coast stays where it is
 float high=smoothstep(.44,.02,u.y)*(1-zone(u,V(1.0,.40),V(.16,.24)));
 a.x+=high*(-.075*sin(T*.028)-.010);a.y+=high*.012*sin(T*.028+1);
 a.x+=u.x+a.x>1?2*(1-u.x-a.x):0;
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 float sea=smoothstep(.572,.600,u.y)*smoothstep(.36,.30,u.x+.25*(u.y-.6))*cool(c);
 c+=C(1,1,.96)*.70*glints(u,.565)*sea*(.35+.65*glow(V((u.x-.05)*1.6,0),.12));
 [branch]if(u.y>.55&&u.y<.70&&u.x<.36){sail(q0,V(520,560),.36,.0042,.15,c);sail(q0,V(455,570),.40,-.0050,.7,c);sail(q0,V(330,628),1,.0088,.45,c);}
 // Bright bands of bent grass
 float g=hill(u)*smoothstep(.0,.12,c.g-c.b);
 float band=smoothstep(.45,.75,N(V(p.x*2.3-T*.55,p.y*3+p.x*1.2)+.22*sin(p.x*14+p.y*12)));
 c+=C(.36,.42,.12)*.30*g*band*(.5+c.g);
 // Shadows of clouds over the coast
 float coast=smoothstep(.45,.50,u.y)*(1-hill(u))*smoothstep(.32,.40,u.x);
 c*=1-.17*coast*smoothstep(.45,.70,N(V(p.x*2.6-T*.07,p.y*7)));
 PAINT(C(1,1,1),.85*birds(V(p.x+.30,p.y-.10),59)*smoothstep(.62,.55,u.x));
 girl(q0,c);
 float t=T%60;
 [branch]if(u.y>.72){
   V meadow=q0+meadowWind(u)*V(1664,936);
   LEAVESG(BLOOM,meadow,.104,.24,V(0,0))
 }
 [branch]if(t>1&&t<58&&abs(q0.x-1033)<(t<18?1200:t<37?320:820)){
 float rise=smoothstep(32,42,t),away=smoothstep(42,58,t);
 float rest=smoothstep(21,22,t)*(1-smoothstep(32,33,t));
 V land=V(1033,869);
 V pos=land-meadowWind(land/V(1664,936))*V(1664,936);
 pos=land-meadowWind(pos/V(1664,936))*V(1664,936)-V(0,4);
 float arrive=smoothstep(1,22,t);
 V mid=lerp(V(-93,747),pos,arrive)+sin(3.14159*arrive)*V(37*sin(T*1.23),-166+58*sin(T*.96));
 mid=lerp(mid,V(1110,417),rise)+sin(3.14159*rise)*V(-91+27*sin(T*1.64),29*cos(T*1.1));
 mid=lerp(mid,V(1750,110),away)+sin(3.14159*away)*V(36*cos(T*.89),-175+36*sin(T*1.14));
 mid.y-=42*zone(V(t,0),V(45.55,0),V(2.4,1))+44*smoothstep(17,20,t)*(1-smoothstep(20,22,t))+39*smoothstep(32,33.6,t)*(1-smoothstep(33.6,36,t));
 mid+=(1-rest)*V(10*sin(T*2.1),8*cos(T*2.49));
 V z=q0-mid;
 [branch]if(dot(z,z)<3600){
   float roll=1.17*(1-smoothstep(17,21,t))+.37*sin(T*1.83)*(1-rest)+.34*rest+.91*away;
   V d=turn(z,-roll);
   float flap=lerp(.64+.34*sin(17*T+2*sin(T*2.4)),.46+.17*sin(T*2.4),rest);
   float scale=.355-.18*away;
   float4 f=part(V(abs(d.x)/flap,d.y)/scale+V(3,77),BLUE);
   c*=1-.43*rest*glow((z-V(1,5))*V(.62,1.4),9);
   c=lerp(c,f.rgb*(.76+.24*flap),f.a);
   c=lerp(c,C(.08,.115,.19),smoothstep(2.05,.84,length(d*V(1,.16))*.35/scale));
 }
 }
 // Seeds that fly off
 PAINT(C(1,1,.95),.75*sparks(p*1.1+V(-T*.10,T*.02)+4,6)*smoothstep(.45,.62,u.y));
 PAINT(C(1,.99,.97),.95*petals(p*1.2+2,.7)*smoothstep(.40,.60,u.y+.2*u.x));
 return c;
}
