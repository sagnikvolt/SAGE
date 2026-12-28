// name: Greenhouse Nap
// shelves: Calm, Nature
// day: Evening, Night
// effort: 255
// colours: 251f36 fff1df ffc27a b08fd0
// night: yes
// dial: 3
// clock: 0.235 0.27
// widgets: 0.24
// stamp: 11
#define FOCUS .72
static const float DOWN=588;
static const float4 LEAF_AT[21]={float4(1391,1372,67,65),float4(679,1372,43,80),float4(0,1464,62,59),float4(160,1464,42,56),float4(1282,1254,74,93),float4(1582,1254,75,87),float4(1194,1372,50,70),float4(882,1372,59,77),float4(332,1464,53,54),float4(430,1372,67,84),float4(64,1464,46,58),float4(1520,1372,58,62),float4(1358,1254,72,91),float4(362,1372,66,85),float4(1125,1372,67,72),float4(1432,1254,71,88),float4(724,1372,58,78),float4(562,1372,59,81),float4(1064,1372,59,74),float4(387,1464,45,54),float4(784,1372,52,78)};
static const float4 LEAF_ON[21]={float4(549,1,613,17),float4(524,29,563,37),float4(843,1,847,17),float4(831,29,837,37),float4(605,25,647,31),float4(872,49,877,66),float4(659,218,704,233),float4(831,174,837,197),float4(788,201,821,209),float4(546,116,607,160),float4(618,127,642,132),float4(571,210,624,233),float4(739,8,778,24),float4(662,51,699,62),float4(820,88,849,95),float4(665,146,704,159),float4(718,241,747,252),float4(615,256,647,267),float4(784,293,807,305),float4(698,350,721,289),float4(698,289,721,289)};
static const float4 IVY_AT[5]={float4(1003,936,59,177),float4(838,1372,42,78),float4(820,936,48,234),float4(870,936,65,232),float4(1146,936,38,153)};
static const float4 IVY_ON[5]={float4(1089,86,1135,92),float4(1154,131,1165,120),float4(1137,86,1162,92),float4(1183,86,1212,92),float4(1228,86,1246,92)};
static const float4 FERN_AT[8]={float4(598,1464,115,45),float4(1262,936,53,131),float4(937,936,64,187),float4(1317,936,83,107),float4(943,1372,119,75),float4(1186,936,74,143),float4(1064,936,80,154),float4(1182,1254,98,103)};
static const float4 FERN_ON[8]={float4(1322,3,1432,25),float4(1498,114,1528,118),float4(1599,105,1605,110),float4(1587,54,1590,60),float4(1321,41,1432,55),float4(1461,1,1512,12),float4(1516,34,1555,42),float4(1369,66,1462,75)};
static const float4 SIDE_AT[22]={float4(1628,1372,32,60),float4(865,1464,43,31),float4(834,1464,29,34),float4(1580,1372,46,61),float4(745,1464,52,39),float4(1460,1372,58,65),float4(1505,1254,75,88),float4(558,1464,38,49),float4(623,1372,54,81),float4(799,1464,33,37),float4(112,1464,46,57),float4(499,1372,61,83),float4(1288,1372,58,68),float4(471,1464,43,51),float4(516,1464,40,51),float4(204,1464,36,56),float4(715,1464,28,44),float4(434,1464,35,53),float4(1348,1372,41,66),float4(1246,1372,40,69),float4(1013,1464,22,25),float4(992,1464,19,26)};
static const float4 SIDE_ON[22]={float4(-6,199,14,228),float4(31,212,36,230),float4(24,234,36,240),float4(57,252,78,258),float4(78,241,83,261),float4(107,307,117,316),float4(30,320,79,335),float4(3,398,20,404),float4(-6,518,14,530),float4(52,528,76,531),float4(32,560,69,565),float4(16,600,68,608),float4(61,619,85,622),float4(88,592,108,597),float4(76,567,91,571),float4(91,536,100,543),float4(72,534,86,539),float4(177,604,205,609),float4(163,640,199,652),float4(201,621,212,625),float4(215,610,220,614),float4(219,629,221,634)};
#define REST1 V(0,936),V(430,316),DOWN
#define REST2 V(432,936),V(386,306),DOWN
#define LAMP V(1402,936),V(260,104),DOWN
#define EYES V(242,1464),V(88,56),DOWN
#define TAIL V(0,1372),V(360,90),DOWN
#define BODY V(1154,1254),V(26,104),DOWN
#define WING1 V(1037,1464),V(80,23),DOWN
#define WING2 V(910,1464),V(80,27),DOWN
#define PAGE V(0,1254),V(1152,116),DOWN
/// Everything happens in rounds of 72 seconds. Three gusts of wind go through the room in each: they swing the leaves, bend the
/// flame and turn the page.
static const float ROUND=72;
static const float GUSTS[3]={10,28,60};
float now(){return frac(T/ROUND)*ROUND;}
float gust(float t){float a=0;[unroll]for(int i=0;i<3;i++){float d=t-GUSTS[i];a+=smoothstep(-1.6,.2,d)*smoothstep(5,.6,d);}return a;}
V stalks(V u){return grow(u,V(.043,.76),V(.034,.28),.0050,.4)+grow(u,V(.126,.76),V(.026,.18),.0044,1.1);}
V move(V u){
 V a=u*0;
 // Foxgloves and hydrangeas by the door
 a+=stalks(u);
 a+=grow(u,V(.965,.56),V(.040,.17),.0016,3.0);
 // The cat breathes; its ear feels the dragonfly
 a+=breath(u,V(.640,.590),V(.055,.075),.0050,4.4);
 float t=now(),ear=smoothstep(32,32.6,t)*smoothstep(41,40,t);
 a.x+=zone(u,V(.573,.553),V(.011,.018))*(.0014*sin(T*21)*pow(saturate(sin(T*.47)),40)+.0026*ear*sin(T*24)*pow(saturate(sin(T*2.6)),10));
 // Wet stones outside mirror the lamp
 a+=ripple(u,.62,.0016)*zone(u,V(.213,.76),V(.040,.15));
 return a;
}
/// How far a stem has swung at this height, in points
V stem(V q,float blow){float y=saturate(q.y/400);return V(y*(9*wind(.3+q.x*.0006,T*1.15-2.0*y)+5*blow*sin(T*2.3-2.4*y)),0);}
/// Hanging things: each on its own, with its own time. Those in front come last.
void plants(V q,inout C c,float blow){
 int i;
 [branch]if(q.x<960){
  float4 r=part(q-stem(q,blow)-V(520,-6),REST1);c=lerp(c,r.rgb,r.a);
  [loop]for(i=0;i<21;i++){
   float4 at=LEAF_AT[i],on=LEAF_ON[i];V m=q-on.xy;
   [branch]if(m.x>-26&&m.y>-22&&m.x<at.z+26&&m.y<at.w+22){
    float k=(i==19?20:i)*2.399;V d=q-stem(on.zw,blow)-on.zw;
    // It swings on its stem, turns its face to us and away, and trembles in a gust
    float swing=.17*wind(k,T*1.5)+.07*sin(T*(2.1+.5*frac(k))+k)+blow*(.16*sin(T*(4.2+frac(k*1.7))+k)+.05*sin(T*11+k*3));
    float face=.5+.5*sin(T*(.75+.35*frac(k*.7))+k*1.9),flat=1-.20*face-.12*blow*(.5+.5*sin(T*5.1+k));
    d=turn(d,swing);d.x/=flat;d.y/=1-.05*face;
    float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);
    f.rgb*=1.07-.20*face+.10*saturate(swing*3);
    c=lerp(c,f.rgb,f.a);
   }
  }
 }else{
  [branch]if(q.x<1290){
   [loop]for(i=0;i<5;i++){
    float4 at=IVY_AT[i],on=IVY_ON[i];V m=q-on.xy;
    [branch]if(m.x>-22&&m.x<at.z+22&&m.y>-2&&m.y<at.w+6){
     // A string swings like a chain, its end last; its small leaves shiver
     float y=m.y/220,k=i*1.7;
     m.x-=y*(13*wind(k,T*1.25-1.7*y)+blow*9*sin(T*2.9-2.6*y+k))+2.2*y*sin(T*2.2-5*y+k);
     V cell=floor(q/13);float s=rnd(cell+i)*6.28;m+=min(1,y*4)*(.5+blow)*.9*V(sin(T*3.1+s),cos(T*2.7+s))*smoothstep(.5,.2,max(abs(frac(q.x/13)-.5),abs(frac(q.y/13)-.5)));
     float4 f=part(m,at.xy,at.zw,DOWN);c=lerp(c,f.rgb,f.a);
    }
   }
  }else{
   C lamp=c;
   float4 r=part(q-.35*stem(q,blow)-V(1284,-6),REST2);c=lerp(c,r.rgb,r.a);
   [loop]for(i=0;i<8;i++){
    float4 at=FERN_AT[i],on=FERN_ON[i];V m=q-on.xy;
    [branch]if(m.x>-26&&m.y>-26&&m.x<at.z+26&&m.y<at.w+26){
     // A frond nods from where it grows, its tip more and later
     V d=q-on.zw;float l=length(d)/170,k=i*1.9;
     d=turn(d,(.05+.11*l)*(wind(k,T*1.2-1.5*l)+.5*sin(T*1.7+k-2*l))+blow*.10*l*sin(T*4.4-3*l+k));
     float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);f.rgb*=1+.10*sin(T*1.3+k-3*l);c=lerp(c,f.rgb,f.a);
    }
   }
   c=lerp(c,lamp,part(q-V(1300,146),LAMP).a);
   c=lerp(c,lamp,smoothstep(248,250,q.y)*step(q.x,1465));
  }
 }
}
/// Vine leaves at the left, and the bells of the foxgloves, which go with their stalks
void side(V q,inout C c,float blow){
 [loop]for(int i=0;i<22;i++){
  float4 at=SIDE_AT[i],on=SIDE_ON[i];V m=q-on.xy;
  [branch]if(m.x>-18&&m.y>-16&&m.x<at.z+18&&m.y<at.w+16){
   float k=i*2.399;V d=q-on.zw;if(i>8)d+=stalks(on.zw/V(1664,936))*V(1664,936);
   float swing=(i>8?.10:.12)*wind(k,T*1.4)+.045*sin(T*(2.3+.5*frac(k))+k)+blow*(.09*sin(T*(4.4+frac(k*1.7))+k));
   float face=.5+.5*sin(T*(.8+.35*frac(k*.7))+k*1.9);
   d=turn(d,swing);d.x/=1-(i>8?.07:.13)*face;
   float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);f.rgb*=1.05-.13*face;c=lerp(c,f.rgb,f.a);
  }
 }
}
/// Page `n` of the diary, `u` from left to right and from its top down
C diary(V u,int n){u=clamp(u,.012,.988);return part(V(u.x*192+192*n,2+u.y*112),PAGE).rgb/C(.965,.894,.769);}
/// The arch of an open page, `u` from the fold outwards
float arch(float u){return pow(max(u,.0001),.4)*(1-u);}
void book(V q,inout C c,float t,float f){
 [branch]if(q.x<1175||q.x>1560||q.y<520||q.y>750)return;
 int k=t<GUSTS[0]?0:t<GUSTS[1]?1:t<GUSTS[2]?2:3;             // how many pages have been turned
 float since=k?t-GUSTS[k-1]:9,turned=smoothstep(0,1,saturate(since/1.9));
 // Before the page goes over, the wind lifts it once or twice
 float next=k<3?GUSTS[k]-t:9,lift=.30*smoothstep(2.4,1.9,next)*smoothstep(1.2,1.7,next)+.42*smoothstep(1.1,.6,next)*smoothstep(0,.35,next)
  +.10*pow(saturate(sin(T*.53)),12)*step(3,next)*step(3,since);
 bool over=turned<1;float phi=over?turned*3.14159:lift;int s=(k+(over?2:0))%3,b=over?(s+0)%3:k%3;
 if(over)b=(k+2)%3;int a=k%3;                                // before and after
 V m=q-V(1399,659);bool right=q.x>1366-.97*(q.y-693);
 // The two pages that lie flat
 float v=.5,u=.5;
 [unroll]for(int i=0;i<4;i++){
  float hop=right?lerp(28,40,v):lerp(38,42,v),w=right?lerp(133,154,v):lerp(112,143,v);
  u=saturate((right?1:-1)*(m.x+66*v)/w);
  v=(m.y+hop*arch(u)-(right?12:lerp(-19,-26,v))*u)/68;
 }
 float w0=right?lerp(133,154,v):lerp(112,143,v),u0=(right?1:-1)*(m.x+66*v)/w0;
 float in_=smoothstep(.0,.02,v)*smoothstep(1,.98,v)*smoothstep(1.0,.985,u0)*step(0,u0);
 [branch]if(in_>0){
  int n=right?((over||lift>.02)?((over?a:(k+1)%3)*2+1):a*2+1):(over?b:a)*2;
  C ink_=diary(V(right?u0:1-u0,v),n);
  // The page above throws its shadow
  float dark=right?.30*smoothstep(1.2,.0,phi)*step(.02,phi)*(1-smoothstep(.9,1,u0)*.5):.30*smoothstep(2.0,3.0,phi)*step(phi,3.13);
  c*=lerp(1,ink_,in_*.92)*(1-dark*in_);
 }
 // The page that is turning
 [branch]if(phi>.02&&phi<3.13){
  float cs=cos(phi),sn=sin(phi);v=.5;u=.5;float det=1;
  [unroll]for(int j=0;j<6;j++){
   float g=phi-.55*sn*(u-.35),x=cos(g),y=abs(x)*(x>0?12:-22)-118*sin(g),l=x>0?lerp(133,154,v):lerp(112,143,v),hop=(x>0?lerp(28,40,v):lerp(38,42,v))*arch(saturate(u))*abs(cs);
   // m = v*(-66,68) + u*(l*x,y) - (0,hop)
   V z=V(m.x,m.y+hop),e=V(l*x,y);det=-66*e.y-68*e.x;det=abs(det)<500?(det<0?-500:500):det;
   v=lerp(v,clamp((z.x*e.y-z.y*e.x)/det,-.3,1.3),.8);u=lerp(u,clamp((-66*z.y-68*z.x)/det,-.3,1.3),.8);
  }
  float on=smoothstep(.0,.02,v)*smoothstep(1,.98,v)*smoothstep(1,.985,u)*smoothstep(-.01,.005,u);
  // Where the page is seen from its edge there are no true answers: leave those out
  {float g=phi-.55*sn*(u-.35),x=cos(g);V r=V(-66*v+u*(x>0?lerp(133,154,v):lerp(112,143,v))*x,68*v+u*(abs(x)*(x>0?12:-22)-118*sin(g))-(x>0?lerp(28,40,v):lerp(38,42,v))*arch(saturate(u))*abs(cs))-m;on*=smoothstep(3,1.5,length(r));}
  bool front=det<0;                                          // we still see the page that lay at the right
  int n=front?(over?b:a)*2+1:(over?a:(k+1)%3)*2;
  C paper=diary(V(front?u:1-u,v),n)*C(.985,.86,.68)*lerp(.70,1.02,abs(cs))*(front?1:lerp(1,.93,sn))*(1+.06*f*(1-u));
  c=lerp(c,paper,on);
 }
}
/// Where the dragonfly is. It sits on a leaf, on the diary, on the cat, on the lamp and on the table, then it is off again.
static const float4 STOP[7]={float4(-90,330,0,1.5),float4(708,176,6,16),float4(1446,688,20,25.9),float4(921,520,32,40.3),float4(1392,154,45,53.5),float4(1597,716,57.5,66.5),float4(1790,240,71.5,73)};
static const float LOOK[7]={1.6,.5,-.8,3.0,-1.2,-.7,1.2};
V fly(float t,float blow,out float sit,out float look){
 int i=0;[unroll]for(int j=1;j<7;j++)if(t>=STOP[j-1].w)i=j;
 // On its way to stop i, or there
 float4 to=STOP[i],from=STOP[max(0,i-1)];float x=saturate((t-from.w)/max(to.z-from.w,.1));
 if(i==0){x=1;}
 float e=x*x*(3-2*x);V d=to.xy-from.xy;
 V p=lerp(from.xy,to.xy,e);float air=smoothstep(0,.10,x)*smoothstep(1,.86,x);
 // An arc, with short stops and darts as dragonflies do
 p+=air*(V(0,-95)*sin(x*3.14159)+V(34*sin(t*2.1+i),22*sin(t*3.3+i*2))+V(3*sin(t*9),4*sin(t*7.3)));
 sit=(i>0&&i<6)?smoothstep(.97,1,x):0;
 float dir=atan2(d.x,-d.y+90*cos(x*3.14159)*2);look=lerp(dir+.35*sin(t*2.1),LOOK[i],smoothstep(.62,1,x));
 look=lerp(LOOK[max(0,i-1)],look,smoothstep(0,.32,x));
 if(i==1)p+=stem(V(704,160),blow)*smoothstep(.9,1,x);
 return p;
}
void dragonfly(V q,inout C c,float t,float blow){
 float sit,look;V at=fly(t,blow,sit,look),d=q-at;
 [branch]if(dot(d,d)<120*120){
  // Its shadow on what it sits on
  V h=turn(d-V(5,7)*(1+3*(1-sit)),-look);c*=1-sit*.34*max(glow((h-V(0,8))*V(4.5,1),30),.8*glow((h+V(0,6))*V(1,3.2),44));
  d=turn(d,-look)/1.2;d.y/=lerp(1,.90,sit);
  // Flying, its wings are a blur; sitting, it lifts them slowly now and then
  float beat=lerp(.45+.55*abs(sin(t*37)),1-.42*pow(saturate(sin(t*1.7)),6)-.25*blow*(.5+.5*sin(t*23)),sit);
  V w=V(abs(d.x)-2,d.y+13);
  [unroll]for(int k=0;k<2;k++){
   float a=k?-.10:.02;V z=turn(V(w.x/beat,w.y-(k?6:0)),a+(1-sit)*.10*sin(t*37+k*1.6));
   float4 f;z*=80/57.;
   if(k)f=part(z+V(2.5,5.3),WING2);else f=part(z+V(2.5,18.2),WING1);
   f.a*=lerp(.62,.88,sit);c=lerp(c,f.rgb*1.05+.08*pow(saturate(sin(d.x*.12+T*1.3)),8),f.a);
  }
  float4 b=part(V(d.x+3.2*sin(d.y*.05+T*1.7)*smoothstep(0,50,d.y)*.5,d.y+27)*104/80.+V(13,0),BODY);
  c=lerp(c,b.rgb*1.12,b.a);
 }
}
/// The tail, bent as an arc from where it grows; at rest it lies in front of the paws
void tail(V q,inout C c,float t){
 [branch]if(q.x<800||q.x>1150||q.y<380||q.y>665)return;
 // It wakes a little before, then waves four times, whipping up over the head
 float up=smoothstep(37.6,38.7,t)*smoothstep(45.5,43,t),beat=sin((t-38.2)*3.6);
 float idle=.5+.5*sin(T*.7),tip=pow(saturate(sin(T*.31)),10);
 float a0=lerp(-.27+.01*idle,.17+.13*beat,up),bend=lerp(.25+.03*idle+.16*tip*(.5+.5*sin(T*2.4)),.86+.38*sin((t-38.2)*3.6-.9),up),k=max(bend,.04)/285;
 V o=V(1121,592),w=V(o.x-q.x,o.y-q.y)-V(-sin(a0),cos(a0))/k;
 float s=(atan2(w.x,-w.y)-a0)/k,v=1/k-length(w);
 [branch]if(s>0&&s<290&&abs(v)<40){
  float4 f=part(V((290-s)/290*360,45-v*1.24),TAIL);
  // Under it, its shadow
  f.a*=smoothstep(2,34,s);f.rgb=lerp(f.rgb,C(.80,.44,.17),.22)*C(1,1.10,1.05)*lerp(.86,1.02,smoothstep(-16,8,v));
  c=lerp(c,f.rgb,f.a);
 }
}
/// How far the cat has its eyes open
float eyes(float t){
 float a=smoothstep(33.6,35.2,t)*smoothstep(48.5,46.6,t),b=.55*smoothstep(61.5,62.6,t)*smoothstep(66,64.6,t);
 a*=1-smoothstep(.16,.05,abs(t-36.6))-smoothstep(.16,.05,abs(t-42.2))-smoothstep(.16,.05,abs(t-45.0));
 return max(a,b);
}
C life(V u,V p,C c){
 V q=u*V(1664,936);float t=now(),blow=gust(t);
 // Not on the leaves in front, whose shade is blue as well
 float glass=cool(c)*(1-.8*zone(u,V(.60,.0),V(.12,.20)))*smoothstep(.72,.60,u.y+.35*smoothstep(.16,.05,u.x))*smoothstep(.86,.80,u.x);
 c+=glass*(.16*rain(p)+.17*beads(p+.3))*C(.80,.84,1);
 // The candle: the flame leans away from the wind, gets small, and rises again
 float calm=1-.55*blow*(.7+.3*sin(T*7)),f=calm*(1+.13*sin(T*4.3)+.09*sin(T*7.9+1)+.08*sin(T*12.7+2));
 {
  V d=(q-V(1467,583))*V(1,-1);float high=max(6,27*f),y=d.y/high;
  [branch]if(abs(d.x)<90&&d.y>-75&&d.y<60){
   // Light in the glass: each facet flickers in its own time
   V cell=q/V(9,14);float facet=N(cell+V(0,T*1.6))*.6+N(cell*1.9-V(T*.8,0))*.4;
   float in_=smoothstep(49,44,abs(d.x))*smoothstep(47,38,d.y)*smoothstep(-60,-48,d.y);
   c+=in_*f*C(1,.50,.12)*(.50*glow(d+V(0,6),36)*(.30+facet)+.14)*(.25+light(c));
   float lean=(9*blow*(1+.3*sin(T*9))+2.2*wind(3,T*2.2))*y*y+1.1*sin(T*8-y*5)*y;
   float x=abs(d.x-lean)/(6.6*lerp(1,.8,blow)),wide=sqrt(saturate(y+.03))*1.55*(1-saturate(y))+.02;
   float body=smoothstep(wide+.16,wide-.22,x)*step(-.05,y)*smoothstep(1.03,.9,y),core=smoothstep(wide*.72+.1,wide*.4-.1,x)*smoothstep(.95,.55,y);
   c+=C(1,.62,.20)*.55*glow((d-V(lean*.5,high*.45))*V(1.2,1),19)*f;
   PAINT(lerp(C(1,.66,.18),C(1,.97,.80),core)*lerp(C(.55,.62,1),1,smoothstep(-.02,.20,y)),body*.96);
  }
 }
 // Its light on the book, the cup and the jug
 c*=1+.24*(f-.85)*glow((u-V(.888,.665))*V(1.777,1),.13);
 book(q,c,t,f);
 // The cat looks up, and its tail gets to work
 float open=eyes(t);
 [branch]if(open>.02&&abs(q.x-928)<44&&abs(q.y-576)<28){
  float4 e=part(q-V(884,548),EYES);float mid=q.x<930?584.5-.06*(q.x-912):572-.55*(q.x-948),half_=16*open;
  c=lerp(c,e.rgb,e.a*smoothstep(half_+1.5,half_-1.5,abs(q.y-mid)));
 }
 [branch]if(q.y<420&&q.x>510)plants(q,c,blow);
 [branch]if(q.x<260&&q.y>180&&q.y<725)side(q,c,blow);
 tail(q,c,t);
 // The chain of lights
 c+=(bulb(u,V(.094,.041),1)+bulb(u,V(.133,.024),2)+bulb(u,V(.101,.098),3))*.5
   +bulb(u,V(.555,.168),4)+bulb(u,V(.603,.248),5)+bulb(u,V(.645,.214),6)
   +bulb(u,V(.613,.125),7)+bulb(u,V(.663,.135),8)+bulb(u,V(.761,.142),9)+bulb(u,V(.825,.143),10);
 // The lamp above the book, and the lantern in the garden
 c+=C(1,.55,.20)*.12*glow((u-V(.882,.612))*V(1.777,1),.12)*f;
 c+=C(1,.72,.40)*.075*glow((u-V(.835,.52))*V(1.5,1),.20)*flame(2,0);
 c+=C(1,.60,.25)*.26*glow((u-V(.211,.496))*V(1.777,1),.035)*flame(3,.4);
 c+=C(1,.62,.30)*.35*glints(u,.60)*zone(u,V(.215,.80),V(.050,.22))*light(c);
 // Tea; the wind takes the steam away
 V k=(u-V(.932,.632))*V(1.777,1);k.x+=blow*k.y*.9;
 c+=.22*C(1,.93,.84)*(steam(k,0)+.6*steam(k+V(.014,0),2));
 dragonfly(q,c,t,blow);
 // Dust in the warm light
 c+=C(1,.80,.5)*.30*sparks(p,9)*zone(u,V(.80,.50),V(.22,.38));
 return c;
}
