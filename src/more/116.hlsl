// name: Jellyfish Ballroom
// shelves: Adventure, Calm
// day: Night, Evening
// effort: 200
// colours: 07333d ffeee4 ffb59a 6fd0c9
// night: yes
// dial: 4
// clock: 0.155 0.170
// widgets: 0.15
// stamp: 23
#define FOCUS .62
#define SHEET 936.
static const float DOWN=908;
#define CORALS 4
static const float4 CORAL_AT[4]={float4(210,1508,120,207),float4(689,1508,184,120),float4(455,1508,176,145),float4(332,1508,121,171)};
static const float4 CORAL_ON[4]={float4(-6,546,28,745),float4(42,659,125,775),float4(176,774,255,915),float4(1454,393,1530,560)};
#define CHAND V(0,1508),V(208,336),DOWN
#define TURTLE V(875,1508),V(221,100),DOWN
#define FLIPPER V(633,1508),V(54,130),DOWN
#define FISH V(1098,1508),V(112,58),DOWN
/// How far a push has carried her: quickly up while the bell closes, slowly down while it opens.
float push(float t){float f=frac(t);return smoothstep(0,.34,f)*smoothstep(1.06,.34,f);}
float close(float t){float f=frac(t);return smoothstep(0,.20,f)*smoothstep(.72,.20,f);}
/// Where her bell is, in pixels of the painting. `k`: which dancer.
V way(float t,float k){
 float a=t*TAU/46+k*2.1;
 return k<.5?V(965+315*sin(a)+60*sin(a*2.3+1),345+95*sin(a*1.31+.6)-74*push(t/3.9))
  :V(760+560*sin(a*.71+k*1.7),330+150*sin(a*.9+k)-22*push(t/2.9+k*.37));
}
/// One jellyfish. Her bell stays stiff around its axis, everything below it goes where the bell was a moment ago.
float4 jelly(V pix,float t,float k,float size,float beat){
 V here=way(t,k),d=(pix-here)/size;
 [branch]if(abs(d.x)>620||d.y<-250||d.y>560)return 0;
 float speed=(way(t+.4,k).x-way(t-.4,k).x)/.8/size;
 float lean=clamp(speed*.0045,-.22,.22);
 // Below the bell: s grows from 0 at its mouth to 1 at the ends of the arms
 float s=saturate((d.y-20)/390);
 V q=d;
 [unroll]for(int i=0;i<2;i++){
  float late=2.6*s;V past=(way(t-late,k)-here)/size;
  // The painting has them streaming to the left: that much is there already
  float have=-330*s*s*(1.25-.25*s)-20*s;
  V go=V((clamp(past.x*1.5,-430,210)-have)*smoothstep(0,.25,s),clamp(past.y*.75,-60,70)*s);
  go.x+=s*(17*sin(t*1.9-s*7+k)+9*sin(t*1.13-s*12+d.x*.012));
  go.y+=s*8*sin(t*1.5-d.x*.017);
  q=d-go;s=saturate((q.y-20)/390);
 }
 float up=1-smoothstep(-10,120,q.y);
 q=lerp(q,turn(q,-lean),up);
 // The bell closes: narrow at its rim, taller; then it opens wide
 float c=close(beat),rim=smoothstep(-150,10,q.y)*(1-.55*smoothstep(20,230,q.y));
 q.x/=1-(.25*c-.07)*rim;
 q.y=q.y<20?20+(q.y-20)/(1+.17*c-.05):q.y;
 return part(q+V(535,150),V(0,SHEET),V(760,560),DOWN);
}
V move(V u){return 0;}
/// Corals stand on their foot; the swell bends their ends most, and each branch a little later than its neighbour
void corals(V q,inout C c){
 [loop]for(int i=0;i<CORALS;i++){
  float4 at=CORAL_AT[i],on=CORAL_ON[i];V m=q-on.xy;
  [branch]if(m.x>-24&&m.y>-12&&m.x<at.z+24&&m.y<at.w+4){
   float h=saturate((on.w-q.y)/170),k=i*2.1,side=(q.x-on.z)/110;
   float w=26*pow(h,1.6)*(wind(k,T*.95-1.1*h)+.35*sin(T*1.7+k-2*h+1.6*side));
   m.x-=w;m.y-=.16*abs(w)*h+3*h*side*sin(T*1.1+k);
   float4 f=part(m,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.10*sin(T*.9+side*2-3*h)),f.a);
  }
 }
}
/// The chandelier swings on its chain, its crystals a moment later
void chandelier(V q,inout C c){
 V d=q-V(1371,-60);
 [branch]if(abs(d.x)<150&&d.y<405){
  float sw=.034*sin(T*.83)*(.75+.25*sin(T*.19));d=turn(d,sw);
  float low=smoothstep(255,390,d.y);d.x-=low*5*sin(T*.83-1.1)+1.6*low*sin(T*3.1+d.x*.12);
  float4 f=part(d+V(95,-54),CHAND);
  float spark=pow(saturate(sin(T*1.9+floor(d.x/9)*2.3+floor(d.y/13)*1.7)),14);
  C k=f.rgb;k+=C(1,.86,.62)*spark*.7*smoothstep(.45,.75,light(k));c=lerp(c,k,f.a);
  // Its flames under glass
  c+=C(1,.74,.42)*(.20*glow(d-V(0,295),62)*(1+.12*sin(T*3.7)+.08*sin(T*6.1)));
 }
}
/// A sea turtle glides through the hall every now and then, rowing with its long flippers
void turtle(V q,inout C c){
 float t=frac(T/64.+.80)*64,x=t/30.;
 [branch]if(x<1){
  V at=V(-190+2050*x,470-190*sin(x*3.1)+34*sin(x*11)),d=q-at;
  [branch]if(dot(d,d)<200*200){
   float row=t*1.75,pull=sin(row),tip=sin(row-.9);
   float slope=(-190*3.1*cos(x*3.1)+34*11*cos(x*11))/2050;d.y+=7*sin(row-.5);
   d=turn(d,-atan(slope)*.8-.05*sin(row-.4));
   float far=smoothstep(0,.12,x)*smoothstep(1,.9,x);C water=C(.05,.30,.36);
   [unroll]for(int k=0;k<2;k++){
    // The far flipper first, then the body, then the near one
    V f=d-(k?V(44,16):V(58,8));float a=.35+.95*pull,l=saturate(length(f)/110);
    f=turn(f,-(a+.55*l*tip));f/=k?1:.82;f.y/=.72+.28*abs(cos(row*.5+.3));
    float4 p=part(f+V(30,12),FLIPPER);
    c=lerp(c,lerp(p.rgb*(k?1.05:.62),water,k?.18:.42),p.a*far);
    if(!k){float4 b=part(d+V(112,50),TURTLE);C g=b.rgb+C(.10,.20,.18)*smoothstep(.2,0,abs(N(V(d.x*.05+T*.5,d.y*.05-T*.4))-.5))*smoothstep(10,-30,d.y);c=lerp(c,lerp(g,water,.14),b.a*far);}
   }
  }
 }
}
/// Goldfish dance in a ring around her; `near`: those on our side of her
void ring(V q,inout C c,V her,bool near){
 [branch]if(abs(q.x-her.x)>560||abs(q.y-her.y-110)>250)return;
 [loop]for(int i=0;i<11;i++){
  float a=T*.36+i*.40+.22*sin(T*.5+i*1.7)+(i>6?2.0:0),z=sin(a);
  if((z>0)!=near)continue;
  V at=her+V((400+44*sin(i*2.6))*cos(a),96+96*z+34*sin(i*3.7)+15*sin(T*.9+i)+70*cos(a+.5)),d=q-at;
  float s=(.58+.18*frac(i*.37))*(1+.32*z);d/=s;
  [branch]if(abs(d.x)<70&&abs(d.y)<48){
   float vx=-sin(a),dir=vx>0?1:-1,wide=max(abs(vx),.34);
   d.x*=dir/wide;d=turn(d,-.22*cos(a)*dir);
   float tail=smoothstep(20,-56,d.x);d.y+=9*tail*sin(T*8.5+i*2-tail*2.4)+2*sin(T*8.5+i*2);d.x+=tail*4*sin(T*8.5+i*2+1);
   float4 f=part(d+V(56,29),FISH);
   c=lerp(c,lerp(f.rgb*(1.08+.14*sin(T*3+i)),C(.06,.34,.38),.34-.30*z),f.a*.96);
  }
 }
}
C life(V u,V p,C c){
 V pix=u*V(1664,936),her=way(T,0)/V(1664,936);
 // Light falls through the high windows and crosses the hall
 c+=C(.55,.95,.90)*.26*beams(p,V(.62,-.22),4)*smoothstep(.95,.2,u.y);
 float b=close(T/3.9);
 // Nets of light over the marble, warm below her
 float floor_=smoothstep(.70,.78,u.y)*smoothstep(.20,.34,u.x-.3*max(0,u.y-.86))*smoothstep(.92,.80,u.x);
 V q=V(p.x*8/(.4+u.y),p.y*18)+V(T*.09,T*.05);
 float n=abs(N(q+1.2*V(N(q+T*.15),N(q+7-T*.12)))-.5),under=glow(V(u.x-her.x,0),.13);
 c+=lerp(C(.45,1,.92),C(1,.72,.52),under)*(.18+.16*under)*floor_*pow(smoothstep(.11,0,n),2);
 c+=C(1,.52,.36)*floor_*under*(.10+.07*b)*(.6+.8*N(V(p.x*7,p.y*46+T*.6)));
 c+=C(1,.88,.66)*.75*gleam(p,85)*zone(u,V(.828,.200),V(.075,.170));
chandelier(pix,c);
 // Two far away, small and blue with the water between
 [unroll]for(int k=1;k<3;k++){
  float4 f=jelly(pix,T+k*31,k,.20+.07*k,(T+k*31)/2.9+k*.37);
  c=lerp(c,f.rgb*C(.62,.76,.84)+C(.02,.07,.10),f.a*(.58+.10*k));
 }
 turtle(pix,c);
 V mid=way(T,0)+V(0,0);ring(pix,c,mid,false);
 // Her glow lies on the water around her
 c+=C(1,.62,.48)*(.10+.08*b)*glow((u-her-V(-.02,.05))*V(1.777,1),.24);
 float4 j=jelly(pix,T,0,.80,T/3.9);
 c=lerp(c,j.rgb*(1+.10*b),j.a*.96);
 c+=C(1,.60,.34)*(.10+.16*b)*glow((u-her-V(0,.03))*V(1.777,1),.085)*j.a;
 ring(pix,c,mid,true);corals(pix,c);
 // Bubbles
 V g=V(p.x*11+.12*sin(T*1.1+p.y*9),p.y*6+T*.62);float r=rnd(floor(g));V f=frac(g)-.5+.25*sin(V(r*60,r*90));f.x*=.54;
 float l=length(f),s=.018+.020*frac(r*31);
 c+=C(.75,1,.97)*step(.80,r)*(.36*smoothstep(.016,0,abs(l-s))+.5*glow(f+V(.3,.3)*s,.007));
 c+=C(.70,1,.92)*.45*sparks(p+3,7);
 return c;
}
