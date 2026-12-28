// name: Winter Cabin
// shelves: Nature, Calm
// day: Night, Evening
// effort: 146
// colours: 141f4a f3f4ff ffbf66 6fd8b4
// night: yes
// dial: 0
// clock: 0.185 0.170
// widgets: 0.17
// stamp: 14
#define FOCUS .66
static const float DOWN=436;
#define STALKS 25
static const float4 STALK_AT[25]={float4(1055,1286,45,78),float4(0,1145,72,139),float4(551,1145,86,121),float4(1165,1286,91,63),float4(1173,1145,63,94),float4(400,1145,85,126),float4(487,1145,62,126),float4(74,1145,77,136),float4(293,1145,105,129),float4(1548,1145,89,84),float4(1442,1145,104,87),float4(1325,1286,79,56),float4(1406,1286,94,50),float4(1102,1286,61,68),float4(179,1286,66,84),float4(1258,1286,65,61),float4(639,1145,56,111),float4(153,1145,56,132),float4(211,1145,80,131),float4(462,936,114,184),float4(129,936,119,197),float4(0,936,127,207),float4(721,936,122,146),float4(1069,936,126,143),float4(1350,1145,90,91)};
static const float4 STALK_ON[25]={float4(-6,764,10,839),float4(22,703,35,837),float4(48,726,57,835),float4(67,779,83,833),float4(182,777,218,851),float4(229,744,250,865),float4(286,738,297,860),float4(302,726,315,857),float4(331,729,348,854),float4(368,768,376,851),float4(411,762,431,851),float4(488,792,505,850),float4(511,810,546,850),float4(635,828,663,879),float4(673,819,695,888),float4(698,843,718,890),float4(1249,814,1280,917),float4(1294,793,1312,916),float4(1329,784,1346,909),float4(1393,714,1413,895),float4(1432,697,1455,887),float4(1458,687,1472,883),float4(1488,740,1496,878),float4(1511,741,1544,867),float4(1566,779,1585,858)};
static const int STALK_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,5,9,13,14,14,14,14,14,14,14,14,14,17,22,26,30,35,40,46,51,55,59,61,61,61,61,62,65,70,76,81,85,90,95,101,106,110,114,116,116,116,116,117,120,125,131,136};
static const int STALK_IN[136]={1,2,1,2,5,5,6,7,8,5,6,7,8,8,19,20,21,19,20,21,22,23,20,21,22,23,0,1,2,3,1,2,3,4,5,4,5,6,7,8,5,6,7,8,9,10,8,9,10,11,12,10,11,12,13,12,13,14,15,14,15,16,16,17,18,17,18,19,20,21,19,20,21,22,23,24,20,21,22,23,24,0,1,2,3,1,2,3,4,5,4,5,6,7,8,5,6,7,8,9,10,8,9,10,11,12,10,11,12,13,12,13,14,15,14,15,16,16,17,18,17,18,19,20,21,19,20,21,22,23,24,20,21,22,23,24};
#define ADULT V(0,1286),V(177,84),DOWN
#define ADULT_ 0,1286,177,84
#define PINION V(578,936),V(141,163),DOWN
#define PINION_ 578,936,141,163
#define PLUME V(250,936),V(210,184),DOWN
#define PLUME_ 250,936,210,184
#define SITS V(1423,936),V(110,141),DOWN
#define SITS_ 1423,936,110,141
#define SIT V(1535,936),V(110,141),DOWN
#define SIT_ 1535,936,110,141
#define LOOKS V(1197,936),V(111,142),DOWN
#define LOOKS_ 1197,936,111,142
#define LOOK V(1310,936),V(111,142),DOWN
#define LOOK_ 1310,936,111,142
#define BACKS V(697,1145),V(164,104),DOWN
#define BACKS_ 697,1145,164,104
#define BACK V(863,1145),V(164,104),DOWN
#define BACK_ 863,1145,164,104
#define LIES V(247,1286),V(157,84),DOWN
#define LIES_ 247,1286,157,84
#define LIE V(406,1286),V(157,84),DOWN
#define LIE_ 406,1286,157,84
#define NAP V(708,1286),V(155,83),DOWN
#define NAP_ 708,1286,155,83
#define HOLDS V(845,936),V(110,144),DOWN
#define HOLDS_ 845,936,110,144
#define HOLD V(957,936),V(110,144),DOWN
#define HOLD_ 957,936,110,144
#define TRUNK V(565,1286),V(141,84),DOWN
#define TRUNK_ 565,1286,141,84
#define HEADS V(865,1286),V(93,83),DOWN
#define HEADS_ 865,1286,93,83
#define HEAD V(960,1286),V(93,83),DOWN
#define HEAD_ 960,1286,93,83
#define TAIL V(1550,1286),V(36,35),DOWN
#define TAIL_ 1550,1286,36,35
#define BALL V(1502,1286),V(46,46),DOWN
#define BALL_ 1502,1286,46,46
#define LEGF V(1238,1145),V(54,94),DOWN
#define LEGF_ 1238,1145,54,94
#define LEGB V(1029,1145),V(70,97),DOWN
#define LEGB_ 1029,1145,70,97
#define LEGF2 V(1294,1145),V(54,94),DOWN
#define LEGF2_ 1294,1145,54,94
#define LEGB2 V(1101,1145),V(70,97),DOWN
#define LEGB2_ 1101,1145,70,97
#define SIT_G V(55.3,135.2)
#define SIT_EARL V(26.8,27.3)
#define SIT_EARR V(81.2,23.1)
#define SIT_PAWL V(40.5,93.7)
#define SIT_PAWR V(75.0,93.0)
#define SIT_NECK V(54.3,59.1)
#define LOOK_G V(55.2,135.9)
#define LOOK_NECK V(48.7,67.9)
#define LOOK_EAR V(23.8,45.5)
#define LOOK_NOSE V(73.9,17.9)
#define BACK_G V(83.8,96.5)
#define BACK_P1 V(83.8,39.2)
#define BACK_P2 V(128.0,41.3)
#define BACK_P3 V(83.8,67.9)
#define BACK_P4 V(139.2,74.8)
#define BACK_EAR V(18.1,57.5)
#define LIE_G V(80.8,77.8)
#define LIE_EARL V(80.8,41.8)
#define LIE_EARR V(126.7,17.6)
#define NAP_G V(79.6,76.9)
#define NAP_EARL V(79.6,41.2)
#define NAP_NOSE V(126.0,50.8)
#define HOLD_G V(54.8,137.2)
#define HOLD_BALL V(55.9,85.1)
#define HOLD_NECK V(53.1,59.2)
#define HOLD_EARL V(24.2,31.7)
#define HOLD_EARR V(75.3,20.3)
#define TRUNK_MID V(70.4,42.0)
#define HEAD_PIV V(24.8,64.2)
#define HEAD_EAR V(29.3,24.1)
#define TAIL_MID V(17.7,17.4)
#define BALL_MID V(23.1,22.9)
#define LEGF_HIP V(28.6,26.7)
#define LEGF_SOLE V(28.6,90.0)
#define LEGB_HIP V(36.8,29.7)
#define LEGB_SOLE V(39.3,93.0)
#define LEGF2_HIP V(28.0,26.7)
#define LEGF2_SOLE V(28.4,90.0)
#define LEGB2_HIP V(36.1,29.7)
#define LEGB2_SOLE V(39.0,93.0)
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
// ---- The bear cub: a minute of play in the snow at the lower left
#define GROUND 808.
static const float SWAP130[10]={7,11,31,40,44.5,49.5,54,55.6,59.45,25.45};
/// Where the cub is along the snow
float place130(float t){return t<31.2?700:t<55.6?lerp(700,832,saturate((t-31.2)/8.6)):lerp(832,700,saturate((t-55.6)/3.75));}
/// The part of a piece near `pivot` turned by `a`, fading out towards `r`
V bend130(V q,V pivot,float r,float a){V d=q-pivot;float w=smoothstep(r,r*.35,length(d));return pivot+turn(d,a*w);}
void paint130(float4 f,float shade,inout C c){c=lerp(c,f.rgb*C(.80,.83,.95)*shade,f.a);}
/// The eyes shut over it for a moment
void shut130(V z,float4 at,float t,float shade,inout C c){
 float a=frac(t/3.7+.31),b=frac(t/8.3+.6);
 [branch]if(a<.045||b<.022)paint130(part(z,at.xy,at.zw,DOWN),shade,c);
}
/// One leg: the hip goes with the body, the sole stays where it is put; the fur between leans from one to the other
void leg130(V l,float4 at,V hipAt,V soleAt,V hip,V sole,float shade,inout C c){
 float h=(l.y-hip.y)/(sole.y-hip.y);
 V z=V(l.x-hip.x+hipAt.x-smoothstep(.05,.85,h)*(sole.x-hip.x-(soleAt.x-hipAt.x)),hipAt.y+h*(soleAt.y-hipAt.y));
 paint130(part(z,at.xy,at.zw,DOWN),shade,c);
}
/// Where the sole of a leg is, from the body: x, and how high it is lifted
V step130(float way,float len,float o){
 float f=frac(way/len+o);
 if(f<.7)return V(len*(.35-f),0);
 float u=(f-.7)/.3;return V(len*(-.35+.7*u*u*(3-2*u)),9*sin(3.14159*u));
}
/// Paw prints left on a walk from `x0`, towards `dir`; falling snow fills them
float prints130(V q,float t,float x0,float dir,float t0,float t1,float far_,float len){
 float a=0,lx=dir*(q.x-x0);
 [unroll]for(int k=0;k<2;k++){
  float o=k*.5,y=GROUND+(k==0?4:-11);
  float n=round((lx+35-.35*len)/len+o),way=(n-o)*len;
  if(way<-.5*len||way>far_)continue;
  float age=frac((t-t0-way/far_*(t1-t0))/60)*60;
  V d=V(lx+35-.35*len-way,q.y-y);
  a=max(a,glow(d*V(1,1.75),8.5)*smoothstep(0,.25,age)*smoothstep(16,7,age));
 }
 return a;
}
/// Snow thrown up where the cub moves fast; it hides the change from one way of lying to another
void puff130(V q,float t,inout C c){
 [unroll]for(int i=0;i<10;i++){
  float age=frac((t-SWAP130[i]+.10)/60)*60;
  [branch]if(age<1.1){
   float x=place130(SWAP130[i]);V o=q-V(x,GROUND-16);
   [branch]if(dot(o,o)<22000){
    [unroll]for(int k=0;k<14;k++){
     float r=rnd(V(k,i)),an=3.14159*(k+r)/14,sp=50+45*rnd(V(i,k+7)),go=1-exp(-age*5);
     V at=V(cos(an)*sp*go*1.25,-sin(an)*sp*go*.75+34*age*age+8*r);
     float fade=smoothstep(1.1,.25,age)*smoothstep(0,.08,age);
     c=lerp(c,C(.80,.84,.99),saturate(.85*fade*glow(o-at,2.5+4*r*(1-age*.5))));
    }
    c=lerp(c,C(.72,.77,.95),.42*smoothstep(.55,.08,age)*smoothstep(0,.06,age)*glow((o-V(0,-8))*V(.7,1),30));
   }
  }
 }
}
void bear130(V q,float t,inout C c){
 [branch]if(q.x<540||q.x>1010||q.y<580||q.y>860)return;
 // Its prints lie in the snow
 float pr=prints130(q,t,700,1,31.2,39.8,132,36)+prints130(q,t,832,-1,55.6,59.35,132,44);
 c*=1-.25*saturate(pr)*C(1,.95,.62);
 c+=.065*saturate(prints130(q-V(0,4.5),t,700,1,31.2,39.8,132,36)+prints130(q-V(0,4.5),t,832,-1,55.6,59.35,132,44)-pr);
 float X=place130(t),G=GROUND;
 int st=t<7?0:t<11?1:t<31?2:t<40?3:t<44.5?4:t<49.5?5:t<54?6:t<55.6?4:t<59.45?3:0;
 // Squash and stretch at every change, and a small hop to turn round
 float P=0;[unroll]for(int i=0;i<10;i++){float d=(t-SWAP130[i])/.17;P+=exp(-d*d);}
 float hop=saturate((t-24.55)/.9),lift=24*sin(3.14159*hop),turning=exp(-pow((t-25)/.12,2));
 float m=(t>25&&t<31)||(t>=55.6&&t<59.45)?-1:1;
 float crouch=exp(-pow((t-24.45)/.14,2))+exp(-pow((t-25.55)/.14,2));
 V squash=V(1+.13*P+.09*crouch-.20*turning,1-.21*P-.12*crouch+.03*turning);
 // The snow ball: put down, pushed along with the nose, and at last sunk into the snow
 float bx=(t<31?815:max(815,place130(min(t,40))+93))+15*smoothstep(39.6,41,t),gone=smoothstep(50,50.35,t);
 bool ball=t>=11&&t<57.5;
 // Soft blue shade under it and the ball, and the hollow it presses into the snow
 float wide=(st==3?60:st>=4?70:50);
 float sh=glow((q-V(X+(st==3?8:0)*m,G-3))*V(1,3.4),wide)*(1-.4*lift/24);
 if(ball)sh=max(sh,.8*glow((q-V(bx+4,G-1))*V(1,3),20)*(1-gone));
 c*=1-sh*C(.38,.31,.18);
 c+=.045*C(.8,.86,1)*glow((q-V(X,G+7))*V(1,5.5),wide);
 float ground=smoothstep(2.5,-2.5,q.y-G-1.8*sin(q.x*.21)-1.1*sin(q.x*.083+2));
 V o=(q-V(X,G))/squash;o.y+=lift;o.x*=m;
 float breathe=sin(T*2.3);
 C base=c;
 [branch]if(st==0){
  V z=o+SIT_G;z.y+=(1-smoothstep(40,SIT_G.y,z.y))*.9*breathe;
  // Pats its belly with one paw and the other
  float pat=smoothstep(1.2,1.7,t)*smoothstep(5.8,5.3,t);
  V w=z;w.y+=6.5*pat*max(0,sin(t*9))*smoothstep(19,6,length(z-SIT_PAWL));w.y+=6.5*pat*max(0,-sin(t*9))*smoothstep(19,6,length(z-SIT_PAWR));
  float tw=exp(-pow((frac(T/5.3)*5.3-1)/.09,2));
  w=bend130(w,SIT_EARL,17,.45*tw*sin(T*38));
  w=bend130(w,SIT_EARR,17,.45*exp(-pow((frac(T/7.1)*7.1-3)/.09,2))*sin(T*36));
  w=bend130(w,SIT_NECK,54,.07*sin(t*1.3)*smoothstep(SIT_NECK.y+14,SIT_NECK.y-12,z.y));
  paint130(part(w,float4(SITS_).xy,float4(SITS_).zw,DOWN),1,base);
  base=c;paint130(part(w,float4(SIT_).xy,float4(SIT_).zw,DOWN),1,base);
  shut130(w,float4(SITS_),t,1,base);
 }else if(st==1){
  V z=o+HOLD_G;
  // Lifts the ball to its nose and down again
  float up=smoothstep(8,8.7,t)*smoothstep(10.2,9.6,t);
  V w=z;w.y+=(8*up+2.2*sin(t*7)*smoothstep(8.8,9,t)*smoothstep(10,9.6,t))*smoothstep(34,14,length((z-HOLD_BALL)*V(.8,1)));
  w=bend130(w,HOLD_EARL,17,.4*exp(-pow((t-9.3)/.1,2))*sin(T*38));
  w=bend130(w,HOLD_NECK,58,(.06*sin(t*3.1))*smoothstep(HOLD_NECK.y+14,HOLD_NECK.y-12,z.y));
  paint130(part(w,float4(HOLD_).xy,float4(HOLD_).zw,DOWN),1,base);
  shut130(w,float4(HOLDS_),t,1,base);
 }else if(st==2){
  V z=o+LOOK_G;z.y+=(1-smoothstep(45,LOOK_G.y,z.y))*.9*breathe;
  // The head follows the owl where it really is
  float s=saturate((t-6)/34);V owl=V(1890-2130*s,246+347*sin(3.141593*s*s)+27*sin(10*s));
  float high=atan2(max(30,700-owl.y),max(1,m*(owl.x-X)));
  float a=clamp((high-.62)*.55,-.12,.34)*smoothstep(11,12.6,t)*smoothstep(31,29.5,t);
  V d=z-LOOK_NECK;float w_=smoothstep(14,-16,d.y+.18*d.x)*smoothstep(72,52,length(d));
  V w=LOOK_NECK+turn(d,a*w_);
  w=bend130(w,LOOK_EAR,17,.45*exp(-pow((frac(T/4.6)*4.6-2)/.09,2))*sin(T*37));
  paint130(part(w,float4(LOOK_).xy,float4(LOOK_).zw,DOWN),1,base);
  shut130(w,float4(LOOKS_),t,1,base);
 }else if(st==3){
  bool home=t>50;float len=home?44:36,way=home?saturate((t-55.6)/3.75)*132:saturate((t-31.2)/8.6)*132;
  float push=home?0:smoothstep(32.3,33.3,t),bob=1.6*abs(sin(6.28318*way/len)),going=home?1:smoothstep(31,31.4,t)*smoothstep(40.2,39.7,t);
  V l=V(o.x,o.y);
  [unroll]for(int k=0;k<4;k++){
   // far hind, far fore, then the body, near hind, near fore
   int j=k<2?k+2:k-2;bool fore=(j==1||j==3),farleg=j>=2;
   float ph=j*.25,hipx=fore?32:-35;V sp=step130(way,len,ph)*going;
   V hip=V(hipx+(farleg?7:0),-56-bob-(farleg?3:0)),sole=V(hipx+sp.x+(farleg?7:0),-(farleg?6:0)-sp.y);
   if(j==0){ // the tail and the body go in before the near legs
    V d=V(l.x+68,l.y+78+bob);paint130(part(turn(d,.25*sin(T*5.1))+TAIL_MID,float4(TAIL_).xy,float4(TAIL_).zw,DOWN),1,base);
    V b=l-V(0,-70-bob);b=turn(b,-.07*push);paint130(part(b+TRUNK_MID,float4(TRUNK_).xy,float4(TRUNK_).zw,DOWN),1,base);
   }
   float4 at=fore?(farleg?float4(LEGF2_):float4(LEGF_)):(farleg?float4(LEGB2_):float4(LEGB_));
   V hA=fore?(farleg?LEGF2_HIP:LEGF_HIP):(farleg?LEGB2_HIP:LEGB_HIP),sA=fore?(farleg?LEGF2_SOLE:LEGF_SOLE):(farleg?LEGB2_SOLE:LEGB_SOLE);
   leg130(l,at,hA,sA,hip,sole,farleg?.88:1,base);
  }
  // The head, held low while it pushes
  V neck=V(44+2*push,-80-bob+33*push);
  float nod=.05*sin(6.28318*way/len*2)+.30*push;
  V h=turn(l-neck,-nod)+HEAD_PIV;
  h=bend130(h,HEAD_EAR,17,.45*exp(-pow((frac(T/3.9)*3.9-1)/.09,2))*sin(T*37));
  paint130(part(h,float4(HEAD_).xy,float4(HEAD_).zw,DOWN),1,base);
  shut130(h,float4(HEADS_),t,1,base);
 }else if(st==4){
  V z=o+LIE_G;z.y+=(1-smoothstep(20,LIE_G.y,z.y))*1.3*breathe;
  V w=bend130(z,LIE_EARL,17,.45*exp(-pow((frac(T/3.1)*3.1-1)/.09,2))*sin(T*37));
  w=bend130(w,LIE_EARR,17,.45*exp(-pow((frac(T/4.7)*4.7-2)/.09,2))*sin(T*35));
  // Looks up a little and down again
  w.y+=3.5*sin(t*1.7)*smoothstep(75,110,z.x)*smoothstep(70,40,z.y);
  paint130(part(w,float4(LIE_).xy,float4(LIE_).zw,DOWN),1,base);
  shut130(w,float4(LIES_),t,1,base);
 }else if(st==5){
  // Rolls from side to side and waves its paws in turn
  V z=turn(o-V(0,-34),.085*sin(t*2.6))+V(0,-34)+BACK_G;
  float k=smoothstep(44.6,45.3,t)*smoothstep(49.5,49,t);
  V w=bend130(z,BACK_P1,30,.55*k*sin(t*5.3));
  w=bend130(w,BACK_P2,28,.55*k*sin(t*4.7+2));
  w=bend130(w,BACK_P3,25,.45*k*sin(t*5.9+4));
  w=bend130(w,BACK_P4,28,.45*k*sin(t*5.1+1));
  paint130(part(w,float4(BACK_).xy,float4(BACK_).zw,DOWN),1,base);
  shut130(w,float4(BACKS_),t,1,base);
 }else{
  float deep=.5-.5*cos((t-49.5)*TAU/2.25);
  V z=o+NAP_G;z.y+=(1-smoothstep(10,NAP_G.y,z.y))*2.6*deep;
  V w=bend130(z,NAP_EARL,17,.4*exp(-pow((t-52.4)/.1,2))*sin(T*37));
  paint130(part(w,float4(NAP_).xy,float4(NAP_).zw,DOWN),1,base);
 }
 c=lerp(c,base,ground);
 [branch]if(ball){
  [branch]if(t<50.35){
   V d=(q-V(bx,G-21))*(1+.5*gone);
   float4 f=part(turn(d,-(min(bx,926)-815)/19)+BALL_MID,float4(BALL_).xy,float4(BALL_).zw,DOWN);
   c=lerp(c,f.rgb*C(.82,.85,.97),f.a*(1-gone));
  }
  [branch]if(t>50){
   float fall=saturate((t-50)/.7),melt=smoothstep(51.5,57.3,t);
   // The low heap under the lumps spreads a little and sinks evenly into the snow
   float heap=glow((q-V(bx,G-4))*V(1,2.4),19+9*melt)*smoothstep(50,50.5,t)*(1-melt);
   c=lerp(c,C(.70,.74,.94),saturate(.85*heap));
   // Soft lumps of packed snow, no two alike, heaped one against another
   [branch]if(abs(q.x-bx)<48&&q.y>G-52&&q.y<G+10){
    V rough=V(N(q*.19),N(q*.19+7))-.5;float fine=N(q*.6);
    [unroll]for(int i=0;i<6;i++){
     float r=rnd(V(i,3)),r2=rnd(V(i,8));
     static const V REST[6]={V(-19,-3),V(-7,-9),V(6,-5),V(19,-2),V(1,-15),V(-11,1)};
     float R=(i==1||i==2?11:i==4?8:5+3*r)*(1-.35*melt);
     V rest=V(bx,G)+REST[i]*V(1,1-.75*melt)*V(1+.25*melt,1);
     V at=lerp(V(bx,G-21)+REST[i]*.4,rest,fall*(2-fall))-V(0,sin(3.14159*fall)*(7+10*r2));
     V d=(q-at)*V(.9,1.15)+rough*7;
     float cover=smoothstep(R+2.5,R-3.5,length(d))*smoothstep(50,50.25,t)*(1-smoothstep(53,57,t+r));
     float lit=saturate(.55-d.y/(2*R)+d.x/(4*R));
     c=lerp(c,lerp(C(.55,.60,.82),C(.84,.85,.95),lit)+.05*(fine-.5),.94*cover);
    }
   }
   float a=(t-50)/1.0;
   [branch]if(a<1){[unroll]for(int k=0;k<10;k++){
    float r=rnd(V(k,11)),an=3.14159*(k+r)/10;
    V at=V(bx,G-18)+V(cos(an)*34,-sin(an)*22)*(1-exp(-a*4))*(.6+.6*r)+V(0,24*a*a);
    c=lerp(c,C(.82,.86,1),.7*smoothstep(1,.3,a)*smoothstep(0,.1,a)*glow(q-at,2+2.5*r));
   }}
  }
 }
 // Little clouds of breath as it sleeps
 [branch]if(st==6){
  float a=frac((t-49.5)/2.25+.4);
  V at=V(X,G)+NAP_NOSE-NAP_G+V(6+22*a,2-16*a);
  c=lerp(c,C(.82,.86,1),.40*smoothstep(0,.2,a)*smoothstep(1,.45,a)*glow(q-at,4+10*a)*(.7+.6*N(q*.16+t))*smoothstep(50,50.6,t)*smoothstep(54,53.4,t));
 }
 puff130(q,t,c);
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
 [branch]if(q.y>580){
 c+=C(.39,.67,.88)*.05*smoothstep(660,790,q.y)*(.55+.45*sin(p.x*6-T*.37));
 bear130(q,t,c);
 LEAVESG(STALK,q,.044,.12,V(0,0))
 }
 PAINT(C(.95,.97,1),.56*snow(p*1.15+2));
 return c;
}
