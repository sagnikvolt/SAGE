// name: Lavender Evening
// shelves: Nature, Calm
// day: Evening
// effort: 200
// colours: fff1e4 432a5c 7a3f86 e79a6c
// night: no
// dial: 5
// clock: 0.27 0.17
// widgets: 0.24
// stamp: 10
#define FOCUS .45
static const float DOWN=1472;
#define GRASSS 22
static const float4 GRASS_AT[22]={float4(290,1581,266,193),float4(1152,1310,227,241),float4(446,936,272,287),float4(720,936,322,287),float4(0,1581,288,241),float4(860,1310,290,245),float4(172,936,272,331),float4(547,2007,245,140),float4(558,1581,271,190),float4(1039,1581,279,187),float4(576,1310,282,246),float4(875,1824,262,159),float4(693,1824,180,168),float4(1320,1581,300,181),float4(1381,1310,195,221),float4(0,1310,308,269),float4(831,1581,206,189),float4(1044,936,188,284),float4(440,1824,251,177),float4(234,2157,201,110),float4(0,1824,253,181),float4(125,2007,272,143)};
static const float4 GRASS_ON[22]={float4(865,749,970,938),float4(-6,701,51,935),float4(426,602,534,769),float4(58,601,214,770),float4(252,601,374,747),float4(647,613,800,745),float4(581,611,687,791),float4(186,601,277,667),float4(550,752,649,933),float4(69,755,203,949),float4(280,696,414,896),float4(700,783,826,967),float4(970,774,1098,898),float4(501,601,617,682),float4(-6,601,44,703),float4(744,673,890,838),float4(922,690,1038,794),float4(-6,658,4,821),float4(416,765,526,954),float4(85,601,156,655),float4(813,636,924,719),float4(234,799,323,977)};
#define HEADS 22
static const float4 HEAD_AT[22]={float4(1291,2157,118,93),float4(1623,2007,37,79),float4(1423,936,137,247),float4(438,2272,43,68),float4(1531,2157,97,80),float4(1191,2157,98,94),float4(1373,2007,117,114),float4(1578,1310,75,137),float4(1139,1824,155,157),float4(0,2007,123,148),float4(255,1824,183,178),float4(1234,936,187,275),float4(310,1310,264,251),float4(900,2157,103,96),float4(483,2272,82,68),float4(1562,936,85,182),float4(1296,1824,149,152),float4(0,2272,92,77),float4(1622,1581,31,114),float4(902,2272,113,63),float4(399,2007,146,142),float4(159,2351,66,51)};
static const float4 HEAD_ON[22]={float4(98,668,102,745),float4(175,747,183,807),float4(15,511,40,752),float4(1033,789,1045,842),float4(905,758,912,841),float4(1027,826,1045,905),float4(836,814,853,906),float4(696,691,721,811),float4(511,765,527,904),float4(768,725,780,852),float4(417,704,429,878),float4(209,571,242,828),float4(298,591,317,822),float4(669,846,696,931),float4(628,874,648,932),float4(111,760,147,915),float4(298,790,314,932),float4(-6,777,-15,850),float4(194,828,203,942),float4(203,879,203,932),float4(545,800,536,947),float4(977,887,981,931)};
#define BUSHS 23
static const float4 BUSH_AT[23]={float4(1573,1824,72,116),float4(909,2007,132,125),float4(509,2157,132,102),float4(1169,2007,83,115),float4(760,2157,138,97),float4(227,2351,81,51),float4(1117,2157,72,95),float4(1254,2007,117,115),float4(1411,2157,118,92),float4(0,2157,109,113),float4(643,2157,115,98),float4(111,2157,121,112),float4(1043,2007,124,122),float4(794,2007,113,129),float4(1005,2157,110,96),float4(187,2272,99,76),float4(94,2272,91,77),float4(437,2157,70,105),float4(1492,2007,129,114),float4(1601,2351,37,29),float4(288,2272,62,76),float4(923,2351,57,40),float4(352,2272,84,74)};
static const float4 BUSH_ON[23]={float4(1598,638,1642,748),float4(1515,697,1578,806),float4(1480,688,1524,783),float4(1587,704,1643,801),float4(1378,732,1437,817),float4(1136,891,1192,978),float4(1598,828,1644,935),float4(1540,759,1595,866),float4(1506,644,1550,712),float4(1357,673,1387,763),float4(1413,632,1454,704),float4(1314,742,1373,859),float4(1460,739,1525,859),float4(1414,672,1472,777),float4(1383,787,1433,882),float4(1571,621,1619,688),float4(1307,716,1317,787),float4(1600,775,1648,869),float4(1541,647,1591,753),float4(1252,889,1261,947),float4(1531,809,1537,910),float4(1140,902,1139,979),float4(1370,650,1399,713)};
#define TREES 21
static const float4 TREE_AT[21]={float4(1233,2272,56,59),float4(364,2351,43,50),float4(41,2351,61,53),float4(1480,2272,72,56),float4(705,2272,63,67),float4(770,2272,65,64),float4(567,2272,73,68),float4(792,2351,48,42),float4(104,2351,53,52),float4(1291,2272,64,58),float4(642,2272,61,68),float4(720,2351,70,44),float4(1017,2272,66,63),float4(1630,2157,29,45),float4(1554,2272,46,54),float4(1357,2272,72,58),float4(982,2351,55,40),float4(1141,2351,55,39),float4(1602,2272,41,54),float4(0,2351,39,54),float4(837,2272,63,64)};
static const float4 TREE_ON[21]={float4(872,322,895,382),float4(815,300,826,342),float4(932,296,965,333),float4(836,270,872,320),float4(885,263,909,314),float4(925,313,955,366),float4(888,296,918,347),float4(891,358,916,405),float4(901,247,919,285),float4(823,327,849,377),float4(844,310,874,362),float4(845,356,877,404),float4(914,251,948,286),float4(968,310,986,352),float4(821,271,840,315),float4(893,326,929,377),float4(856,259,885,291),float4(921,357,950,395),float4(956,275,981,309),float4(873,286,892,339),float4(829,288,854,341)};
#define ROSES 21
static const float4 ROSE_AT[21]={float4(409,2351,67,50),float4(1039,2351,32,40),float4(1181,2272,50,61),float4(1348,2351,45,36),float4(478,2351,45,48),float4(842,2351,39,41),float4(1198,2351,52,38),float4(1484,2351,36,34),float4(678,2351,40,45),float4(525,2351,54,48),float4(310,2351,52,51),float4(1252,2351,58,38),float4(883,2351,38,41),float4(1312,2351,34,37),float4(581,2351,48,46),float4(1571,2351,28,30),float4(1431,2272,47,58),float4(1522,2351,47,31),float4(1395,2351,36,36),float4(1433,2351,49,36),float4(631,2351,45,46)};
static const float4 ROSE_ON[21]={float4(1177,300,1216,306),float4(1226,303,1246,307),float4(1305,353,1328,371),float4(1351,316,1383,315),float4(1283,306,1302,313),float4(1238,264,1251,265),float4(1157,304,1178,306),float4(1189,344,1215,351),float4(1308,330,1321,334),float4(1267,275,1298,281),float4(1326,325,1351,332),float4(1298,292,1334,297),float4(1328,374,1348,388),float4(1260,267,1275,264),float4(1241,286,1269,305),float4(1157,324,1167,329),float4(1211,266,1236,283),float4(1321,281,1340,275),float4(1343,351,1371,359),float4(1205,328,1230,325),float4(1337,302,1360,311)};
#define CYPS 2
static const float4 CYP_AT[2]={float4(0,936,91,372),float4(93,936,77,349)};
static const float4 CYP_ON[2]={float4(1425,0,1470,372),float4(1499,23,1535,372)};
static const int GRASS_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,3,7,12,16,20,25,29,33,36,38,39,39,39,39,39,39,44,50,57,62,67,74,80,86,93,98,102,104,104,104,104,104,110,117,126,134,141,150,158,165,173,180,185,188,188,188,188,188,193,198,205,212,217,225,232,238,246,253,258,261,261,261,261,261};
static const int GRASS_IN[261]={3,14,19,3,7,14,19,3,4,7,14,19,2,3,4,7,2,4,7,13,2,4,5,6,13,2,5,6,13,5,6,13,20,5,6,20,5,20,20,1,3,14,17,19,1,3,7,14,17,19,1,3,4,7,10,14,19,2,3,4,7,10,2,4,7,10,13,2,4,5,6,8,10,13,2,5,6,8,13,15,5,6,8,13,15,20,0,5,6,8,15,16,20,0,5,15,16,20,0,15,16,20,0,16,1,3,9,14,17,19,1,3,7,9,14,17,19,1,3,4,7,9,10,14,19,21,2,3,4,7,9,10,18,21,2,4,7,10,13,18,21,2,4,5,6,8,10,13,18,21,2,5,6,8,11,13,15,18,5,6,8,11,13,15,20,0,5,6,8,11,15,16,20,0,5,11,12,15,16,20,0,12,15,16,20,0,12,16,1,3,9,14,17,1,3,9,14,17,1,3,4,9,10,14,21,2,3,4,9,10,18,21,2,4,10,18,21,2,4,5,6,8,10,18,21,2,5,6,8,11,15,18,5,6,8,11,15,20,0,5,6,8,11,15,16,20,0,5,11,12,15,16,20,0,12,15,16,20,0,12,16};
static const int HEAD_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,3,5,7,9,11,12,12,12,12,12,12,12,12,12,12,12,14,18,22,25,28,30,32,34,35,35,35,35,35,35,35,35,39,46,53,57,63,67,72,76,79,83,85,86,86,86,86,86,88,94,101,106,112,117,123,128,131,136,139,140,140,140,140,140};
static const int HEAD_IN[140]={2,2,2,2,11,11,12,11,12,11,12,12,0,2,0,1,2,11,0,1,11,12,10,11,12,10,11,12,10,12,7,10,7,9,9,0,2,15,17,0,1,2,11,15,17,18,0,1,11,12,15,16,18,10,11,12,16,8,10,11,12,16,20,8,10,12,20,7,8,10,13,20,6,7,9,13,4,6,9,3,4,5,6,3,5,5,15,17,1,11,15,17,18,19,1,11,12,15,16,18,19,10,11,12,16,19,8,10,11,12,16,20,8,10,12,14,20,7,8,10,13,14,20,6,7,9,13,14,4,6,9,3,4,5,6,21,3,5,21,5};
static const int BUSH_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,5,9,9,9,9,9,9,9,9,9,9,9,9,9,13,22,34,42,42,42,42,42,42,42,42,42,42,42,42,42,46,56,70,81,81,81,81,81,81,81,81,81,81,81,83,86,88,92,99,106};
static const int BUSH_IN[106]={10,8,10,15,18,0,8,15,18,9,11,16,22,2,4,9,10,11,12,13,16,22,1,2,4,8,9,10,11,12,13,15,18,22,0,1,2,3,8,12,15,18,9,11,16,22,2,4,9,10,11,12,13,14,16,22,1,2,4,7,8,9,10,11,12,13,14,18,20,22,0,1,2,3,6,7,8,12,17,18,20,5,21,5,19,21,11,19,4,11,12,14,1,4,7,11,12,14,20,1,3,6,7,12,17,20};
static const int TREE_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,7,24,36,36,36,36,36,36,36,36,36,36,36,36,36,36,44,64,79,79,79,79,79,79,79,79,79,79,79,79,79,79,80,83,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86,86};
static const int TREE_IN[86]={1,3,9,10,14,16,20,0,1,2,3,4,5,6,8,9,10,12,14,15,16,18,19,20,0,2,4,5,6,8,12,13,15,16,18,19,1,3,9,10,11,14,16,20,0,1,2,3,4,5,6,7,8,9,10,11,12,14,15,16,17,18,19,20,0,2,4,5,6,7,8,11,12,13,15,16,17,18,19,11,7,11,17,7,11,17};
static const int ROSE_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,12,27,34,34,34,34,34,34,34,34,34,34,34,34,34,36,47,66,76,76,76,76,76,76,76,76,76,76,76,76,76,76,76,78,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80,80};
static const int ROSE_IN[80]={6,15,0,1,5,6,9,13,14,15,16,19,0,1,3,4,5,8,9,10,11,13,14,16,17,19,20,3,4,8,10,11,17,20,6,15,0,1,5,6,7,9,13,14,15,16,19,0,1,2,3,4,5,7,8,9,10,11,12,13,14,16,17,18,19,20,2,3,4,8,10,11,12,17,18,20,2,12,2,12};
#define BEE V(1085,2272),V(94,62),DOWN
#define BEE_ 1085,2272,94,62
#define WING V(1073,2351),V(66,40),DOWN
#define WING_ 1073,2351,66,40
#define HARE V(1447,1824),V(124,150),DOWN
#define HARE_ 1447,1824,124,150
/// Gusts run over the hill from the left: what stands further right is reached later
float gust(float x){float t=T-x*.0016;return pow(saturate(sin(t*.37)),5)+.7*pow(saturate(sin(t*.59+2)),7);}
/// Rounds of 64 seconds: the hare looks out of the lavender until a bee sits down on its nose.
float now(){return frac(T/64)*64;}
V move(V u){return u*0;}
static const V TIP[7]={V(122,522),V(362,588),V(512,630),V(588,706),V(742,712),V(866,748),V(992,772)};
/// How far the head `i` bends under a bee that sits on it, and where the bees are
/// How far bee `n` is back in the field with the hare: there it is small
float away(int n){float t=now();return n==0?smoothstep(19,22.4,t)*smoothstep(30.8,27.2,t):0;}
void beeAt(int n,out V at,out V go,out float fly){
 float t=now(),len=8.,s=(T+n*31)/len,k=floor(s),f=frac(s)*len,e=smoothstep(0,1,saturate(f/3.6));fly=step(f,3.6);
 int i=(int)(k*(n?5:3)+n*2)%7,j=(int)((k+1)*(n?5:3)+n*2)%7;V a=TIP[i],b=TIP[j];
 at=lerp(a,b,e)+fly*sin(3.1416*e)*V(30*sin(f*3.1+n),-70-22*sin(f*4.3+n*2))+V(3*sin(T*9+n*4),4*sin(T*11+n))*fly;go=b-a;
 // The first one pays the hare a visit
 [flatten]if(n==0&&t>19&&t<31){
  float in_=smoothstep(19,23,t),out_=smoothstep(26.6,30.8,t);V nose=V(861,610);
  at=lerp(lerp(at,nose,in_),at,out_)+V(9*sin(t*3.3),-11-6*sin(t*2.7))*(1-smoothstep(22.2,23.2,t)*smoothstep(26.9,26.6,t));fly=t>23.1&&t<26.6?0:1;go=V(t<25?1:-1,0);
 }
}
void bee(V q,int n,V at,V go,float fly,inout C c){
 float far=lerp(1,2.7,away(n));V d=(q-at)*far-V(0,fly>.5?0:-19);
 [branch]if(dot(d,d)>70*70)return;
 float dir=go.x<0?-1:1;d.x*=dir;d=turn(d,fly>.5?-.16+.08*sin(T*5+n):.06*sin(T*1.7+n));d*=1.28;
 if(fly<.5)c*=1-.25*glow((d-V(0,30))*V(1,2.4),34);
 float beat=fly>.5?sin(T*47+n*2):.12*sin(T*3+n)-.5;
 [unroll]for(int k=0;k<2;k++){V w=d-V(4,-18);w=turn(w,(k?.30:-.30)-.40*beat);w.x/=1.02;float4 f=part(w+V(33,38),WING);c=lerp(c,f.rgb*C(1.08,1.0,.95),f.a*(fly>.5?.42:.38));}
 float4 f=part(d+V(47,33),BEE);c=lerp(c,f.rgb*C(1.0,.93,.90),f.a);
}
void hare(V q,inout C c){
 [branch]if(q.x<800||q.x>980||q.y<510||q.y>720)return;
 float t=now(),up=.30*smoothstep(9,10.2,t)+.70*smoothstep(12.4,13.6,t)-.85*smoothstep(26.5,26.9,t)-.15*smoothstep(29,30,t);
 float sneeze=smoothstep(25.6,26.2,t)*smoothstep(26.8,26.5,t);
 V foot=V(886,742-88*up),d=q-foot;d=turn(d,.05*sin(T*.7)*(1-sneeze)+.16*sneeze*sin(T*23));
 // Ears turn after every sound, each for itself; the nose goes all the time
 float ear=smoothstep(-66,-104,d.y),flick=pow(saturate(sin(T*.83)),30)*sin(T*21);
 d.x-=ear*(d.x>4?6*flick+3*sin(T*.9):4*sin(T*.6+1)-5*pow(saturate(sin(T*.67+2)),30)*sin(T*19));
 d.y+=1.0*glow(d-V(-37,-58),9)*sin(T*13);
 float4 f=part((d+V(46,111))*V(1.32,1.32),HARE);
 // It blinks: its eye
 float lid=smoothstep(.10,.03,abs(frac(t/3.7)-.5)*3.7)+sneeze;f.rgb=lerp(f.rgb,ink(0x9a7466),saturate(lid)*smoothstep(1.1,.8,length((d-V(-5,-61))/V(5,4.6))));
 c=lerp(c,f.rgb*lerp(C(.86,.72,.86),C(1.03,.90,.86),smoothstep(-20,-80,d.y)),f.a*smoothstep(4,-5,q.y-644-9*N(V(q.x*.17,3))+7*N(V(q.x*.42,9))));
}
C life(V u,V p,C c){
 V q=u*V(1664,936),k=V(1.777,1);
 // The clouds go by, slowly; hill, tree and house stand
 float line_=lerp(318,300,saturate(q.x/800));line_=lerp(line_,195,smoothstep(690,830,q.x));line_=lerp(line_,60,smoothstep(930,1070,q.x));line_=lerp(line_,-70,smoothstep(1180,1330,q.x));
 float go=smoothstep(line_,line_-90,q.y);
 [branch]if(go>.01){
  float x=frac(T/22),z=frac(x+.5);V o=V(.050,-.006)*go,e=u+o*(x-.5),f=u+o*(z-.5);e=1-abs(1-abs(e));f=1-abs(1-abs(f));
  c=lerp(c,lerp(art(e),art(f),smoothstep(.1,.9,abs(2*x-1))),smoothstep(0,.25,go));
 }
 V s=(u-V(.258,.362))*k;
 c+=C(1,.58,.26)*(.16*glow(s,.09)+.10*glow(s,.30))*(1+.10*sin(T*.5));
 c+=C(1,.62,.40)*.10*beams(p,V(-.43,.36),2)*smoothstep(.30,.5,u.y);
 PAINT(ink(0x4d3560),.75*birds(V(p.x+.2,p.y+.03),71));
 // Somebody is at home: smoke, and a lamp behind the window
 [branch]if(q.x>1240&&q.x<1440&&q.y<140){V d=(q-V(1361,133))/936;d.x+=.35*d.y*d.y*8;PAINT(ink(0xf6e3ee),.60*steam(d*V(1,.95),1));}
 c+=C(1,.66,.28)*(.34*glow(q-V(1087,390),20)+.12*glow(q-V(1087,390),60))*flame(2,.5);
 // Wind over the rows: the light runs over the field with every gust
 float rows=smoothstep(455,520,q.y)*smoothstep(900,760,q.y);
 [branch]if(rows>0){float w=mist(V(q.x*.0050-T*.42,q.y*.016+q.x*.004));c*=1+rows*smoothstep(-.02,.10,c.b-c.g)*.30*(w-.46);}
 // Cypresses bend from the ground, tufts of the olive and the roses each move for themselves
 [branch]if(q.x>1400&&q.x<1600&&q.y<385)[unroll]for(int i=0;i<2;i++){
  float4 at=CYP_AT[i],on=CYP_ON[i];float h=saturate((372-q.y)/360);
  float4 f=part(q-on.xy-V(h*h*(5*wind(i*2.1,T*.9-h)+7*gust(1500)*sin(T*1.9-1.4*h+i)),0),at.xy,at.zw,DOWN);c=lerp(c,f.rgb,f.a);
 }
 float blow=gust(q.x);
 [branch]if(q.x>800&&q.x<1010&&q.y>210&&q.y<410)LEAVES(TREE,q,.075,.3+.8*blow,0)
 [branch]if(q.x>1130&&q.x<1420&&q.y>250&&q.y<450)LEAVES(ROSE,q,.21,.4+.9*blow,0)
 hare(q,c);
 [branch]if(q.y>500&&q.x<1240)[loop]for(int i=0;i<GRASSS;i++){
  float4 at=GRASS_AT[i],on=GRASS_ON[i];V m=q-on.xy;
  [branch]if(m.x>-16&&m.x<at.z+16&&m.y>-8&&m.y<at.w+8){
   V d=q-on.zw;float n=i*1.7,b=gust(on.z);d=turn(d,.045*wind(n,T*1.3)+.02*sin(T*2.3+n)+.075*b+.035*b*sin(T*4.1+n));
   float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.05*sin(T*1.1+n)),f.a);
  }
 }
 // The bushes beyond the path: spikes in small bunches, each from its own root
 [branch]if(q.x>1130&&q.y>600){int e=cell(q);[loop]for(int n_=BUSH_GO[e];n_<BUSH_GO[e+1];n_++){
  int i=BUSH_IN[n_];float4 at=BUSH_AT[i],on=BUSH_ON[i];V m=q-on.xy;
  [branch]if(m.x>-14&&m.x<at.z+14&&m.y>-12&&m.y<at.w+6){
   V d=q-on.zw;float n=i*2.1,b=gust(on.z);d=turn(d,.050*wind(n,T*1.2)+.022*sin(T*2.1+n)+.08*b+.035*b*sin(T*4+n));
   float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.05*sin(T*1.1+n)),f.a);
  }}}
 // The flowers in front: heavy heads on long stems, the nearest last
 [branch]if(q.y>380&&q.x<1240){V b0,b1,g0,g1;float f0,f1;beeAt(0,b0,g0,f0);beeAt(1,b1,g1,f1);
 [branch]if(q.y>490&&q.x<1190)[loop]for(int i=0;i<HEADS;i++){
  float4 at=HEAD_AT[i],on=HEAD_ON[i];V m=q-on.xy;
  [branch]if(m.x>-26&&m.x<at.z+26&&m.y>-22&&m.y<at.w+14){
   V d=q-on.zw;float n=i*2.3,l=saturate(length(d)/190),b=gust(on.z),sit=0;
   sit=(1-f0)*step(abs(b0.x-on.x-at.z*.8),at.z*.35)*step(abs(b0.y-on.y),26)+(1-f1)*step(abs(b1.x-on.x-at.z*.8),at.z*.35)*step(abs(b1.y-on.y),26);
   d=turn(d,.055*wind(n,T*1.05)*(.6+l)+.022*sin(T*1.9+n)+.12*b*(.5+l)+.05*b*sin(T*3.3-1.5*l+n)+.035*sit*(1+.4*sin(T*3)));
   float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.06*sin(T*1.2+n-2*l)),f.a);
  }
 }
 bee(q,0,b0,g0,f0,c);bee(q,1,b1,g1,f1,c);}
 // Pollen in the last sun, petals in a gust
 c+=C(1,.80,.52)*.55*sparks(p,7)*smoothstep(.40,.62,u.y);
 PAINT(ink(0xb98ae0),.60*petals(p*1.3,.75)*smoothstep(.50,.75,u.y));
 return c;
}
