// name: Cloud Train
// shelves: Calm, Adventure
// day: Morning, Evening
// effort: 204
// colours: f8efff 4b3a68 b34977 f0a670
// night: no
// dial: 2
// clock: 0.215 0.165
// widgets: 0.17
// stamp: 4
#define FOCUS .62
// The camera travels beside the train: the train keeps its place, the bridge and the clouds go by.
static const float SPEED=.50,DOWN=640;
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
/// The smoke: puff after puff leaves the chimney, swells and stays behind over the carriages until the air takes it.
void smoke(V q,inout C c){
 V m=V(1137,441),d=q-m;
 [branch]if(d.x>40||d.x<-800||d.y>40||d.y<-190)return;
 // Only the puffs about as old as this place is far are looked at
 float now=frac(T/4.6),old=pow(saturate(-d.x/720),.926);int mid=(int)floor((old-now)*28+56.5);
 [loop]for(int j=-3;j<=3;j++){
  int i=(mid+j)%28;float a=frac(now+i/28.),h=rnd(V(i,3));
  V at=V(-720*pow(a,1.08),-7-52*(1-exp(-a*9))-44*a+a*(13*sin(T*1.7-a*9+h*3)+10*(h-.5)));
  float r=10+34*pow(a,.7)*(.85+.3*h);
  V e=(d-at)/r;
  [branch]if(dot(e,e)<2.3){
   V w=turn(e,h*6+a*2.2);
   float far=length(e)+.62*(N(w*1.9+i*7)-.5)+.34*(N(w*4.3+i*3)-.5);
   float cover=smoothstep(1.08,.55,far)*smoothstep(0,.008,a)*pow(1-a,.8);
   C k=lerp(ink(0xb597c2),ink(0xfffaf0),smoothstep(.55,-.7,e.y-.55*e.x+.5*(N(w*3+i)-.5)));
   c=lerp(c,lerp(k,ink(0xd9b3cf),a*.8),cover*.97);
  }
 }
}
/// A bank of clouds that never ends: `q` from its upper edge, `x` how far it has gone
float4 bank(V q,float x){float a=(q.x+x)/1600;V s=V(4+frac(a)*1600,q.y<0?-1:min(q.y+4*sin(a*TAU*3+T*.5),186));return part(s,V(0,1384),V(1608,190),DOWN);}
/// The land under the sun, from the rows below the sheet. It is read there and back, so it has no end and no seam.
C stored(V s){
 uint w,h;plate.GetDimensions(w,h);s=s*(w/1664.)-.5;int2 a=int2(s);V f=s-a;
 return lerp(lerp(plate.Load(int3(a,0)).rgb,plate.Load(int3(a+int2(1,0),0)).rgb,f.x),
             lerp(plate.Load(int3(a+int2(0,1),0)).rgb,plate.Load(int3(a+1,0)).rgb,f.x),f.y);
}
C land(V q,float v){
 float x=fmod(q.x+T*v,3326);x=x<1663?x:3326-x;
 return stored(V(clamp(x,1,1662),2224+clamp(q.y-344,.5,590.5)));
}
/// The mountains hardly move; the clouds go by faster the nearer they are.
C country(V q,C still){
 [branch]if(q.y<=344)return still;
 C soft=stored(V(.5,2824.5)+V(clamp(q.x/8,0,206),clamp((q.y-344)/8,0,72.5)));
 float b=smoothstep(468,494,q.y);
 C f=b<1?land(q,4):0;
 [branch]if(b>0){f=lerp(f,land(q,14),b);}
 return lerp(still,soft+f-.5,smoothstep(344,366,q.y));
}
/// A row of nearer clouds with its foot lost in the ones behind it.
void row(V q,float top,float size,float speed,float shift,float thick,C tint,float haze,inout C c){
 V w=V(q.x,q.y-top)/size;
 [branch]if(w.y<0||w.y>190)return;
 float4 f=bank(w,T*speed/size+shift);
 c=lerp(c,lerp(f.rgb,tint,haze),f.a*thick*smoothstep(186,70,w.y));
}
V move(V u){return 0;}
void clouds_before(V q,inout C c){
 // Rags of cloud that sweep past right before the camera
 row(q,872,1.9,430,900,.62,ink(0xffd9d8),.15,c);
 [unroll]for(int i=0;i<2;i++){
  float x=fmod(T*(520+330*i),7000)+q.x;
  V e=V(x/(300+90*i),q.y/(38+14*i))+i*17;float w=smoothstep(.56,.90,.68*N(e)+.32*N(e*2.3+5));
  float band=smoothstep(.25,.75,N(V(x/900+i*5,q.y/190+i*9)))*smoothstep(330,620,q.y);
  c=lerp(c,ink(0xffe6ea),w*band*(.34-.08*i));
 }}
C life(V u,V p,C c){
 V k=V(1.777,1),q=u*V(1664,936);
 float4 fr=bank(V(q.x/1.15,(q.y-806-14*sin(q.x*.003+T*.11))/1.15),T*205+500);
 [branch]if(fr.a>.996){c=fr.rgb*1.03;clouds_before(q,c);return c;}
 c=country(q,c);
 row(q,452,.20,17,210,.72,ink(0xd8c0e4),.40,c);
 row(q,498,.30,29,1130,.80,ink(0xdfc0e2),.28,c);
 row(q,570,.42,47,640,.86,ink(0xe6c2de),.16,c);
 V s=(u-V(.695,.345))*k;
 c+=C(1,.72,.42)*(.08*glow(s,.09)+.05*glow(s,.30))*(1+.10*sin(T*.4));
 c+=C(1,.80,.60)*.09*beams(p,V(.346,.345),2);
 PAINT(ink(0x6a5688),.65*birds(V(p.x+.1,p.y+.02),73));
 // The train gains a little on us, then falls back
 float gain=34*sin(T*.17);V q1=q-V(gain,rail(q.x)-rail(q.x-gain));
 C sky=c;
 smoke(q1,c);
 // Clouds behind the bridge
 {float4 f=bank(V(q.x/.55,(q.y-690-10*sin(q.x*.004+1))/.55),T*136);c=lerp(c,lerp(f.rgb,ink(0xe3bfe0),.22),f.a*.92*smoothstep(790,735,q.y)*smoothstep(-200,300,q.x));}
 float4 t=train(q1);c=lerp(c,t.rgb,t.a);
 float4 b=bridge(q);c=lerp(c,b.rgb,b.a);
 // Air between: the far end is lost in the clouds
 float air=smoothstep(760,110,q.x);c=lerp(c,lerp(sky,ink(0xe0b9d8),.35),max(t.a,b.a)*air*air*(b.a>.5?1:.8));
 // And before it, close to us
 c=lerp(c,fr.rgb*1.03,fr.a);
 clouds_before(q,c);

 // Lamps and lit windows, and the light of the lamp ahead on the rail
 float on=t.a*(1-b.a);
 c+=C(1,.80,.42)*(.42*glow((q1/V(1664,936)-V(.7022,.5265))*k,.022)+.15*glow((q1/V(1664,936)-V(.706,.527))*k,.085))*flame(1,.3);
 c+=C(1,.70,.35)*.16*on*smoothstep(.10,.35,c.r-c.b)*step(q.x,925)*(.85+.15*sin(T*2.3+floor(q.x/24)*4.));
 return c;
}
