// name: Origami Cranes
// shelves: Calm
// day: Morning, Afternoon
// effort: 137
// colours: 5a3f30 fff6ea f6b49f 7fa79b
// night: no
// dial: 1
// clock: 0.180 0.180
// widgets: 0.165
// stamp: 15
#define FOCUS .66
static const float DOWN=256;
/// A paper crane on a thread. `top` is where the thread is tied to it. It swings from the ceiling, turns to and fro, and its wings give a little.
void crane(V q,V top,int i,inout C c){
 float swing=.020*sin(T*.71+i*2.1)+.016*wind(i*1.7,T*.7),L=top.y+520;
 V hang_=V(top.x,-520),d=q-hang_;d=turn(d,swing);d.y-=L+3*sin(T*.9+i*1.9);
 // The thread
 float thread=smoothstep(1.5,.5,abs(d.x))*step(d.y,2);
 PAINT(ink(0xf6e3c4),thread*.80);
 [branch]if(abs(d.x)<250&&d.y>-150&&d.y<140){
  float a=1.02*sin(T*.43+i*2.3)+.35*sin(T*.97+i*1.1),k=max(cos(a),.44),h=sin(a);
  V o=V(d.x/k,d.y-d.x*h*.085);
  float r=abs(o.x)/210;o.y-=(9*sin(T*1.5+i*2)+4*sin(T*2.7+i))*r*r;              // the tips of the wings
  float4 f=i==0?part(o+V(189,138),V(920,936),V(434,254),DOWN):i==1?part(o+V(219,128),V(460,936),V(450,234),DOWN):part(o+V(225,116),V(0,936),V(436,244),DOWN);
  // One side turns to the light, the other away; gold leaf flashes at one moment of the turn
  C p=f.rgb*(1+.20*h*(o.x>0?1.:-1.)*saturate(r*2)+.06*h);
  float gold=smoothstep(.10,.26,f.g-f.b)*smoothstep(.14,.34,f.r-f.b);
  p+=C(1,.80,.40)*(i==2?.30:.55)*gold*pow(saturate(1-abs(h-.35-.4*sin(o.x*.05+o.y*.03))*1.5),3);
  c=lerp(c,p,f.a);
 }
}
/// 1 on the brown wood of the window.
float wood(C c){return smoothstep(.56,.44,light(c))*smoothstep(.06,.12,c.r-c.b)*smoothstep(.34,.26,c.r-c.g)*smoothstep(.0,.04,c.r-c.g);}
V move(V u){
 V a=u*0;
 // Blossom in the garden
 float glass=smoothstep(.62,.66,u.x)*smoothstep(1.0,.92,length((u-V(.71,.33))/V(.31,.56)));
 a+=glass*V(.0050*wind(u.x*2,T*.8),.0042*wind(1+u.y*2,T*.8));
 [branch]if(dot(abs(a),1)>.00005)a*=1-max(wood(art(u)),wood(art(u+a)));
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 // Shade of blossom plays on the plaster
 float wall=smoothstep(.45,.36,u.x+.2*(u.y-.7))*smoothstep(.45,.62,u.y);
 c*=1+.24*wall*(N(V(p.x*7+.3*sin(T*.5),p.y*9+.3*sin(T*.41+2)))-.5);
 c*=1+.05*sin(T*.35)*smoothstep(.45,.75,u.x);
 float glass=smoothstep(1.0,.94,length((u-V(.71,.33))/V(.29,.55)));
 PAINT(ink(0xf8c3cf),.92*petals(p*1.1+3,.95)*smoothstep(.48,.60,u.x)*glass);
 PAINT(ink(0xf6b7c6),.55*petals(p*1.8+9,.8)*glass);
 crane(q0,V(1091,640),0,c);crane(q0,V(1165,218),1,c);crane(q0,V(763,424),2,c);
 c+=C(1,.93,.80)*.55*sparks(p+5,7)*smoothstep(.20,.5,u.x);
 return c;
}
