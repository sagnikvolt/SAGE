// name: Maple Tea House
// shelves: Nature, Calm
// day: Morning, Afternoon, Evening
// effort: 254
// colours: f6e7c6 2b3335 b5301d 3f7076
// night: no
// dial: 3
// clock: 0.785 0.105
// widgets: 0.80
// stamp: 5
#define FOCUS .45
static const float DOWN=600;
#define LANTERNS 1
static const float4 LANTERN_AT[1]={float4(1552,936,77,128)};
static const float4 LANTERN_ON[1]={float4(473,290,510,294)};
#define LEAFS 6
static const float4 LEAF_AT[6]={float4(331,1478,61,33),float4(452,1478,51,29),float4(394,1478,56,32),float4(194,1478,76,38),float4(110,1478,82,40),float4(505,1478,48,20)};
static const float4 LEAF_ON[6]={float4(785,858,806,875),float4(1135,750,1150,770),float4(1211,813,1240,825),float4(1332,860,1365,882),float4(1134,887,1170,902),float4(1441,811,1485,815)};
#define MAPLES 35
static const float4 MAPLE_AT[35]={float4(1379,936,171,131),float4(369,1372,118,92),float4(0,1112,229,131),float4(0,1372,193,104),float4(140,1245,200,123),float4(628,1245,191,118),float4(1282,1245,109,112),float4(342,1245,153,122),float4(912,1112,204,127),float4(1098,1372,184,79),float4(497,1245,129,121),float4(195,1372,172,100),float4(413,1112,164,129),float4(579,1112,175,129),float4(0,936,144,174),float4(756,1112,154,129),float4(967,1372,129,81),float4(1118,1112,168,127),float4(625,1372,178,82),float4(655,936,121,143),float4(1365,1372,170,72),float4(1206,936,171,132),float4(1537,1372,124,72),float4(472,936,181,145),float4(489,1372,134,92),float4(1049,936,155,139),float4(821,1245,129,116),float4(1284,1372,79,73),float4(306,936,164,157),float4(1393,1245,101,111),float4(1288,1112,85,126),float4(272,1478,57,37),float4(941,936,106,140),float4(778,936,161,143),float4(0,1478,108,57)};
static const float4 MAPLE_ON[35]={float4(249,-6,311,49),float4(368,33,444,90),float4(103,-6,215,61),float4(-6,-6,75,-5),float4(526,-6,626,-1),float4(452,-6,508,10),float4(-6,-6,-17,9),float4(619,3,677,83),float4(299,-6,407,-16),float4(100,-6,170,-24),float4(643,-6,729,-7),float4(525,25,575,78),float4(356,106,423,112),float4(283,106,337,152),float4(99,142,168,204),float4(618,106,685,159),float4(124,256,198,294),float4(-6,117,46,125),float4(187,106,239,121),float4(-6,139,-9,222),float4(411,163,524,198),float4(62,106,136,103),float4(592,106,597,87),float4(10,184,77,255),float4(754,28,752,24),float4(792,39,871,91),float4(754,63,782,117),float4(886,101,942,143),float4(599,280,673,346),float4(701,358,756,387),float4(599,253,610,248),float4(703,209,725,198),float4(506,212,572,255),float4(418,204,474,237),float4(409,204,398,184)};
#define MIDMAPLES 7
static const float4 MIDMAPLE_AT[7]={float4(231,1112,180,130),float4(0,1245,138,125),float4(1375,1112,193,126),float4(146,936,158,162),float4(805,1372,160,82),float4(1570,1112,64,107),float4(1073,1245,207,115)};
static const float4 MIDMAPLE_ON[7]={float4(811,462,888,555),float4(1532,427,1616,503),float4(875,434,959,488),float4(964,435,1042,533),float4(1480,470,1526,543),float4(799,423,812,466),float4(868,482,970,608)};
static const int MAPLE_GO[145]={0,6,13,21,28,36,45,52,60,64,66,66,66,66,66,66,66,74,83,92,102,114,127,136,145,149,151,151,151,151,151,151,151,157,164,170,176,182,190,195,198,198,198,198,198,198,198,198,198,201,204,207,208,210,214,218,220,220,220,220,220,220,220,220,220,220,220,220,220,220,221,223,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225,225};
static const int MAPLE_IN[225]={2,3,6,9,17,21,2,3,6,9,17,18,21,0,2,3,8,9,13,18,21,0,1,2,8,12,13,18,0,1,4,5,8,11,12,13,4,5,7,8,10,11,12,15,22,4,5,7,10,11,15,22,4,7,10,15,22,24,25,26,24,25,26,27,25,27,2,3,6,14,17,19,21,23,2,3,6,14,17,18,19,21,23,0,2,3,8,13,14,18,21,23,0,1,2,8,12,13,18,20,33,34,0,1,4,5,8,11,12,13,20,32,33,34,4,5,7,8,10,11,12,15,20,22,32,33,34,4,5,7,10,11,15,22,31,32,4,7,10,15,22,24,25,26,31,24,25,26,27,25,27,14,16,17,19,21,23,14,16,17,18,19,21,23,13,14,16,18,21,23,12,13,18,20,33,34,12,13,20,32,33,34,12,15,20,28,30,32,33,34,15,28,30,31,32,15,28,31,14,16,23,14,16,23,14,16,23,33,32,33,28,30,32,33,28,29,30,32,28,29,28,28,29,28,29};
#define PERCH V(1496,1245),V(135,108),DOWN
#define PERCH_ 1496,1245,135,108
#define FLY V(952,1245),V(119,116),DOWN
#define FLY_ 952,1245,119,116

// Three uneven autumn gusts per ~60s story loop (wave runs left to right!)
float gustAt(float x){return pow(saturate(sin(T*.29-x*.0009)),5)+.60*pow(saturate(sin(T*.47+2.1-x*.0007)),7);}
float gust(){return gustAt(500.);}

// Streamline helper: follows the curved valley river from upper bend (x~1430, y~580) to bottom foreground
V streamPos(float s,float lane){
 float x=lerp(1445.,1190.,smoothstep(0,.55,s))+lerp(0.,-290.,smoothstep(.45,1.,s))+lane*lerp(28.,210.,s);
 x+=45.*sin(s*6.2+lane*1.4)*smoothstep(.15,.75,s);
 float y=lerp(605.,760.,smoothstep(0,.45,s))+lerp(0.,210.,smoothstep(.40,1.,s));
 y+=14.*smoothstep(.36,.44,s)+18.*smoothstep(.60,.69,s);
 return V(x,y);
}

V move(V u){
 V a=u*0;
 // Gentle water surface shimmer strictly inside the stream water between rocks (all tiers!)
 float w=zone(u,V(.500,.965),V(.090,.060))+zone(u,V(.800,.930),V(.160,.090))+zone(u,V(.680,.785),V(.080,.045))+zone(u,V(.845,.660),V(.100,.060));
 [branch]if(w>0)a+=ripple(u,.58,.0026)*saturate(w);
 return a;
}

// Nine cut woodblock red maple leaves riding smoothly down the rushing river
void streamLeaves(V q0,inout C c){
 [loop]for(int i=0;i<6;i++){
  float s=frac(T*(.048+.010*frac(i*.37))+i*.167);
  float lane=(rnd(V(i,5))*2.-1.)*.95;
  V at=streamPos(s,lane);
  float sc=.28+.78*pow(s,1.15);
  V d=(q0-at)/sc;
  [branch]if(abs(d.x)<56&&abs(d.y)<36){
   // Avoid passing over the mossy boulders: foreground (1038,765), mid-right (1312,702), far-right (1585,770)
   float rock=smoothstep(82,114,length((at-V(1038,765))*V(1.,1.45)))
             *smoothstep(68,94,length((at-V(1312,702))*V(1.,1.35)))
             *smoothstep(82,112,length((at-V(1585,770))*V(1.,1.25)));
   float seen=smoothstep(.02,.10,s)*smoothstep(1.0,.90,s)*rock;
   [branch]if(seen>.01){
    int k=i%LEAFS;float4 a=LEAF_AT[k];
    float rot=T*(.32+.28*frac(i*.41))*(i&1?1.:-1.)+i*1.9;
    V rd=turn(d,rot);
    float4 sh=part(rd+V(0,5)+a.zw*.5,a.xy,a.zw,DOWN);
    c*=1.-.28*sh.a*seen;
    float4 f=part(rd+a.zw*.5,a.xy,a.zw,DOWN);
    C lc=lerp(ink(0xd2a494),f.rgb,.45+.55*smoothstep(0,.55,s));
    c=lerp(c,lc,f.a*seen);
   }
  }
 }
}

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

 // 2. Seamless continuous whitewater cascades (crisp downward foam threads across ALL steps!)
 float white=smoothstep(.36,.72,light(c))*smoothstep(.16,.0,c.r-c.b);
 float fallMain=zone(u,V(.875,.790),V(.088,.098));
 float fallMid=zone(u,V(.755,.755),V(.070,.080));
 float fallFar=zone(u,V(.855,.655),V(.095,.068));
 float falls=saturate(fallMain+fallMid+fallFar);
 float river=smoothstep(.56,.62,u.y)*smoothstep(.44,.52,u.x);
 [branch]if(falls>0){
  // Crisp bright vertical foam threads running down without break across x 1180..1520, y 640..780
  float streak=(N(V(u.x*230,u.y*13-T*3.8))*.60+N(V(u.x*460,u.y*24-T*5.4))*.40)-.42;
  c+=white*falls*.95*streak;
  float spray=glow((u-V(.865,.838))*V(1.3,3.2),.065)
             +.88*glow((u-V(.742,.795))*V(1.4,3.2),.052)
             +.70*glow((u-V(.845,.692))*V(1.4,3.4),.046);
  PAINT(ink(0xf6f0e6),.50*spray*(.50+.50*N(V(u.x*42+T*.7,u.y*28+T*1.0))));
 }
 [branch]if(river>0)c+=white*river*(1.-falls)*.40*(N(V(u.x*36+T*1.2+4.*u.y,u.y*85))-.44);

 // 3. Floating painted red maple leaves riding smoothly down the river over both falls!
 [branch]if(q0.y>585&&q0.x>720)streamLeaves(q0,c);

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
