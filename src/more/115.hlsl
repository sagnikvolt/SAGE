// name: Snow Spring
// shelves: Nature, Calm
// day: Evening, Morning
// effort: 150
// colours: eef1fb 2f3a5c 417578 e0a860
// night: no
// dial: 1
// clock: 0.190 0.160
// widgets: 0.17
// stamp: 15
#define FOCUS .60
float pond(V u){V d=(u-V(.560,.815))/V(.340,.155);return smoothstep(1.0,.72,dot(d,d))*(1-zone(u,V(.93,.92),V(.12,.12)));}
V move(V u){
 V a=u*0;
 a+=ripple(u,.64,.0022)*pond(u);
 // The pine carries its snow: the outer boughs sink and rise
 float bough=smoothstep(.96,.70,u.x)*smoothstep(.51,.56,u.x)*smoothstep(.40,.28,u.y);
 a.y+=.0034*bough*wind(.5+u.x,T*.7);
 a+=zone(u,V(.945,.80),V(.070,.150))*V(.0016*wind(2,T),.0016*wind(2.6,T))+zone(u,V(.660,.475),V(.070,.080))*V(.0012*wind(3.4,T),.0012*wind(4,T));
 a+=grow(u,V(.060,.78),V(.070,.14),.0022,4.8);
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);float w=pond(u);
 // Warm rings widen from the spring below
 float l=length((u-V(.600,.795))*V(1.777,4.2));
 c+=C(.70,.95,.92)*.10*w*pow(saturate(sin(l*62-T*1.7)),6)*smoothstep(.62,.05,l);
 c+=C(1,.72,.34)*.55*glints(u,.66)*w*smoothstep(.05,.30,c.r-c.b+.12)*(zone(u,V(.770,.80),V(.045,.16))+zone(u,V(.872,.80),V(.055,.16)));
 c+=C(.85,1,1)*.14*glints(u,.64)*w;
 c+=C(1,.66,.28)*((.30*glow((u-V(.769,.483))*k,.026)+.10*glow((u-V(.769,.483))*k,.09))*flame(1,.6)+(.34*glow((u-V(.882,.480))*k,.040)+.13*glow((u-V(.882,.480))*k,.15))*flame(2,.6));
 // Steam lifts off the water and leans with the air
 V q=V(p.x*2.6-.35*(.8-u.y),p.y*3.0)+V(-T*.018,T*.085);
 float rise=smoothstep(.93,.74,u.y)*smoothstep(.22,.62,u.y)*smoothstep(.14,.34,u.x)*smoothstep(1.02,.86,u.x);
 PAINT(ink(0xeef0fa),.66*rise*smoothstep(.40,.76,mist(q+.5*V(N(q*1.3+T*.05),0))));
 PAINT(C(1,1,1),.64*snow(p));
 return c;
}
