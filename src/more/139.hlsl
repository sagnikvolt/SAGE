// name: Carousel Night
// shelves: City lights, Adventure
// day: Night, Evening
// effort: 149
// colours: 1c1433 fff0dc ffb347 d9485c
// night: yes
// dial: 4
// clock: 0.180 0.160
// widgets: 0.165
// stamp: 10
#define FOCUS .68
// The sheet (team/layers/make139.py): the empty scene, the horse's nine views, one period of the roof's trim and one of the platform's rim
static const float DOWN=240;
static const float SIXTH=TAU/6;

/// The horse in nine views in the sheet (make139.py prints these): from behind over side on to facing us, every 22.5 degrees.
/// x in the sheet, width, the saddle in it; and how far each reaches left and right of its saddle
static const float3 VIEW[9]={float3(0,92,44.4),float3(92,114,61.0),float3(206,171,105.3),float3(377,223,122.0),float3(600,277,142.3),float3(877,259,126.4),float3(1136,212,94.2),float3(1348,169,78.7),float3(1517,106,53.1)};
static const float2 REACH[9]={float2(38.1,41.1),float2(53.8,46.2),float2(95.5,58.2),float2(111.3,91.5),float2(130.5,123.3),float2(115.5,121.3),float2(85.1,107.4),float2(70.4,81.5),float2(46.3,46.1)};
static const float PT=1.06,HIGH=244;
/// A horse, `d` from its saddle in points of the painting, (cs,sn) where it heads: cs to the right, sn towards us.
/// One view is held, and changes over to the next within a degree and a half; meanwhile each is drawn a little wider or narrower,
/// so that both have the same outline as they change. Heading left is the mirror image, but facing us and away it is never turned over.
float4 horse139(V d,float cs,float sn,int i){
 d=turn(d,.03*cs*sin(T*1.7+i*2.0944));
 [branch]if(abs(d.x)>148||d.y<-108||d.y>124)return 0;
 float v=clamp(asin(clamp(sn,-1,1))*2.54648+4,0,7.999);
 int lo=(int)v;float f=v-lo,over=smoothstep(.467,.533,f);
 // The views facing us and away are shown as painted to both sides; the others are mirrored when it heads left
 bool fa=cs<0&&lo>0,fb=cs<0&&lo<7;
 bool left=d.x<0;
 float ra=left!=fa?REACH[lo].x:REACH[lo].y,rb=left!=fb?REACH[lo+1].x:REACH[lo+1].y;
 float meet=min(.5*(ra+rb),1.22*min(ra,rb));
 float4 sum=0;
 [loop]for(int n=0;n<2;n++){
  float much=n==0?1-over:over;
  [branch]if(much>0){
   int k=lo+n;float own=n==0?ra:rb,now=n==0?lerp(ra,meet,saturate(f*2)):lerp(meet,rb,saturate(f*2-1));
   float4 one=part(V((n==0?(fa?-d.x:d.x):(fb?-d.x:d.x))*own/now*PT+VIEW[k].z,(d.y+104)*PT+4),V(VIEW[k].x,1416),V(VIEW[k].y,HIGH),HIGH);
   sum+=much*float4(one.rgb*one.a,one.a);
  }
 }
 [branch]if(sum.a<.004)return 0;
 C k=sum.rgb/sum.a;float blue=smoothstep(.03,.14,k.b-k.r*.92);
 // Each has a saddle of its own colour
 int kind=i%6;
 C other=kind==1?k.bgr*C(1.5,.7,.8):kind==2?k.rbg*C(1,1.15,.8):kind==3?C(k.b*1.05,k.r*.8,k.b*1.1):kind==4?C(k.b*1.6,k.b*1.1,k.r*.55):kind==5?C(k.b*1.5,k.r*.75,k.g*.95):k;
 return float4(lerp(k,other,blue),sum.a);
}
/// An angle brought into the `period` that begins at `from`
float wrap139(float a,float from,float period){return from+frac((a-from)/period)*period;}

V move(V u){
 V a=u*0;
 // Balloons pull at their strings
 float up=saturate((.640-u.y)/.40);
 a+=smoothstep(.080,.035,abs(u.x-.443))*smoothstep(.0,.05,.690-u.y)*smoothstep(.20,.27,u.y)*up*V(.0150*wind(.4,T*.8),.0050*sin(T*.9+u.x*30));
 return a;
}
C life(V u,V p,C c){
 V q=u*V(1664,936);
 // Everything that is part of the carousel turns by this angle
 float go=frac(T*.30/TAU)*TAU;
 float onHorse=0;
 [branch]if(q.x>878&&q.y>130&&q.y<790){
  float pr=asin(clamp((q.x-1327)/445.,-1,1)),lift=55*(1-cos(pr));
  // The canvas of the roof: its stripes go round
  float W=1.8*(q.y-125),ux=(q.x-1331)/max(W,1);
  [branch]if(q.y>133&&q.y<lift+304&&abs(ux)<.985){
   float a=asin(ux),b=wrap139(a-go,-.305,.698132);
   C k=art(V(1331+W*sin(b),q.y)/V(1664,936))*((1-.16*a*a)/(1-.16*b*b));
   c=lerp(c,k,smoothstep(.985,.955,abs(ux))*smoothstep(133,150,q.y));
  }
  // The roof's trim with its roses and bulbs
  [branch]if(q.y>lift+252&&q.y<lift+373){
   float s=frac((pr-go)/.628319);
   float4 f=part(V(4+s*280,q.y-lift-252),V(300,936),V(288,126),DOWN);
   c=lerp(c,f.rgb,f.a*saturate((q.x-881)*.5));
  }
  // The platform's rim with its swags
  float pm=asin(clamp((q.x-1327)/455.,-1,1)),v=q.y-732+36*(1-cos(pm));
  [branch]if(v>-2&&v<54){
   float s=frac((pm-go)/.392699);
   float4 f=part(V(4+s*179,v+4),V(600,936),V(187,62),DOWN);
   c=lerp(c,f.rgb,f.a*saturate((q.x-880)*.5)*saturate((1776-q.x)*.5));
  }
 }
 // Six horses go round
 [branch]if(q.x>868&&q.y>370&&q.y<736){
  float column=smoothstep(1211,1216,q.x)*smoothstep(1443,1438,q.x)*step(q.y,694);
  float m=floor(go/SIXTH),ph=go-m*SIXTH;
  // Their shadows on the platform first
  float floor_=smoothstep(668,680,q.y)*(1-column)*step(q.y,731);
  [loop]for(int j=0;j<6;j++){
   float a=ph+j*SIXTH,deep=cos(a),z=.76+.22*deep;
   float up=sin(T*1.7+(j-m)*2.0944);
   V e=(q-V(1327+300*sin(a),696+24*deep))/(z*V(70+34*abs(deep),9));
   c*=1-(.50-.10*up)*floor_*exp(-dot(e,e));
  }
  // From the back to the front. Two change places only when they stand far apart
  [loop]for(int n=0;n<6;n++){
   int j=ph<SIXTH*.5?(n==0?3:n==1?2:n==2?4:n==3?1:n==4?5:0):(n==0?2:n==1?3:n==2?1:n==3?4:n==4?0:5);
   int i=((j-(int)m)%6+6)%6;
   float a=ph+j*SIXTH,deep=cos(a),z=.76+.22*deep;
   float px=1327+300*sin(a),foot=696+24*deep,up=sin(T*1.7+i*2.0944);
   float dx=q.x-px;
   [branch]if(abs(dx)<150*z){
    float hide=deep<0?1-column:1;
    float shade=lerp(.54,1.04,smoothstep(-1,.85,deep));
    // Its pole stands between roof and floor; the horse slides up and down on it
    float x=dx/z,top=425-40*deep;
    float pole=saturate((3.7-abs(x))*z+.5)*saturate(q.y-top)*saturate(foot-q.y);
    C brass=lerp(ink(0x8a4f16),ink(0xffd27a),pow(saturate(1-abs(x+1.2)/4.5),1.5)*(.55+.45*sin((q.y/z+x*1.4)*.42)));
    PAINT(brass*shade,pole*hide);
    V d=V(dx,q.y-(foot-(146+15*up)*z))/z;
    float4 h=horse139(d,deep,-sin(a),i);
    PAINT(h.rgb*shade+C(.07,.035,.01)*(.6+.4*sin(T*3.4+a*3)),h.a*hide);
    // A collar where the pole goes into the saddle
    onHorse=max(onHorse,h.a*hide);
   }
  }
 }
 V k=V(1.777,1);
 // Bulbs: those of the carousel breathe in a chain that goes round with it
 float lamp=smoothstep(.62,.88,c.r)*smoothstep(.16,.40,c.r-c.b)*smoothstep(.45,.65,light(c))*(1-onHorse);
 float ride=smoothstep(.52,.54,u.x)*smoothstep(.29,.31,u.y);
 float around=asin(clamp((q.x-1327)/455.,-1,1));
 if(q.y>430&&q.y<490)around=3.14159-around;
 float run=.5+.5*sin((around-go)*24);
 c*=1+lamp*lerp(.20*sin(T*1.4+floor(u.x*60)*2.3),.34*run*run-.15+.05*sin(T*7.3+floor(u.x*90)*1.7),ride);
 C gold=C(1,.62,.22);
 c+=gold*(.10*glow((u-V(.77,.50))*V(1.3,1.6),.22)*(1+.10*sin(T*1.7))+.05*glow((u-V(.18,.64))*V(1,2.6),.16)*(1+.1*sin(T*.9)));
 // Its image on the wet stones
 float wet=smoothstep(.76,.84,u.y+.18*smoothstep(.54,.40,u.x))*(1-onHorse)*step(48,q.y-732+36*(1-cos(around))+1000*step(q.x,880));
 float warm=smoothstep(.10,.35,c.r-c.b);
 c*=1+wet*warm*.55*(N(V(p.x*26,p.y*24+T*1.1))-.5);
 c+=gold*.34*glints(u,.60)*wet*warm;
 c+=C(.88,.88,1)*.75*stars(p*1.05+2)*smoothstep(.45,.25,u.y)*smoothstep(.62,.50,u.x+.4*u.y)*(1-zone(u,V(.443,.38),V(.08,.16)));
 c+=C(1,.80,.45)*.75*sparks(p+6,6)*smoothstep(.25,.5,u.x)*(1-onHorse);
 return c;
}
