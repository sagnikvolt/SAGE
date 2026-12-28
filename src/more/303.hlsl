// name: Papillon
// effort: 161
// A new painting for the older wallpaper of this name.
#define FOCUS .6
static const float DOWN=212;
/// A monarch: its wings turn about the body. In its piece of the sheet `body` is a point of the body and `n` points from it into the wings.
float4 fly(V d,float z,float lean,V at,V size,V body,V n,float beat,float both){
 [branch]if(dot(d,d)>z*z*52000)return 0;
 V q=turn(d,-lean)/z;float h=dot(q,n);V along=q-n*h;
 // from 1 (spread) through the edge to the other side (wings down)
 float k=lerp(lerp(-.62,1,beat),lerp(.16,1,beat),both);k=abs(k)<.10?(k<0?-.10:.10):k;
 float skin=smoothstep(10,6,abs(h));float w=h/k;
 float4 f=part(along+n*w+body+along*0,at,size,DOWN);
 f.rgb*=lerp(.62,1.06,smoothstep(-.6,.9,k));
 if(both<.5&&w<-7)f.a=0;
 // The body and its feelers do not fold
 float4 g=part(q+body,at,size,DOWN);float keep=both>.5?skin*step(abs(q.y),70):max(smoothstep(-13,-9,-h)*smoothstep(13,9,h),0);
 float front=both>.5?step(q.y,-18)*step(abs(q.x),34):step(both<.5&&at.x>850?24:34,dot(q,V(-n.y,n.x)))*step(h,46);
 keep=max(keep,front*step(max(g.r,max(g.g,g.b)),.42));
 return lerp(f,g,saturate(keep)*g.a);
}
V move(V u){
 V a=u*0;
 // The branches: fixed at the edges of the picture, lively at their tips
 float right=zone(u,V(.80,.74),V(.29,.44))*smoothstep(1.02,.62,u.x);
 a+=right*V(.0030*wind(.4,T*.8),.0085*wind(1+u.x*.4,T*.7));
 a+=zone(u,V(.930,.40),V(.09,.17))*V(.0030*wind(2,T),.0040*wind(2.5,T));
 a+=zone(u,V(.090,.90),V(.17,.18))*smoothstep(-.02,.2,u.x)*V(.0020*wind(3,T),.0070*wind(3.4,T*.8));
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 // They climb across the evening, one after another. The air carries each its own way; it sinks in a glide and rises with each beat.
 static const V AT[5]={V(0,936),V(212,936),V(444,936),V(702,936),V(898,936)},SZ[5]={V(206,124),V(226,212),V(252,162),V(190,180),V(160,138)};
 static const V BO[5]={V(104,52),V(146,142),V(180,82),V(126,118),V(114,96)},NN[5]={V(.988,.156),V(-.60,-.80),V(-.62,-.78),V(-.69,-.72),V(-.60,-.80)};
 [unroll]for(int i=0;i<5;i++){
  float t=frac(T/64+i*.2+.12),tired=smoothstep(-.35,.25,sin(T*.62+i*2.3));
  float wave=T*10.5+i*2.,beat=lerp(.80+.12*sin(T*1.7+i),.5+.5*sin(wave),tired);
  V at=V(-170+2010*t,760-690*t+60*sin(t*9+i*1.7))+V(30*sin(T*.41+i*2),26*sin(T*.67+i*1.4)-tired*15*cos(wave)*-1);
  float z=.80+.26*frac(i*.41+.3);
  float4 f=fly(q0-at,z,.10*sin(T*.67+i*1.4+1.2)+.05*tired*sin(wave),AT[i],SZ[i],BO[i],NN[i],beat,i==0?1.:0.);
  c=lerp(c,f.rgb,f.a);
 }
 float low=smoothstep(.55,.80,u.y);
 PAINT(ink(0xffe6d6),.40*smoothstep(.45,.75,mist(p*V(1.3,3)+V(-T*.030,0)))*low*smoothstep(.12,.0,abs(u.y-.80)));
 c+=C(1,.86,.62)*.12*beams(p,V(-.60,-.40),4)*smoothstep(1,.2,u.y);
 float white=smoothstep(.74,.90,min(c.g,c.b));
 c+=C(1,.92,.84)*.05*white*(1+sin(T*.7+u.x*9));
 PAINT(ink(0xfff0ee),.90*petals(p*.90+3,1.15));
 c+=C(1,.86,.55)*.45*sparks(p+4,6)*smoothstep(.30,.65,u.y);
 return c;
}
