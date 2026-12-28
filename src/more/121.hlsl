// name: Umbrella Street
// shelves: City lights
// day: Evening, Night
// effort: 215
// colours: 22304a fff1dc f4a63f d8404a
// night: yes
// dial: 3
// clock: 0.165 0.135
// widgets: 0.15
// stamp: 15
#define FOCUS .55
static const float DOWN=856;
#define TUFTS 26
static const float4 TUFT_AT[26]={float4(162,1344,143,167),float4(824,1528,173,98),float4(1498,1344,163,127),float4(464,1344,133,154),float4(1150,1528,102,91),float4(1090,1344,89,131),float4(0,1658,82,79),float4(307,1344,155,159),float4(1325,1344,171,129),float4(365,1658,100,63),float4(583,1528,85,103),float4(940,1344,148,137),float4(670,1528,152,100),float4(0,1344,160,182),float4(1181,1344,142,131),float4(823,1344,115,141),float4(1017,1739,45,39),float4(1254,1528,76,91),float4(1446,1528,97,84),float4(0,1528,186,128),float4(599,1344,120,150),float4(188,1528,77,114),float4(84,1658,121,76),float4(999,1528,149,96),float4(1332,1528,112,91),float4(1545,1528,92,84)};
static const float4 TUFT_ON[26]={float4(748,-6,823,56),float4(657,-6,736,-6),float4(655,196,729,239),float4(901,-6,958,18),float4(1280,-6,1323,-18),float4(973,38,1048,66),float4(975,-6,1038,-8),float4(655,33,720,80),float4(774,-6,867,-15),float4(582,238,610,263),float4(1156,55,1179,74),float4(540,45,601,99),float4(895,83,964,142),float4(683,69,779,140),float4(604,-6,667,26),float4(730,172,817,217),float4(500,-6,523,-10),float4(1175,-6,1207,-4),float4(1170,74,1251,111),float4(813,45,908,83),float4(625,126,659,182),float4(1315,44,1380,111),float4(564,-6,600,-20),float4(791,107,871,143),float4(690,247,772,302),float4(649,254,686,296)};
#define LEAFS 27
static const float4 LEAF_AT[27]={float4(1436,1658,50,51),float4(585,1739,43,42),float4(1064,1739,42,39),float4(1542,1739,35,27),float4(1361,1739,31,33),float4(1639,1528,23,24),float4(764,1739,40,41),float4(1394,1739,30,33),float4(1181,1658,59,53),float4(414,1739,44,45),float4(766,1658,53,57),float4(28,1739,56,50),float4(517,1658,69,62),float4(1426,1739,31,33),float4(1502,1739,38,31),float4(630,1739,43,42),float4(1108,1739,48,39),float4(1459,1739,41,32),float4(821,1658,57,57),float4(1488,1658,48,51),float4(1158,1739,58,39),float4(917,1739,53,40),float4(806,1739,45,41),float4(460,1739,45,44),float4(1538,1658,49,51),float4(207,1658,60,76),float4(1071,1658,57,54)};
static const float4 LEAF_ON[27]={float4(429,36,454,46),float4(464,22,488,28),float4(515,54,534,59),float4(525,28,542,28),float4(529,194,543,200),float4(488,149,500,153),float4(512,111,530,117),float4(549,138,565,141),float4(558,65,585,74),float4(603,108,625,114),float4(626,4,648,11),float4(662,8,692,15),float4(705,95,745,105),float4(702,138,715,142),float4(756,131,775,137),float4(701,161,725,170),float4(758,-6,780,2),float4(797,-6,822,-1),float4(779,29,812,41),float4(893,18,917,26),float4(914,-6,945,-2),float4(951,65,980,72),float4(966,12,985,18),float4(940,99,965,106),float4(1005,23,1028,32),float4(1043,-2,1070,9),float4(1307,5,1335,9)};
#define BLOOMS 28
static const float4 BLOOM_AT[28]={float4(337,1739,47,47),float4(675,1739,42,42),float4(1589,1658,56,51),float4(308,1658,55,68),float4(467,1658,48,63),float4(86,1739,46,50),float4(1130,1658,49,54),float4(931,1658,65,55),float4(134,1739,59,50),float4(998,1658,71,55),float4(195,1739,64,49),float4(1242,1658,61,53),float4(880,1658,49,56),float4(1279,1739,34,35),float4(539,1739,44,43),float4(703,1658,61,59),float4(261,1739,74,48),float4(1305,1658,72,53),float4(0,1739,26,51),float4(1379,1658,55,52),float4(853,1739,62,41),float4(588,1658,50,62),float4(972,1739,43,40),float4(507,1739,30,44),float4(386,1739,26,46),float4(1315,1739,44,34),float4(719,1739,43,42),float4(1218,1739,59,39)};
static const float4 BLOOM_ON[28]={float4(1397,172,1415,209),float4(1579,452,1596,498),float4(1192,229,1219,274),float4(1473,440,1502,490),float4(1390,451,1411,499),float4(1624,457,1654,496),float4(1221,230,1251,272),float4(1195,433,1223,479),float4(1603,405,1625,440),float4(1416,425,1449,470),float4(1606,478,1637,521),float4(1444,142,1478,186),float4(1419,459,1444,514),float4(1240,459,1259,493),float4(1393,436,1412,470),float4(1609,419,1639,466),float4(1446,428,1487,461),float4(1404,143,1433,185),float4(1644,409,1661,446),float4(1439,452,1473,502),float4(1418,178,1461,214),float4(1599,450,1624,491),float4(1584,431,1607,464),float4(1474,172,1490,214),float4(1189,446,1195,486),float4(1198,464,1216,507),float4(1226,433,1252,465),float4(1416,420,1436,444)};
static const int TUFT_GO[145]={0,0,0,0,0,2,7,15,24,33,40,45,48,53,55,55,55,55,55,55,55,56,59,68,79,90,96,100,103,108,110,110,110,110,110,110,110,110,113,121,129,135,137,138,138,138,138,138,138,138,138,138,138,138,140,145,149,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151,151};
static const int TUFT_IN[151]={11,16,11,14,16,20,22,0,1,7,11,13,14,20,22,0,1,7,8,13,14,19,20,23,0,1,3,7,8,12,13,19,23,3,5,6,8,12,19,23,3,5,6,10,12,10,17,18,4,10,17,18,21,4,21,11,11,14,20,0,1,2,7,11,13,14,15,20,0,1,2,7,8,13,14,15,19,20,23,0,1,2,3,7,8,12,13,15,19,23,3,5,8,12,19,23,3,5,10,12,10,17,18,4,10,17,18,21,4,21,9,20,25,2,7,9,13,15,20,24,25,2,7,13,15,20,23,24,25,2,7,12,13,15,23,12,23,12,9,25,2,9,15,24,25,2,15,24,25,2,15};
static const int LEAF_GO[145]={0,0,0,0,1,6,13,18,23,29,36,38,38,39,40,40,40,40,40,40,41,46,53,58,63,66,68,68,68,68,68,68,68,68,68,68,68,69,70,71,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72,72};
static const int LEAF_IN[72]={0,0,1,2,3,6,1,2,3,6,8,9,10,8,9,10,11,12,11,12,16,17,18,17,18,19,20,21,23,19,20,21,22,23,24,25,24,25,26,26,0,0,2,4,5,6,2,4,5,6,7,8,9,8,9,12,13,15,12,13,14,15,18,18,21,23,21,23,4,4,15,15};
static const int BLOOM_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,4,9,14,14,14,14,14,14,14,14,14,14,14,14,14,16,18,23,28,28,28,28,28,28,28,28,28,28,28,28,28,30,32,37,43,47,47,47,47,47,47,47,47,47,47,47,47,52,56,64,74,82,82,82,82,82,82,82,82,82,82,82,82,83,84,88,92,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95,95};
static const int BLOOM_IN[95]={2,6,2,6,0,11,17,20,23,0,11,17,20,23,2,6,2,6,0,11,17,20,23,0,11,17,20,23,7,26,7,26,3,9,14,16,27,3,9,14,16,22,27,8,15,18,22,7,13,24,25,26,7,13,25,26,3,4,9,12,14,16,19,27,1,3,4,9,12,14,16,19,22,27,1,5,8,10,15,18,21,22,25,25,3,4,12,19,3,4,12,19,5,10,21};
#define DOG V(721,1344),V(100,150),DOWN
#define DOG_ 721,1344,100,150
#define LEG V(269,1658),V(37,74),DOWN
#define LEG_ 269,1658,37,74
#define TAIL V(640,1658),V(61,60),DOWN
#define TAIL_ 640,1658,61,60
#define BOAT V(267,1528),V(314,104),DOWN
#define BOAT_ 267,1528,314,104
/// People walk away under their umbrellas. `d` from the feet, in points of the one in the painting; `step_` counts two steps.
float4 walker(V d,float s,float step_,int i){
 V q=d;float a=step_*TAU,up=abs(cos(a));
 q.y+=4.5*up-2;q.x-=3.2*sin(a);                                    // she rises over the leg she stands on and leans to it
 float legs=smoothstep(-108,-84,q.y),hem=smoothstep(-240,-100,q.y)*(1-legs);
 float lift=max(0,(q.x<2?1.:-1.)*sin(a+.6));
 q.y=lerp(q.y,-92+(q.y+92)/(1-.30*lift),legs);q.x-=legs*2.2*(q.x<2?-1.:1.)*lift;
 q.x-=hem*(6*sin(a-.9)+4*sin(T*1.7+i));                            // the coat follows
 float top=smoothstep(-270,-300,q.y);q=lerp(q,turn(q-V(0,-300),.045*sin(T*.8+i*2)+.02*sin(a))+V(0,-300),top);
 q+=V(126,394);
 float4 f=s>.55?part(q,V(0,936),V(252,402),DOWN):s>.26?part(q*.5,V(262,936),V(126,201),DOWN):part(q*.25,V(396,936),V(63,100),DOWN);
 // Each has an umbrella and a coat of its own
 C k=f.rgb;float red=smoothstep(.02,.12,k.r-max(k.g,k.b));
 C other=i==1?k.gbr*C(.9,1,1)+C(0,.12,0)*k.r:i==2?C(k.r,k.r*.66+k.g*.3,k.b*.6):i==3?C(k.r*.60,k.g+.10*k.r,k.r*.78):i==4?C(k.g+.10*k.r,k.r*.62,k.r*.60):k;
 f.rgb=lerp(k,other,red);
 return f;
}
/// The little dog in its red coat: `d` from its paws, in points of the walker beside it
float4 dog(V d,float st){
 float a=st*TAU*2,up=abs(cos(a));V q=d;float4 f=0;
 // Four quick legs, the far pair darker and higher up
 [unroll]for(int k=0;k<4;k++){
  float s=k%2?1:-1,w=a+(k<2?0:3.1416)*1+(s>0?3.1416:0),lift=max(0,sin(w));V e=d-V(s*(k<2?13:20),k<2?-7:0);
  e.y+=11*lift;e=turn(e-V(0,-56),.10*cos(w)*s)+V(0,-56);e.y=-56+(e.y+56)*(1+.16*lift);
  float4 g=part(e*V(1.22,1.10)+V(18,75),LEG);g.rgb*=k<2?.62:.92;f=lerp(f,float4(g.rgb,1),g.a);
 }
 q.y+=3.4*up;q.x-=1.8*sin(a*.5);
 // The body rolls from side to side, its ears and coat after it
 V b=turn(q-V(0,-30),.045*sin(a*.5));b.x-=smoothstep(-45,-16,b.y+20)*2.4*sin(a*.5-1);b.x+=smoothstep(-70,-95,b.y)*1.6*sin(a*.5-.6)*sign(b.x)*smoothstep(12,34,abs(b.x));
 float4 g=part(b*1.25+V(51,180),DOG);f=lerp(f,float4(g.rgb,1),g.a);
 V t=turn(q-V(2,-50),.42*sin(T*13)*(.7+.3*sin(T*.8))+.25);g=part(t*1.25+V(36,54),TAIL);f=lerp(f,float4(g.rgb,1),g.a);
 return f;
}
/// A lit boat comes out from under the bridge, and goes by on the left
void boat(V q,inout C c){
 float t=frac(T/75+.12)*75/52;[branch]if(t>1||q.x>560||q.y<330||q.y>620)return;
 float s=1/lerp(4.4,.86,t);V at=V(660-850*s,442+106*s);float seen=smoothstep(0,.05,t);
 V d=(q-at)/s;d.x=-d.x;d.y+=1.6*sin(T*1.1);d=turn(d,.010*sin(T*.8));
 float haze=.42*smoothstep(1.0,.25,s);C air=ink(0x7f97b8);
 [branch]if(d.y>-4&&abs(d.x)<170){
  // Its lights on the water, broken by the waves
  V m=V(d.x+(4+d.y*.10)*sin(d.y*.30-T*1.6)+6*(N(V(q.x*.06,q.y*.35+T*.5))-.5),-d.y*.86);
  float4 r=part(m+V(152,98),BOAT);c=lerp(c,r.rgb*C(.62,.72,.92),r.a*.55*smoothstep(110,10,d.y)*seen);
 }
 // Smoke from its funnel stays behind
 {V z=(d-V(2,-92))/100;z=V(-z.x,z.y);float y=-z.y,x=z.x-.9*pow(max(y,0),.7)-.05*sin(y*9-T*1.3);
  [branch]if(y>0&&y<1.1)PAINT(ink(0xc9d3e4),.42*seen*exp(-pow(abs(x)/(.035+.26*y),2))*smoothstep(0,.05,y)*smoothstep(1.1,.2,y)*(.45+.55*N(V(x*7,y*6+T*.8))));}
 float4 f=part(d+V(152,98),BOAT);float lit=smoothstep(.12,.40,f.r-f.b)*smoothstep(.35,.6,f.g);
 f.rgb*=1+lit*(.16*sin(T*7+floor(d.x/21)*2.1)*sin(T*3.1+floor(d.x/21))+.12);
 c=lerp(c,lerp(f.rgb,air,haze),f.a*seen*step(d.y,3));
 // Foam where the bow cuts the water, and the wake
 float w=exp(-pow((d.y-1)/3.,2))*smoothstep(150,140,abs(d.x));c+=C(.7,.78,.9)*.34*w*seen*smoothstep(.35,.8,N(V(d.x*.10+T*2.4,T*1.4)));
 float x=-d.x-130;[branch]if(x>0&&x<260)c+=C(.6,.7,.85)*.22*seen*smoothstep(260,0,x)*exp(-pow((d.y-2-.02*x)/(4+.03*x),2))*smoothstep(.45,.8,N(V(d.x*.07,d.y*.4+T)));
}
/// A street lamp: a steady light that now and then stutters. 1 = full.
float lamp(float n){float t=T*.23+n*3.7,k=floor(t),f=frac(t);float bad=step(.62,rnd(V(k,n)))*smoothstep(.0,.04,f)*smoothstep(.34,.26,f);
 return 1+.05*sin(T*5.3+n*4)*sin(T*2.1+n)-bad*(.20+.17*sin(T*31+n)*sin(T*17.3));}
float drops(V u){
 float a=0;
 [unroll]for(int k=0;k<2;k++){
  V q=u*V(15,30)+k*V(.5,.37);float r=rnd(floor(q)+k*9),s=T*(.55+.35*r)+r*7,t=frac(s);
  V f=frac(q)-.5-.2*V(sin(r*40+floor(s)*2.4),cos(r*51));
  a+=smoothstep(.030,.0,abs(length(f*V(1,1.15))-.26*t))*(1-t)*step(.35,r);
 }
 return a;
}
V move(V u){
 V a=u*0;
 [branch]if(u.x<.36&&u.y<.62&&u.y>.46)a+=ripple(u,.47,.0016)*smoothstep(.36,.28,u.x)*smoothstep(.62,.55,u.y);
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 V k=V(1.777,1);
 float wet=smoothstep(.60,.70,u.y)*smoothstep(.20,.32,u.x+.25*(u.y-.6))*smoothstep(1.10,.95,u.x+.4*(.75-u.y));
 // The river runs everywhere, not only under the lights
 [branch]if(q0.x<640&&q0.y>462&&q0.y<760){float river=smoothstep(462,482,q0.y)*smoothstep(760,700,q0.y)*smoothstep(.02,.10,c.b-c.r);c*=1+river*(.44*(N(V(q0.x*.026+T*.25,(q0.y-440)*(.32-.0012*(q0.y-440))-T*.9))-.5));}
 boat(q0,c);
 // Farthest first
 float figure=0;int first=0;{float m=0;for(int k=0;k<5;k++){float z=frac(T/60+k*.2);if(z>m){m=z;first=k;}}}
 [loop]for(int j=0;j<5;j++){
  int i=(first+5-j)%5;i=(first+j*4)%5;
  // Someone comes up from the lower edge at a walk: the tip of the umbrella, the head, the coat, and after ten seconds the boots.
  // From there the same pace leads away down the street; `x` counts the seconds from that moment
  float t=frac(T/60+i*.2),x=t*60-9.8,z=.80+.15*1.2*log(1+exp(min(x,60)/1.2)),s=1/z,below=67.3*1.2*log(1+exp(min(-x,60)/1.2));V d=(q0-V(0,below)-V(718+(i==1?60.:i==3?-70.:i==4?330.:225.)*s,425+287*s))/s;
  [branch]if(i==0&&d.x>10&&d.x<240&&d.y>-190&&d.y<160){
   float st=T*.80,haze=smoothstep(.35,.10,s),seen=smoothstep(1,.93,t);V e=d-V(162+5*sin(T*.7),0);
   c*=1-.35*glow(e*V(1,3.4),40)*seen;
   [branch]if(d.y>0){float4 r=dog(V(e.x+(2+d.y*.03)*sin(d.y*.2+T*1.1),-e.y*1.12),st);c=lerp(c,r.rgb*C(.66,.66,.80)+c*.2,r.a*.55*smoothstep(130,20,d.y)*seen);}
   // The lead hangs from the hand to the collar
   {V a=V(34,-168),b=V(162+5*sin(T*.7),-96);float k=saturate((d.x-a.x)/(b.x-a.x)),y=lerp(a.y,b.y,k)+(26+5*sin(T*2.2))*4*k*(1-k)*.55;c=lerp(c,ink(0x54202a),smoothstep(2.3,1.1,abs(d.y-y)*.8)*step(a.x,d.x)*step(d.x,b.x)*seen*(1-.5*haze));}
   float4 f=dog(e,st);c=lerp(c,lerp(f.rgb*C(.98,.93,.92),C(.62,.52,.50),.5*haze),f.a*seen);figure=max(figure,f.a);
  }
  // Wide only where the umbrella is, or its mirror image: nothing is worked out for the empty air beside coat and boots
  [branch]if(d.y>-402&&d.y<300&&abs(d.x)<(d.y<-225||d.y>195?136.:76.)){
   float st=T*.80+i*.31,haze=smoothstep(.35,.10,s),seen=smoothstep(1,.93,t);
   c*=1-.42*glow(d*V(1,3.6),62)*seen;
   [branch]if(d.y>0){
    // The mirror image on the wet stones, torn by joints and drops
    V m=V(d.x+(3+d.y*.03)*sin(d.y*.16+T*1.1)+5*(N(V(q0.x*.05,q0.y*.12))-.5),-d.y*1.12);
    float4 r=walker(m,s,st,i);c=lerp(c,r.rgb*C(.70,.68,.80)+c*.22,r.a*.68*smoothstep(330,60,d.y)*step(0,d.y)*seen);figure=max(figure,.7*r.a*step(0,d.y));
   }
   [branch]if(d.y<12){float4 f=walker(d,s,st,i);c=lerp(c,lerp(f.rgb,C(.62,.52,.50),.50*haze),f.a*seen);figure=max(figure,f.a);}
  }
 }
 [branch]if(u.y<.84)c+=C(.75,.84,1)*.17*smoothstep(.84,.74,u.y)*rain(p)*(.35+.65*cool(c))*(1-.5*wet);
 [branch]if(wet>0)c+=C(.85,.90,1)*.20*drops(u)*wet*(1-figure);
 [branch]if(wet>0)c+=C(1,.68,.28)*.62*glints(u,.58)*wet*smoothstep(.12,.42,c.r-c.b)*(1-figure);
 C warm=C(1,.68,.28);
 // The lamps, and with each the light it throws on leaves and stones
 [branch]if(u.x>.40&&u.x<.80){
  static const C LAMP[4]={C(1116,150,1),C(935,247,.62),C(859,298,.44),C(813,332,.34)};
  [loop]for(int i=0;i<4;i++){C l=LAMP[i];V d=q0-l.xy;[branch]if(abs(d.x)>400*l.z)continue;float on=lamp(i+1.);
   c+=warm*(.32*glow(d,46*l.z)+.14*glow(d,150*l.z))*on;
   c*=1+(on-1)*(1.15*glow(d*V(1,.8),42*l.z)+.45*glow(d,150*l.z)+(1-figure)*.75*glow((q0.x-l.x)/V(1,1),44*l.z)*smoothstep(.56,.62,u.y));}
 }
 // Leaves: tufts further back, the great ones in front of them; the flower boxes
 {float blow=pow(saturate(sin(T*.33-u.x*2)),5)+.6*pow(saturate(sin(T*.51+2-u.x*2)),7);
  [branch]if(q0.x>460&&q0.x<1110&&q0.y<350)LEAVESG(TUFT,q0,.075,.3+.9*blow,0)
  [branch]if(q0.x>420&&q0.x<1390&&q0.y<240)LEAVESG(LEAF,q0,.17,.35+1.1*blow,0)
  [branch]if(q0.x>1185&&(q0.y>130&&q0.y<305||q0.y>420&&q0.y<530))LEAVESG(BLOOM,q0,.11,.3+.6*blow,0)}
 c+=warm*.06*glow((u-V(.89,.25))*k,.25)*flame(5,.2);
 // Lights of the far bank tremble in the river
 [branch]if(u.x<.36&&u.y<.66&&u.y>.48)c+=C(1,.72,.36)*.45*glints(u,.485)*smoothstep(.36,.30,u.x)*smoothstep(.66,.58,u.y)*smoothstep(.0,.18,c.r-c.b+.10);
 float far=smoothstep(.40,.25,u.x)*smoothstep(.22,.38,u.y)*smoothstep(.52,.44,u.y);
 [branch]if(far>0)PAINT(ink(0x7f97b8),.36*far*smoothstep(.40,.72,mist(p*V(2.2,6)+V(T*.030,0))));
 [branch]if(u.x>.22&&u.y<.86)PAINT(ink(0xe8812c),.92*smoothstep(.86,.80,u.y)*petals(p*1.1+5,1.2)*smoothstep(.22,.42,u.x));
 return c;
}
