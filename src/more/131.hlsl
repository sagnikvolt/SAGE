// name: Flower Boat
// shelves: Nature, Calm
// day: Morning, Afternoon
// effort: 188
// colours: fdf6ea 4b5a4c c64158 9a83c4
// night: no
// dial: 1
// clock: 0.180 0.170
// widgets: 0.16
// stamp: 22
#define FOCUS .56
static const float DOWN=612;
/// The boat swings on its rope: `sway` from its place in the painting, `roll` how it tips
V sway(){return V(-30+30*sin(T*.29)+7*sin(T*.71+1),5.5*sin(T*.83)+3*sin(T*1.31+2)-.06*(30*sin(T*.29)));}
float roll(){return .017*sin(T*.83+1.1)+.008*sin(T*1.31);}
float rope(V q,V a,V b,float sag,float r){
 float t=saturate((q.x-a.x)/(b.x-a.x));float y=lerp(a.y,b.y,t)+sag*4*t*(1-t),k=(b.y-a.y+sag*4*(1-2*t))/(b.x-a.x);
 return smoothstep(r+.8,r-.8,abs(q.y-y)/sqrt(1+k*k))*step(a.x,q.x)*step(q.x,b.x);
}
C twine(V q){return lerp(ink(0x8f7350),ink(0xd8bd8c),.5+.5*sin(q.x*.9+q.y*.5));}
/// A gondola far off, about 120 long, its water line at 0
float4 gondola(V q){
 q/=936;float s=1./936;float2 h=q;
 float bend=pow(abs(h.x)/(60*s),2.6)*16*s,hull=aa(max(max(h.y+bend-1*s,-(h.y+bend+9*s*(1-pow(abs(h.x)/(66*s),2)))),abs(h.x)-64*s));
 float a=max(hull,max(bar(h,V(62,-17)*s,V(66,-30)*s,1.6*s),bar(h,V(-62,-15)*s,V(-68,-24)*s,1.3*s)));C c=ink(0x4b4a55);
 float push=sin(T*1.5);V m=V(-40+3*push,-8)*s;
 float legs=bar(h,m,m+V(1,-16)*s,2.4*s),shirt=bar(h,m+V(1,-18)*s,m+V(3+2*push,-31)*s,3.8*s),head=disc(h-m-V(5+2*push,-39)*s,3.6*s),hat=bar(h,m+V(-1+2*push,-42)*s,m+V(11+2*push,-42)*s,1.3*s);
 float oar=bar(h,m+V(24-8*push,-34)*s,m+V(-26+14*push,10)*s,1.1*s);
 c=lerp(c,ink(0x7a5c48),oar);c=lerp(c,ink(0x3f4252),legs);c=lerp(c,lerp(ink(0xf6efe6),ink(0xa9484c),step(.5,frac(h.y/s*.2))),shirt);c=lerp(c,ink(0xc99a7c),head);c=lerp(c,ink(0xe6cf9a),hat);
 a=max(a,max(oar,max(legs,max(shirt,max(head,hat)))));
 float seat=bar(h,V(4,-9)*s,V(24,-11)*s,4*s)*(1-hull);c=lerp(c,ink(0xa9484c),seat);a=max(a,seat);
 return float4(c,a);
}
float canal(V u){
 // Left of the quay and of the house, below the far bank
 float quay=.690+.40*(1-u.y),house=lerp(.775,1.2,step(.66,u.y));
 return smoothstep(.400,.450,u.y)*smoothstep(0,.025,min(quay,house)-u.x);
}
V move(V u){
 V a=u*0;
 a+=ripple(u,.38,.0026)*canal(u);
 a+=hang(u,V(.505,.01),V(.030,.17),.0070,.3)+hang(u,V(.575,-.02),V(.032,.15),.0062,1.2)+hang(u,V(.735,.02),V(.032,.18),.0066,2.0)+hang(u,V(.805,.02),V(.040,.29),.0080,2.8);
 a+=zone(u,V(.500,.255),V(.070,.070))*V(.0011*wind(4,T),0);
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);float w=canal(u);
 // Sea mist drifts through the old town and lets it go again
 float far=smoothstep(.52,.30,u.y)*smoothstep(.66,.40,u.x)+.5*smoothstep(.70,.45,u.y)*smoothstep(.42,.15,u.x);
 PAINT(ink(0xf4efe6),.55*far*smoothstep(.38,.72,mist(p*V(2.1,4)+V(-T*.030,T*.006))));
 c+=C(1,.97,.88)*.22*glints(u,.38)*w*smoothstep(.16,.32,u.x);
 // A gondola crosses behind, out of the haze and away under the bridge
 {
  float t=frac(T/88+.30),x=330+760*t;V g=q0-V(x,404-10*t+1.2*sin(T*1.1));float z=.86-.10*t;
  float show=smoothstep(0,.10,t)*smoothstep(1090,1030,x);
  [branch]if(abs(g.x)<90&&abs(g.y)<64&&show>0){
   float4 r=gondola(V(g.x+2.5*sin(g.y*.6-T*3),-g.y*1.1)/z);PAINT(lerp(r.rgb,c,.35),r.a*.45*show*step(0,g.y)*smoothstep(50,5,g.y));
   float4 f=gondola(g/z);PAINT(lerp(f.rgb,ink(0xe6e2da),lerp(.48,.16,t)),f.a*show);
   PAINT(C(1,1,.97),.35*show*smoothstep(1.6,.3,abs(g.y-1.5))*smoothstep(80,20,abs(g.x+10)));
  }
 }
 // The boat on its rope
 V sw=sway();float ro=roll();
 {
  V d=q0-sw;
  // Its image in the water goes the other way, in broken pieces
  V r=V(d.x+(3+(q0.y-740)*.055)*sin(q0.y*.13-T*1.7)+2*sin(q0.y*.31+T*2.6),q0.y+sw.y*1.0);
  float4 m=part(r-V(288,715)+V(0,(d.x-760)*ro),V(0,1326),V(960,221),DOWN);
  float quay=smoothstep(0,14,(1212-q0.x)+(936-q0.y)*.0+min(0,(780-q0.y))*.62);
  PAINT(m.rgb,m.a*.92*quay);
  // Ripples run out from the hull
  float hull=q0.y-(797-.098*(d.x-395)+(d.x-760)*ro+sw.y),in_=smoothstep(360,400,d.x)*smoothstep(1200,1150,d.x);
  [unroll]for(int i=0;i<3;i++){float t=frac(T/3.6+i/3.);c+=C(1,1,.96)*.16*in_*(1-t)*smoothstep(2.6,.4,abs(hull-3-46*t-3*sin(d.x*.03+i*2+T)))*(.5+.5*sin(d.x*.05+i*3+T*.6));}
  V e=turn(d-V(760,760),-ro)+V(760,760);
  // Flowers nod
  float up=smoothstep(690,470,e.y);e.x+=up*up*(5*sin(T*1.1+e.x*.012)+3*sin(T*1.9+e.x*.031));e.y+=up*2*sin(T*1.5+e.x*.02);
  float sprig=smoothstep(655,775,e.y)*smoothstep(45,20,abs(e.x-962));e.x+=sprig*8*sin(T*1.3);
  float4 b=part(e-V(288,422),V(0,936),V(960,384),DOWN);
  c=lerp(c,b.rgb,b.a);
  // The rope from the bow to the ring, tight when the boat is far away
  V bow=turn(V(1222,574)-V(760,760),ro)+V(760,760)+sw,ring=V(1392,606);float slack=sqrt(max(196*196-pow(ring.x-bow.x,2),120))*.42;
  float under=rope(q0-V(3,4),bow,ring,slack,4.5),r1=rope(q0,bow,ring,slack,4.6);
  PAINT(ink(0x3f5248),.30*under);PAINT(twine(q0),r1);
  V end=bow+V(8,14);float len=saturate((q0.y-end.y)/118),bx=end.x+16*len*sin(T*.9-len*1.5);
  PAINT(twine(q0.yx),smoothstep(4.4,2.8,abs(q0.x-bx))*step(end.y,q0.y)*step(q0.y,end.y+118));
 }
 PAINT(ink(0xf0a9b8),.90*petals(p*1.10+4,.95)*smoothstep(.20,.40,u.x));
 PAINT(ink(0xb79bd8),.75*petals(p*1.5+11,.8)*smoothstep(.40,.55,u.x));
 return c;
}
