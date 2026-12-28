// name: First Snow
// shelves: Nature, Calm
// day: Morning, Evening
// effort: 190
// colours: fff3f2 4a2c40 a8453a e7a6b6
// night: no
// dial: 1
// clock: 0.815 0.20
// widgets: 0.82
// stamp: 11
#define FOCUS .40
static const float DOWN=1108;
#define EARS 2
static const float4 EAR_AT[2]={float4(922,1478,128,144),float4(1052,1478,139,137)};
static const float4 EAR_ON[2]={float4(528,307,598,436),float4(347,409,425,500)};
#define TWIGS 10
static const float4 TWIG_AT[10]={float4(752,936,201,287),float4(955,936,174,223),float4(1131,936,205,189),float4(1338,936,201,158),float4(203,1960,191,73),float4(1285,1478,79,102),float4(1465,1478,171,83),float4(1541,936,118,131),float4(396,1960,59,47),float4(457,1960,47,46)};
static const float4 TWIG_ON[10]={float4(-6,368,0,650),float4(860,471,862,690),float4(1058,550,1130,728),float4(1469,514,1560,668),float4(1451,757,1478,824),float4(1405,717,1420,812),float4(933,801,975,876),float4(1096,811,1120,930),float4(1136,751,1145,792),float4(1357,737,1352,780)};
static const int TWIG_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,2,3,3,3,3,3,3,3,3,3,3,3,3,3,3,4,5,6,6,6,6,6,6,7,8,9,9,9,10,11,12,13,14,15,15,15,15,15,15,16,18,20,21,22,23,24,25,26,27,28,28,28,28,28,28,29,31,34,36,38,41,43,44,44,44,44,44,44,44,44,44,45,47,51,54,56,59,61,62,62,62,62,62,62,62,62,62,63,64,66,67,67,69,71,72};
static const int TWIG_IN[72]={0,0,0,0,0,0,1,1,1,3,3,3,0,0,0,1,1,2,1,2,2,2,3,3,3,0,0,0,1,1,2,1,2,8,2,8,2,9,3,5,9,3,5,3,6,2,6,2,6,7,8,2,7,8,2,9,4,5,9,4,5,4,6,6,6,7,7,4,5,4,5,4};
#define TREE V(0,1478),V(920,480),DOWN
#define TREE_ 0,1478,920,480
#define FOX V(0,936),V(750,540),DOWN
#define FOX_ 0,936,750,540
#define EYE V(1193,1478),V(90,115),DOWN
#define EYE_ 1193,1478,90,115
#define ROBIN_SIT V(114,1960),V(87,76),DOWN
#define ROBIN_SIT_ 114,1960,87,76
#define ROBIN_UP V(1366,1478),V(97,98),DOWN
#define ROBIN_UP_ 1366,1478,97,98
#define ROBIN_DOWN V(0,1960),V(112,82),DOWN
#define ROBIN_DOWN_ 0,1960,112,82
/// Rounds of 62 seconds: a robin comes to the branch, snow slips down onto the sleeping fox, and one eye opens to see who it was.
float now(){return frac(T/62)*62;}
float gust(){return pow(saturate(sin(T*.27)),6)+.6*pow(saturate(sin(T*.43+2)),8);}
/// How far the end of the branch is pressed down: by the bird, and it springs when the snow or the bird leaves it
float press(float t){
 float a=smoothstep(10.9,11.2,t)*smoothstep(29.05,28.9,t);
 return 15*a+9*exp(-max(t-11.1,0)*1.5)*sin((t-11.1)*8)*step(11.1,t)-6*smoothstep(18,18.2,t)*a+8*exp(-max(t-18.1,0)*1.4)*cos((t-18.1)*7)*step(18.1,t)*a-15*exp(-max(t-29,0)*1.1)*sin((t-29)*7)*step(29,t);
}
/// How the tree bends at a place: not at the trunk, more and more towards the ends
V bend(V q){float h=saturate((q.x-540)/480),w=h*h*(5*wind(.4+q.x*.0012,T*.8)+8*gust()*sin(T*2.1-h));w*=smoothstep(-5,110,q.y);return V(.18*w,-w-h*h*press(now())*smoothstep(35,200,q.y)*smoothstep(420,120,q.y+.25*(1050-q.x)));}
V move(V u){return u*0;}
float ear(int i,float t){float hit=i==0?18.9:19.15,a=step(hit,t)*exp(-max(t-hit,0)*2.2)*sin((t-hit)*24)*.24;return a+.13*pow(saturate(sin(T*.39+1+i*2.4)),40)*sin(T*19)+.02*sin(T*.8+i);}
/// The robin: from the right to the end of the branch, a few hops along it, and away
void robin(V q,inout C c,float t){
 [branch]if(t<7.5||t>33)return;
 static const float HOPS[3]={13.6,15.0,23.4};
 float x=1016;[unroll]for(int i=0;i<3;i++)x+=(i<2?-17:20)*smoothstep(HOPS[i],HOPS[i]+.22,t);
 float jump=0;[unroll]for(int k=0;k<3;k++){float h=saturate((t-HOPS[k])/.22);jump+=9*4*h*(1-h);}
 V sit=V(x,217-.30*(1016-x));sit-=bend(sit);
 float come=smoothstep(7.5,11,t),go=smoothstep(28.9,33,t);bool air=t<10.95||t>28.95;
 V at=t<11?lerp(V(1760,60),sit,1-pow(1-come,1.4))+V(0,46*sin(3.1416*come)):lerp(sit,V(1790,20),go*go)-V(0,30*sin(3.1416*go));
 V d=q-at;[branch]if(dot(d,d)>110*110)return;
 bool right=t>28.6||(t>22.6&&t<27.4);if(right)d.x=-d.x;C tone=C(.94,.86,.92);
 if(!air){
  d.y+=jump;float bow=.22*smoothstep(16.8,17.1,t)*smoothstep(18.6,18.2,t)+.10*sin(floor(t*1.3)*2.4),tail=smoothstep(12,34,d.x)*3*pow(saturate(sin(t*2.7)),8);
  c*=1-.40*glow((d-V(0,1+jump))*V(1,3.2),17);d.y+=tail;d=turn(d,bow);d.y/=1+.02*sin(t*5);
  float4 f=part(d+V(36,73),ROBIN_SIT);
  float lid=smoothstep(.08,.03,abs(frac(t/2.9)-.5)*2.9);f.rgb=lerp(f.rgb,ink(0x7a5548),lid*smoothstep(3.6,2.6,length(d-V(-22,-61))));c=lerp(c,f.rgb*tone,f.a);
 }else{
  float beat=sin(t*34);d=turn(d,t<11?.10-.35*smoothstep(10.2,10.9,t):-.12);
  float4 f=beat>0?part((d+V(34,82))*1.0,ROBIN_UP):part(d+V(42,56),ROBIN_DOWN);c=lerp(c,f.rgb*tone,f.a);
 }
}
/// Lumps of snow that slip from the branch: they fall, break on the fur and leave some dust
void lumps(V q,inout C c,float t){
 [branch]if(t<18||t>23||q.x<520||q.x>1080||q.y<150)return;
 [loop]for(int i=0;i<11;i++){
  float r=rnd(V(i,3)),s=rnd(V(i,8)),f=max(t-18.05-.5*r,0);V a=V(690+ (i<7?80*r-52:250*s+40),i<7?238:215)+V((r-.5)*26*f,0);
  float ground=i<7?365+60*s+.25*abs(a.x-640):640,y=a.y+470*f*f;float size=(i<7?11:7)*(.5+.7*s);
  if(f>0&&y<ground){V d=(q-V(a.x,y))/V(1,1.25);float n=length(d)+.9*sin(atan2(d.y,d.x)*3+i*2);PAINT(lerp(ink(0xfffafd),ink(0xd9b8d6),saturate((d.x+d.y)/size*.5+.3)),smoothstep(size,size-2.5,n));}
  else if(f>0){float g=f-sqrt(max(ground-a.y,0)/470);V d=q-V(a.x,ground);
   [unroll]for(int k=0;k<4;k++){float z=rnd(V(i*4+k,5));V e=d-V((z-.5)*110*g,-(50+60*frac(z*7))*g+170*g*g);PAINT(ink(0xfff6fb),smoothstep(size*.36,size*.36-1.8,length(e))*smoothstep(.75,.35,g));}
   PAINT(ink(0xfff3fa),.65*glow(d*V(1,1.5),12+38*g)*smoothstep(.9,.05,g));}
 }
}
C life(V u,V p,C c){
 V k=V(1.777,1),q=u*V(1664,936);float t=now();
 // The cabin: a warm window, and smoke that drifts off
 V w=(u-V(.841,.478))*k;float fire=1+.10*sin(T*3.1+2*sin(T*1.3))+.07*sin(T*7.3+1.4*sin(T*2.1))+.08*sin(T*1.1);
 c+=C(1,.60,.24)*(.36*glow(w,.020)+.15*glow(w,.075))*fire;
 V o=u-V(.853,.405);float y=-o.y,x=o.x+.030*y*sin(y*17-T*.5)-.22*y*y;
 [branch]if(y>0&&y<.32)PAINT(C(1,.95,.97),.55*exp(-pow(abs(x)/(.004+.075*max(y,0)),2))*smoothstep(0,.02,y)*smoothstep(.32,.05,y)*(.6+.4*N(V(x*60,y*22+T*.6))));
 // Mist between the far trees; snow that sparkles where it lies
 float far=smoothstep(.55,.68,u.x)*smoothstep(.12,.32,u.y)*smoothstep(.62,.48,u.y);
 PAINT(ink(0xf6c6da),.36*far*smoothstep(.42,.75,mist(p*V(2,6)+V(T*.025,0))));
 float lies=smoothstep(.70,.80,min(c.r,c.b))*smoothstep(.5,.65,u.y);c+=lies*.55*gleam(p,120);
 // Snow far away
 PAINT(C(1,.985,1),.55*snow(p*1.7+4)*smoothstep(.35,.6,u.x));
 // The tree bends as one, its ends most, and gives way under the robin
 [branch]if(q.x>500&&q.y<500){V b=q+bend(q)-V(500,0);b.y=max(b.y,2);float4 f=part(b,TREE);c=lerp(c,f.rgb,f.a);}
 // The fox: its ribs rise, fur and ears with them
 [branch]if(q.x>120&&q.x<910&&q.y>290&&q.y<880){
  float in_=.5-.5*cos(T*TAU/5.2),big_=exp(-dot((q-V(400,560))/V(270,210),(q-V(400,560))/V(270,210)));
  float flinch=step(18.9,t)*exp(-max(t-18.9,0)*3)*sin((t-18.9)*15);
  V c0=V(500,810),d=(q-c0)/(1+V(.010,.024)*in_*V(1,1)+.010*in_*big_)+c0;d.y-=2.2*flinch*exp(-dot((q-V(600,470))/160,(q-V(600,470))/160));
  // The tip of the tail over the nose is drawn a little closer in the cold
  float tip=exp(-dot((d-V(690,640))/V(95,85),(d-V(690,640))/V(95,85)));d.y+=tip*(3.0*(.5-.5*cos(T*TAU/5.2-.8))+4*pow(saturate(sin(T*.33)),12)*sin(T*2.6));
  float4 f=part(d-V(140,320),FOX);C l=f.rgb;
  // The eye that opens
  float open=smoothstep(20.4,20.9,t)*smoothstep(27.6,26.6,t);open*=1-.95*smoothstep(.13,.05,abs(t-23.2));
  V e=d-V(605,485);[branch]if(open>0&&e.x>2&&e.y>2&&e.x<88&&e.y<113){float4 a=part(e,EYE);l=lerp(l,a.rgb,a.a*smoothstep(0,.35,open));}
  c=lerp(c,l,f.a);
  [unroll]for(int i=1;i>=0;i--){float4 at=EAR_AT[i],on=EAR_ON[i];V m=turn(d-on.zw,ear(i,t));float4 g=part(m+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,g.rgb,g.a);}
  // Its breath in the cold
  float out_=frac(T/5.2+.42);V b=q-V(668+46*out_,652-34*out_);PAINT(C(1,.96,.98),.42*glow(b,9+30*out_)*smoothstep(0,.12,out_)*smoothstep(.62,.18,out_)*(.6+.6*N(q*.05+T*.3)));
 }
 // Twigs and dry grass, each on its own foot
 {
  float blow=gust();
  [loop]for(int i=0;i<TWIGS;i++){
   float4 at=TWIG_AT[i],on=TWIG_ON[i];V m=q-on.xy;
   [branch]if(m.x>-14&&m.x<at.z+14&&m.y>-8&&m.y<at.w+4){
    V d=q-on.zw;float l=saturate(length(d)/200),n=i*2.1;d=turn(d,l*(.15*wind(n,T*1.2-l)+.03*sin(T*2.6+n)+.13*blow*sin(T*3.6-2*l+n)));
    float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb,f.a);
   }
  }
 }
 lumps(q,c,t);robin(q,c,t);
 PAINT(C(1,.985,1),.80*snow(p)*(1-.45*zone(u,V(.36,.60),V(.10,.14))));
 return c;
}
