// name: Maple Tea House
// shelves: Nature, Calm
// day: Morning, Afternoon, Evening
// effort: 162
// colours: f6e7c6 2b3335 b5301d 3f7076
// night: no
// dial: 3
// clock: 0.785 0.105
// widgets: 0.80
// stamp: 5
#define FOCUS .45
static const float DOWN=1088;
#define LANTERNS 1
static const float4 LANTERN_AT[1]={float4(1550,1354,77,128)};
static const float4 LANTERN_ON[1]={float4(473,290,510,294)};
#define LEAFS 6
static const float4 LEAF_AT[6]={float4(946,1940,61,33),float4(1067,1940,51,29),float4(1009,1940,56,32),float4(809,1940,76,38),float4(725,1940,82,40),float4(1614,936,48,20)};
static const float4 LEAF_ON[6]={float4(785,858,806,875),float4(1135,750,1150,770),float4(1211,813,1240,825),float4(1332,860,1365,882),float4(1134,887,1170,902),float4(1441,811,1485,815)};
#define MAPLES 35
static const float4 MAPLE_AT[35]={float4(173,1564,171,131),float4(966,1826,118,92),float4(346,1564,229,131),float4(351,1826,193,104),float4(422,1698,200,123),float4(910,1698,191,118),float4(0,1826,109,112),float4(624,1698,153,122),float4(1258,1564,204,127),float4(131,1940,184,79),float4(779,1698,129,121),float4(792,1826,172,100),float4(759,1564,164,129),float4(925,1564,175,129),float4(1468,936,144,174),float4(1102,1564,154,129),float4(0,1940,129,81),float4(1464,1564,168,127),float4(1222,1826,178,82),float4(999,1354,121,143),float4(317,1940,170,72),float4(0,1564,171,132),float4(489,1940,124,72),float4(816,1354,181,145),float4(1086,1826,134,92),float4(1393,1354,155,139),float4(1103,1698,129,116),float4(1564,1826,79,73),float4(650,1354,164,157),float4(111,1826,101,111),float4(0,1698,85,126),float4(887,1940,57,37),float4(1285,1354,106,140),float4(1122,1354,161,143),float4(615,1940,108,57)};
static const float4 MAPLE_ON[35]={float4(249,-6,311,49),float4(368,33,444,90),float4(103,-6,215,61),float4(-6,-6,75,-5),float4(526,-6,626,-1),float4(452,-6,508,10),float4(-6,-6,-17,9),float4(619,3,677,83),float4(299,-6,407,-16),float4(100,-6,170,-24),float4(643,-6,729,-7),float4(525,25,575,78),float4(356,106,423,112),float4(283,106,337,152),float4(99,142,168,204),float4(618,106,685,159),float4(124,256,198,294),float4(-6,117,46,125),float4(187,106,239,121),float4(-6,139,-9,222),float4(411,163,524,198),float4(62,106,136,103),float4(592,106,597,87),float4(10,184,77,255),float4(754,28,752,24),float4(792,39,871,91),float4(754,63,782,117),float4(886,101,942,143),float4(599,280,673,346),float4(701,358,756,387),float4(599,253,610,248),float4(703,209,725,198),float4(506,212,572,255),float4(418,204,474,237),float4(409,204,398,184)};
#define MIDMAPLES 7
static const float4 MIDMAPLE_AT[7]={float4(577,1564,180,130),float4(282,1698,138,125),float4(87,1698,193,126),float4(490,1354,158,162),float4(1402,1826,160,82),float4(1564,1698,64,107),float4(1355,1698,207,115)};
static const float4 MIDMAPLE_ON[7]={float4(811,462,888,555),float4(1532,427,1616,503),float4(875,434,959,488),float4(964,435,1042,533),float4(1480,470,1526,543),float4(799,423,812,466),float4(868,482,970,608)};
static const int MAPLE_GO[145]={0,6,13,21,28,36,45,52,60,64,66,66,66,66,66,66,66,74,83,92,102,114,127,136,145,149,151,151,151,151,151,151,151,157,164,170,176,182,190,195,198,198,198,198,198,198,198,198,198,201,204,207,208,210,214,218,220,220,220,220,220,220,220,220,220,220,220,220,220,220,221,223,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225};
static const int MAPLE_IN[225]={2,3,6,9,17,21,2,3,6,9,17,18,21,0,2,3,8,9,13,18,21,0,1,2,8,12,13,18,0,1,4,5,8,11,12,13,4,5,7,8,10,11,12,15,22,4,5,7,10,11,15,22,4,7,10,15,22,24,25,26,24,25,26,27,25,27,2,3,6,14,17,19,21,23,2,3,6,14,17,18,19,21,23,0,2,3,8,13,14,18,21,23,0,1,2,8,12,13,18,20,33,34,0,1,4,5,8,11,12,13,20,32,33,34,4,5,7,8,10,11,12,15,20,22,32,33,34,4,5,7,10,11,15,22,31,32,4,7,10,15,22,24,25,26,31,24,25,26,27,25,27,14,16,17,19,21,23,14,16,17,18,19,21,23,13,14,16,18,21,23,12,13,18,20,33,34,12,13,20,32,33,34,12,15,20,28,30,32,33,34,15,28,30,31,32,15,28,31,14,16,23,14,16,23,14,16,23,33,32,33,28,30,32,33,28,29,30,32,28,29,28,28,29,28,29};
#define PERCH V(214,1826),V(135,108),DOWN
#define PERCH_ 214,1826,135,108
#define FLY V(1234,1698),V(119,116),DOWN
#define FLY_ 1234,1698,119,116
#define WATER V(0,936),V(976,416),DOWN
#define WATER_ 0,936,976,416
#define BASE V(546,1826),V(244,104),DOWN
#define BASE_ 546,1826,244,104
#define FLOW V(978,936),V(488,208),DOWN
#define FLOW_ 978,936,488,208
#define FOAM V(0,1354),V(488,208),DOWN
#define FOAM_ 0,1354,488,208
#define ROUTEN 48
static const V ROUTE[192]={V(1413,546),V(1398,559),V(1380,575),V(1367,588),V(1357,605),V(1344,632),V(1327,655),V(1310,667),V(1286,679),V(1251,701),V(1211,728),V(1177,745),V(1150,750),V(1125,749),V(1100,747),V(1076,745),V(1052,744),V(1031,744),V(1009,746),V(986,750),V(962,755),V(940,762),V(919,773),V(901,787),V(884,804),V(868,822),V(850,842),V(833,863),V(818,885),V(808,909),V(801,934),V(796,954),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(796,1100),V(1408,547),V(1394,562),V(1381,579),V(1375,593),V(1381,608),V(1398,630),V(1419,652),V(1435,670),V(1444,687),V(1445,712),V(1443,748),V(1448,782),V(1462,804),V(1475,823),V(1480,844),V(1473,864),V(1456,879),V(1429,890),V(1398,898),V(1365,903),V(1334,906),V(1305,908),V(1277,911),V(1250,913),V(1222,916),V(1195,920),V(1168,926),V(1141,935),V(1114,945),V(1088,956),V(1069,965),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1068,1100),V(1424,545),V(1409,556),V(1389,571),V(1374,584),V(1364,598),V(1352,620),V(1335,646),V(1318,662),V(1298,670),V(1269,685),V(1232,712),V(1204,744),V(1191,770),V(1186,792),V(1182,815),V(1176,838),V(1166,859),V(1148,875),V(1125,888),V(1099,897),V(1073,903),V(1045,907),V(1018,911),V(991,914),V(964,920),V(938,929),V(913,942),V(891,954),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(881,1100),V(1403,548),V(1389,563),V(1376,580),V(1372,594),V(1380,609),V(1399,631),V(1420,654),V(1435,671),V(1443,689),V(1439,714),V(1420,747),V(1393,772),V(1368,784),V(1343,790),V(1317,793),V(1291,797),V(1266,804),V(1242,815),V(1220,828),V(1200,844),V(1181,860),V(1160,877),V(1139,895),V(1119,915),V(1100,935),V(1088,951),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100),V(1087,1100)};

// Three uneven autumn gusts per ~60s story loop (wave runs left to right!)
float gustAt(float x){return pow(saturate(sin(T*.29-x*.0009)),5)+.60*pow(saturate(sin(T*.47+2.1-x*.0007)),7);}
float gust(){return gustAt(500.);}

// ---- The stream (team/layers/flow109.py drew its mask, flow and foam lines into the sheet)
// all four channels of a piece of numbers at `q` of its own points
float4 data109(V q,V at,float small){
 V s=(at+q)*small-.5;int2 a=int2(s);V f=s-a;int d=DOWN*small+.5;
 float4 k=lerp(lerp(plate.Load(int3(a,0)),plate.Load(int3(a+int2(1,0),0)),f.x),lerp(plate.Load(int3(a+int2(0,1),0)),plate.Load(int3(a+1,0)),f.x),f.y);
 a.y+=d;
 k.a=lerp(lerp(plate.Load(int3(a,0)).g,plate.Load(int3(a+int2(1,0),0)).g,f.x),lerp(plate.Load(int3(a+int2(0,1),0)).g,plate.Load(int3(a+1,0)).g,f.x),f.y);
 return k;
}
C col109(V q,V at,float small){
 V s=(at+q)*small-.5;int2 a=int2(s);V f=s-a;
 return lerp(lerp(plate.Load(int3(a,0)).rgb,plate.Load(int3(a+int2(1,0),0)).rgb,f.x),lerp(plate.Load(int3(a+int2(0,1),0)).rgb,plate.Load(int3(a+1,0)).rgb,f.x),f.y);
}
// the painted water carried along the flow: two copies half a round apart, the lines kept at full strength
C carried109(V w,V v,C base,float ph,float P,float small){
 float a=frac(ph),b=frac(ph+.5),wa=1.-abs(2.*a-1.),wb=1.-wa;
 V at=float4(WATER_).xy,hi=V(973,413);
 C da=col109(clamp(w-v*((a-.5)*P),2.,hi),at,small)-base,db=col109(clamp(w-v*((b-.5)*P),2.,hi),at,small)-base;
 return base+(da*wa+db*wb)/sqrt(wa*wa+wb*wb);
}
void stream(V q0,inout C c){
 V w=q0-V(688,520);
 uint W_,H_;plate.GetDimensions(W_,H_);float small=W_/1664.;
 float cover;{V s_=(float4(WATER_).xy+w)*small-.5;int2 a_=int2(s_);V f_=s_-a_;a_.y+=(int)(DOWN*small+.5);cover=lerp(lerp(plate.Load(int3(a_,0)).g,plate.Load(int3(a_+int2(1,0),0)).g,f_.x),lerp(plate.Load(int3(a_+int2(0,1),0)).g,plate.Load(int3(a_+1,0)).g,f_.x),f_.y);}
 [branch]if(cover<.01)return;
 float4 fl=data109(w*.5,float4(FLOW_).xy,small);
 V v=(fl.rg-.5)*200.;
 float4 bs=data109(w*.25,float4(BASE_).xy,small);C base=bs.rgb;
 float s=fl.b,t=fl.a*2.,valid=smoothstep(.15,.75,bs.a);
 float fall=valid*smoothstep(.02,.2,t)*smoothstep(1.2,.9,t)*smoothstep(0.,.1,s)*smoothstep(1.,.9,s);
 float wob=N(q0/73.);
 C wc=carried109(w,v,base,T/2.1+wob,2.1,small);
 [branch]if(fall>.003)wc=lerp(wc,carried109(w,v,base,T/.66+wob*.6,.66,small),fall);
 C cream=ink(0xf4ecd8),deep=ink(0x52767c);
 // foam lines that travel: round the rocks, off the feet of the falls, round the pools
 float4 fm=data109(w*.5,float4(FOAM_).xy,small);
 [branch]if(fm.a>.02){
  float d=fm.r*12.,ph=atan2(fm.b-.5,fm.g-.5)/TAU,str=fm.a;
  float along=frac(ph-T/2.6),len=.26+.42*str;
  float shape=smoothstep(0.,.1,along)*smoothstep(len,len*.45,along);
  float wide=(.35+1.15*str)*sqrt(shape);
  float line_=smoothstep(wide+1.,wide-.3,d);
  line_=max(line_,.8*smoothstep(wide*.45+.6,wide*.45-.5,abs(d-5.))*step(.62,str)*smoothstep(.1,.2,along));
  float keep=(1.-fall)*saturate(str*2.2);
  wc=lerp(wc,cream,line_*shape*(.42+.5*str)*keep);
  wc=lerp(wc,deep,.30*smoothstep(1.6,.4,abs(d-wide-2.6))*shape*keep*str);
 }
 [branch]if(t>.01&&valid>.01){
  // water over the lip: long strokes that start slow and fall ever faster
  float side=smoothstep(0.,.09,s)*smoothstep(1.,.91,s);
  [branch]if(t<1.15){
   float lane=s*10.+.45*sin(t*3.1+s*9.);
   float k=floor(lane),r=rnd(V(k,3)),across=abs(frac(lane)-.5);
   float along=frac(sqrt(t+.12)*1.9-T*(1.8+.45*r)+r*7.);
   float shape=smoothstep(0.,.25,along)*smoothstep(.92,.55,along);
   float wide=(.09+.2*frac(r*5.3))*sqrt(shape);
   wc=lerp(wc,cream,smoothstep(wide+.09,wide-.05,across)*shape*side*valid*smoothstep(0.,.14,t)*smoothstep(1.15,.85,t)*.8);
   float a2=frac(along+.5);
   wc=lerp(wc,deep,smoothstep(.14,.04,abs(frac(lane+.5)-.5))*smoothstep(0.,.3,a2)*smoothstep(.8,.4,a2)*side*valid*smoothstep(.05,.3,t)*smoothstep(.95,.6,t)*.42);
  }
  // at the foot it breaks into drops and clots of foam that drift off and shrink
  [branch]if(t>.8&&t<1.95){
   float life_=valid*smoothstep(.8,1.05,t)*smoothstep(1.95,1.05,t)*smoothstep(-.02,.14,s)*smoothstep(1.02,.86,s);
   V g=V(s*11.+.45*sin(t*9.+s*23.),t*8.-T*3.4+.4*sin(s*31.));
   float r=rnd(floor(g));V f=frac(g)-.5-(V(r,frac(r*7.7))-.5)*.34;
   float rad=(.16+.26*frac(r*13.))*saturate(life_*1.5)*step(.55,r)*.85;
   float d=length(f*V(.62,1.15));
   wc=lerp(wc,deep,smoothstep(rad+.17,rad+.04,d)*step(.01,rad)*.30*life_);
   wc=lerp(wc,cream,smoothstep(rad+.07,rad-.07,d)*step(.01,rad)*.95);
  }
 }
 c=lerp(c,wc,cover);
}

// Maple leaves that the same flow carries: they keep to the water, shrink far away and turn slowly
void streamLeaves(V q0,inout C c){
 // only find the leaf that lies here; it is drawn once, outside the round (drawing inside it cost far more)
 V here=0;float sc=0,who=-1,seen=0;
 [loop]for(int i=0;i<8;i++){
  float s=frac(T/40.+i*.125);
  float f=s*(ROUTEN-1);int k0=(i%4)*ROUTEN+(int)f;
  V at=lerp(ROUTE[k0],ROUTE[k0+1],frac(f))+V(4.*sin(T*.7+i*2.3),1.6*sin(T*1.1+i*4.));
  float g=lerp(.20,.90,saturate((at.y-540.)/370.));
  V d=(q0-at)/g;
  if(abs(d.x)<52&&abs(d.y)<44){here=d;sc=g;who=i;seen=smoothstep(.0,.025,s);}
 }
 [branch]if(who>=0){
  int i=who;float4 a=LEAF_AT[i%LEAFS];
  float rot=T*(.16+.07*frac(i*.37))*(i&1?1.:-1.)+i*1.9+.25*sin(T*.5+i);
  V flat_=V(here.x,here.y*1.22);
  float4 sh=part(turn(flat_-V(2,5),rot)+a.zw*.5,a.xy,a.zw,DOWN);
  c=lerp(c,ink(0x2f4c55),.38*sh.a*seen);
  float4 l=part(turn(flat_,rot)+a.zw*.5,a.xy,a.zw,DOWN);
  c=lerp(c,lerp(ink(0xd2a494),l.rgb,.4+.6*smoothstep(.2,.75,sc)),l.a*seen);
 }
}

V move(V u){return u*0;}

// Gust-driven bursts of falling maple leaves (grouped irregularly!) + two leaves landing & resting on the veranda boards!
void fallingLeaves(V q0,inout C c){
 // Two bursts of 4 leaves each (uneven timing, NOT clockwork!)
 static const float BURST[4]={.02,.062, .44,.495};
 static const float SX[4]={180.,520., 280.,680.};
 [loop]for(int i=0;i<4;i++){
  float u=frac(T/26.-BURST[i]);
  float life_=(i&1)?0.34:0.42;
  [branch]if(u<life_){
   float t=u/life_;
   float x=SX[i]+t*340.+52.*sin(t*6.8+i*1.9)+26.*gustAt(SX[i])*sin(T*2.2+i);
   float y=30.+t*910.+20.*cos(t*8.4+i);
   float sc=.50+.34*frac(i*.61);
   V d=(q0-V(x,y))/sc;
   [branch]if(abs(d.x)<56&&abs(d.y)<44){
    int k=i%LEAFS;float4 a=LEAF_AT[k];
    float flip=cos(T*1.8+i*2.3);
    float rot=sin(T*1.2+i*1.4)*.90;
    V rd=turn(d,rot);
    rd.y/=max(abs(flip),.30);
    float seen=smoothstep(0,.05,t)*smoothstep(1.,.88,t);
    float4 f=part(rd+a.zw*.5,a.xy,a.zw,DOWN);
    c=lerp(c,f.rgb*(.88+.16*abs(flip)),f.a*seen*.95);
   }
  }
 }
 // Two leaves settle on the wooden veranda boards, rest with a contact shadow, then blow off on a gust!
 [unroll]for(int j=0;j<2;j++){
  float cyc=frac(T/34.+.25+j*.48);
  V rest=j==0?V(422,748):V(186,818);
  V pos=rest;float rot=j==0?.28:-.42;float sc=j==0?.58:.50;float seen=1.;float lift=0.;
  if(cyc<.14){
   // Flutter down onto the boards
   float f=cyc/.14;pos=lerp(rest+V(-160,-340),rest,f*f*(3.-2.*f))+V(28.*sin(f*6.2+j),0);
   rot+=2.2*(1.-f);lift=(1.-f)*24.;seen=smoothstep(0,.15,f);
  }else if(cyc<.68){
   // Rest quietly on the sunlit planks (tiny edge flutter during a gust!)
   float wob=gustAt(rest.x)*.08*sin(T*5.1+j*2);pos=rest+V(gustAt(rest.x)*2.*sin(T*3.5),0);rot+=wob;
  }else if(cyc<.82){
   // Next gust sweeps it right off the deck toward the river!
   float f=(cyc-.68)/.14;pos=lerp(rest,rest+V(290,-85),f*f)+V(0,-38.*sin(f*3.14));
   rot+=3.1*f;lift=f*30.;seen=smoothstep(1.,.2,f);
  }else{
   seen=0.;
  }
  [branch]if(seen>.01){
   V d=(q0-pos)/sc;
   [branch]if(abs(d.x)<56&&abs(d.y)<44){
    int k=(j+2)%LEAFS;float4 a=LEAF_AT[k];
    V rd=turn(d,rot);
    float4 sh=part(turn(q0-V(pos.x,pos.y+2.+lift*.5),rot)/sc+a.zw*.5,a.xy,a.zw,DOWN);
    c*=1.-.34*(1.-.6*saturate(lift/28.))*sh.a*seen;
    float4 f=part(rd+a.zw*.5,a.xy,a.zw,DOWN);
    c=lerp(c,f.rgb*.96,f.a*seen);
   }
  }
 }
}

// Exact sunlit top-face center of the wooden veranda handrail (measured from 109.png!)
float railY(float x){return 617.-(x-580.)*(25./170.);}

// Japanese autumn sparrow (60s story): glides from misty valley -> perches & hops cleanly on top handrail -> flies back right!
void sparrow(V q0,inout C c){
 float t=frac(T/60.+.08)*60.;
 V pos=0;float sc=1.;bool flying=false;float turnX=1.;float flap=0;float tilt=0;
 if(t<10.){
  float f=t/10.;float e=smoothstep(0,1,f);
  // Start completely offscreen right (x=1760 > 1664 + wing span!)
  pos=lerp(V(1760,315),V(682,railY(682)),e)+V(0,-44.*sin(f*3.14159));
  sc=lerp(.26,.44,smoothstep(0,.9,f));
  flying=true;turnX=1.;flap=sin(T*15.5)*.30;tilt=-.12*(1.-e)+.06*sin(f*3.14);
 }else if(t<42.){
  float pt=t-10.;
  float x=682.;float hopY=0.;float hopPitch=0.;
  // Snappy 0.45 s hop 1 (682 -> 638) — faces left continuously
  if(pt>=9.0&&pt<9.45){float h=(pt-9.0)/.45;x=lerp(682.,638.,h);hopY=-19.*4.*h*(1.-h);hopPitch=-.10*sin(h*6.28);}
  else if(pt>=9.45&&pt<21.0){x=638.;}
  // Hop 2 (638 -> 720): smoothly turns left -> narrow front pose -> right, then KEEPS facing right into takeoff!
  else if(pt>=21.0&&pt<21.55){
   float h=(pt-21.0)/.55;x=lerp(638.,720.,h);hopY=-22.*4.*h*(1.-h);hopPitch=.10*sin(h*6.28);
   turnX=cos(h*3.14159);
  }
  else if(pt>=21.55){x=720.;turnX=-1.;}
  pos=V(x,railY(x)+hopY);
  sc=.44;flying=false;tilt=hopPitch+.025*sin(T*2.2)*smoothstep(0,1,pt)*(hopY==0.?1.:0.);
 }else if(t<52.){
  float f=(t-42.)/10.;float e=f*f*(2.-f);
  // Keep facing right (turnX=-1) and exit completely offscreen right (x=1760)!
  pos=lerp(V(720,railY(720)),V(1760,320),e)+V(0,-58.*sin(f*3.14159));
  sc=lerp(.44,.24,f);
  flying=true;turnX=-1.;flap=sin(T*17.0)*.34;tilt=-.14;
 }else{
  return;
 }
 V d=(q0-pos)/sc;
 [branch]if(abs(d.x)<110&&abs(d.y)<120){
  if(!flying){
   float shY=railY(pos.x);
   float airborne=saturate((shY-pos.y)/24.);
   c*=1.-.42*(1.-.65*airborne)*glow((q0-V(pos.x,shY+1.))*V(1.,3.2),13.);
   float up=smoothstep(0,-65,d.y);
   V bd=d;
   float sx=sign(turnX>=0.?1.:-1.)*max(abs(turnX),.28);
   bd.x/=sx;
   bd=turn(bd,tilt*up);
   bd.y/=1.+.025*sin(T*2.8)*up;
   float4 sp=part(bd+V(50,97),PERCH);
   c=lerp(c,sp.rgb*C(1.02,.96,.90),sp.a);
  }else{
   V fd=d;if(turnX<0.)fd.x=-fd.x;
   fd=turn(fd,tilt);
   float wing=smoothstep(-10,-52,fd.y);
   fd.y/=(1.+flap*wing);
   float4 sp=part(fd+V(58,72),FLY);
   c=lerp(c,sp.rgb*lerp(C(1.02,.96,.90),ink(0xefe4ce),smoothstep(380,260,pos.y)*.22),sp.a);
  }
 }
}

C life(V u,V p,C c){
 V q0=u*V(1664,936);
 V k=V(1.777,1);
 float blow=gust();

 // 1. Distant mist slowly drifting between the autumn mountains (below clock!)
 float hills=smoothstep(.24,.36,u.y)*smoothstep(.62,.50,u.y)*smoothstep(.55,.66,u.x);
 [branch]if(hills>0)PAINT(ink(0xf6e3bf),.48*hills*smoothstep(.40,.72,mist(p*V(2.1,8)+V(T*.028,0))));

 // 2. The stream flows: painted water carried along, falls, foam born at their feet
 [branch]if(q0.x>690&&q0.x<1661&&q0.y>522&&q0.y<933)stream(q0,c);

 // 3. Red maple leaves carried by it
 [branch]if(q0.y>505&&q0.x>690)streamLeaves(q0,c);

 // 4. Distant maple foliage across BOTH sides of the river (7 parts -> LEAVES)
 [branch]if(q0.y>380&&q0.y<620&&q0.x>785){LEAVES(MIDMAPLE,q0,.048,.28+.7*blow,V(0,0))}

 // 5. Hanging paper lantern inside tea house (swings from hook (510,294) with live uneven flicker!)
 float lf=flame(2,.85);
 V lanAnchor=V(510,294);
 float swing=.042*wind(1.1,T*.85)+.055*blow*sin(T*1.65);
 V lanPos=lanAnchor+V(sin(swing)*78.,cos(swing)*78.);
 c+=C(1,.68,.30)*(.14*glow((q0-lanPos)*V(1.,1.),110.)+.065*glow((q0-V(520,445))*V(1.,1.1),230.))*lf*zone(u,V(.32,.42),V(.20,.26));
 [branch]if(q0.x>440&&q0.x<590&&q0.y>285&&q0.y<450){
  float4 la=LANTERN_AT[0],lo=LANTERN_ON[0];
  V d=turn(q0-lo.zw,-swing);
  float4 f=part(d+lo.zw-lo.xy,la.xy,la.zw,DOWN);
  c=lerp(c,f.rgb*lerp(1.,lf*1.08,smoothstep(.35,.70,f.r)),f.a);
 }

 // 6. Live uneven charcoal embers under the iron kettle (warm bounce on veranda!)
 float ef=flame(1,1);
 c+=C(1,.42,.10)*(.42*glow((u-V(.120,.760))*k,.022)+.11*glow((u-V(.120,.762))*k,.085))*ef;
 c+=C(1,.50,.18)*.045*glow((u-V(.125,.805))*k,.18)*ef;

 // 7. Live curling kettle steam rising cleanly up from spout/lid gap!
 V sq=(u-V(.155,.596))*k;
 float st1=steam(sq,0),st2=.72*steam(sq+V(-.012,.008),2.2),st3=.46*steam(sq+V(.010,.002),4.1);
 float stFade=smoothstep(.26,.16,-sq.y)*smoothstep(.002,.025,-sq.y)*smoothstep(.15,.06,abs(sq.x));
 PAINT(ink(0xf6eee0),.56*saturate(st1+st2+st3)*stFade);

 // 8. FULL foreground red maple crown swinging on individual stems (inner crown raised ~50%!)
 [branch]if(q0.y<490&&q0.x<990){LEAVESG(MAPLE,q0,.086,.42+.92*blow,V(0,0))}

 // 9. Gust-burst falling leaves + leaves landing & resting on the wooden veranda boards!
 fallingLeaves(q0,c);

 // 10. Japanese autumn sparrow
 sparrow(q0,c);

 // 11. Subtle distant birds & warm sunlit dust motes (keep upper-right clock clean!)
 [branch]if(u.x>.60&&u.y<.42)PAINT(ink(0x4d5b58),.45*birds(V(p.x-.1,p.y+.02),79)*smoothstep(.60,.65,u.x));
 [branch]if(u.y>.22)c+=C(1,.88,.62)*.20*sparks(p+3,7)*smoothstep(.22,.48,u.y)*smoothstep(.92,.65,u.x);

 return c;
}
