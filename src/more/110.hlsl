// name: Cloud Train
// shelves: Calm, Adventure
// day: Morning, Evening
// effort: 156
// colours: f8efff 4b3a68 b34977 f0a670
// night: no
// dial: 2
// clock: 0.215 0.165
// widgets: 0.17
// stamp: 4
#define FOCUS .62
// The camera travels beside the train: the train keeps its place, the bridge and the clouds go by.
static const float SPEED=.36,DOWN=640;
/// Height of the rail in the painting, at x.
float rail(float x){float z=max((x-1000)/1000,-.66),k=min(0,(x-340)/1000);return 543.04+z*(15.12+z*(3.26+z*12.65))+k*27;}
/// The bridge: arches that come from behind the right edge and shrink into the distance on the left.
float4 bridge(V q){
 float w=q.x+216.3,s=5253.3/w-3.643,v=(q.y-rail(q.x))/(q.x+8);
 [branch]if(q.x<20||v<-.012||v>.31)return 0;
 V t=V(1-frac(s-SPEED*T),(v+.012)/.36);
 float small=480*5253.3/(w*w);                 // how many of its pixels lie in one of the painting
 float4 a=part(V(4+t.x*480,t.y*444),V(0,936),V(488,444),DOWN),b=part(V(4+t.x*160,t.y*148),V(492,1076),V(168,148),DOWN);
 return lerp(a,b,smoothstep(1.5,2.6,small));
}
/// The train, with wheels that turn as fast as the bridge goes by.
float4 train(V q){
 V d=q-V(355,425);d.y+=.45*sin(T*7.1+floor(q.x/118)*2.1)*smoothstep(930,900,q.x)+.35*sin(T*8.3)*step(915,q.x);
 [branch]if(d.x<0||d.y<0||d.x>864||d.y>132)return 0;
 float a=T*SPEED*TAU*2.6;
 [unroll]for(int i=0;i<4;i++){
  V m=i<1?V(1022.5,532.8):i<2?V(1054.5,533):i<3?V(1072.8,533):V(1136,542.5);float r=i<3?11.6:7.0;
  V e=q-m;[branch]if(dot(e,e)<r*r)d=m+turn(e,-a*(i<3?1:1.6))-V(355,425);
 }
 float4 c=part(d,V(492,936),V(864,132),DOWN);
 // The rod that joins the wheels goes round with them
 V o=4.4*V(cos(a),sin(a)),g=q-V(1022.5,533)-o;
 float rod=smoothstep(1.7,.9,abs(g.y))*step(-3,g.x)*step(g.x,53);
 c.rgb=lerp(c.rgb,ink(0xf2b56b),rod*.95);
 return c;
}
/// The painted smoke: it leaves the chimney, grows and is left behind. Two pictures of it take turns, so that it never ends.
void smoke(V q,inout C c){
 V m=V(1137,437),d=q-m;
 [branch]if(d.x>14||d.x<-760||d.y>4||d.y<-260)return;
 float far=-d.x;
 d.y+=(5*sin(far*.021+T*2.6)+4*sin(far*.043+T*3.9))*smoothstep(20,300,far);
 float4 sum=0;
 [unroll]for(int i=0;i<2;i++){
  float t=frac(T/3.4+i*.5);
  float4 a=part(m+d*exp2(.42-.95*t)-V(588,250),V(668,1076),V(564,190),DOWN);
  float w=(1-abs(2*t-1))*a.a;sum+=float4(a.rgb*w,w);
 }
 // Puffs, one for each stroke
 float a=saturate(sum.a*1.25)*(.80+.20*sin(far*.05-T*8.5)*smoothstep(330,20,far))*smoothstep(700,260,far);
 C k=sum.rgb/max(sum.a,.001);k=lerp(k*C(1,.965,1),ink(0xfff4ea),.18);PAINT(k,a);
}
/// A bank of clouds that never ends: `q` from its upper edge, `x` how far it has gone
float4 bank(V q,float x){float a=(q.x+x)/1600;V s=V(4+frac(a)*1600,q.y<0?-1:min(q.y+4*sin(a*TAU*3+T*.5),186));return part(s,V(0,1384),V(1608,190),DOWN);}
V move(V u){
 V a=u*0;
 float high=smoothstep(.76,.86,u.x)*smoothstep(.47,.38,u.y);V q=u*V(6,4.5)+V(T*.05,0);
 return a+high*.016*(V(N(q)+.4*N(q*2.3+3),N(q+17)+.4*N(q*2.3+23))-.7);
}
C life(V u,V p,C c){
 V k=V(1.777,1),q=u*V(1664,936);
 // The sea of clouds flows by, faster the nearer it is
 [branch]if(u.y>.47){
  float deep=smoothstep(.47,1.02,u.y),x=frac(T/5.),z=frac(T/5.+.5);V o=V(.085*deep*deep+.012*deep,0);
  V e=u+o*(x-.5),f=u+o*(z-.5)+V(0,.004*deep);e.x=1-abs(1-e.x);f.x=1-abs(1-f.x);
  c=lerp(c,lerp(art(e),art(f),smoothstep(.15,.85,abs(2*x-1))),smoothstep(.47,.50,u.y));
 }
 V s=(u-V(.695,.345))*k;
 c+=C(1,.72,.42)*(.08*glow(s,.09)+.05*glow(s,.30))*(1+.10*sin(T*.4));
 c+=C(1,.80,.60)*.09*beams(p,V(.346,.345),2);
 PAINT(ink(0x6a5688),.65*birds(V(p.x+.1,p.y+.02),73));
 // The train gains a little on us, then falls back
 float gain=34*sin(T*.17);V q1=q-V(gain,rail(q.x)-rail(q.x-gain));
 smoke(q1,c);
 C sky=c;float on_=1;
 // Clouds behind the bridge
 {float4 f=bank(V(q.x/.55,(q.y-690-10*sin(q.x*.004+1))/.55),T*62);c=lerp(c,lerp(f.rgb,ink(0xe3bfe0),.22),f.a*.92*smoothstep(790,735,q.y)*smoothstep(-200,300,q.x));}
 float4 t=train(q1);c=lerp(c,t.rgb,t.a);
 float4 b=bridge(q);c=lerp(c,b.rgb,b.a);
 // Air between: the far end is lost in the clouds
 float air=smoothstep(760,110,q.x);c=lerp(c,lerp(sky,ink(0xe0b9d8),.35),max(t.a,b.a)*air*air*(b.a>.5?1:.8));
 // And before it, close to us
 {float4 f=bank(V(q.x/1.15,(q.y-806-14*sin(q.x*.003+T*.11))/1.15),T*205+500);c=lerp(c,f.rgb*1.03,f.a);on_=1-f.a;}
 // Lamps and lit windows, and the light of the lamp ahead on the rail
 float on=t.a*(1-b.a);
 c+=C(1,.80,.42)*(.42*glow((q1/V(1664,936)-V(.7022,.5265))*k,.022)+.15*glow((q1/V(1664,936)-V(.706,.527))*k,.085))*flame(1,.3);
 c+=C(1,.70,.35)*.16*on*smoothstep(.10,.35,c.r-c.b)*step(q.x,925)*(.85+.15*sin(T*2.3+floor(q.x/24)*4.));
 return c;
}
