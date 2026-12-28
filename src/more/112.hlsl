// name: Strawberry Picnic
// shelves: Nature, Calm
// day: Morning, Afternoon
// effort: 176
// colours: fff7ea 3f3a2c c74356 7ea04d
// night: no
// dial: 5
// clock: 0.235 0.135
// widgets: 0.20
// stamp: 10
#define FOCUS .62
V move(V u){
 V a=u*0;
 // The bough: leaves flutter, the apples swing on their stalks
 float bough=smoothstep(.47,.52,u.x)*smoothstep(.88,.74,u.x+.35*u.y)*smoothstep(.42,.30,u.y);
 a+=bough*V(.0026*wind(.3+u.y,T),.0036*wind(1.1,T-u.x));
 a+=hang(u,V(.645,.09),V(.034,.11),.0040,.5)+hang(u,V(.712,.19),V(.034,.11),.0044,1.3)+hang(u,V(.898,.00),V(.034,.11),.0030,2.2);
 // Daisies on long stalks, and the grass around them
 a+=grow(u,V(.115,1.10),V(.115,.40),.0068,.2)+grow(u,V(.250,1.08),V(.075,.28),.0056,1.1);
 a+=grow(u,V(.390,.72),V(.075,.17),.0044,2.0)+grow(u,V(.290,.80),V(.050,.17),.0036,2.8)+grow(u,V(.765,.52),V(.055,.13),.0032,3.6);
 a.x+=.0012*wind(u.y*6,T)*smoothstep(.62,.70,u.y+.30*u.x)*smoothstep(.36,.26,u.x);
 // Slow white clouds
 a.x+=.004*(N(u*V(4,9)+V(T*.03,0))-.5)*smoothstep(.30,.18,u.y)*smoothstep(.48,.40,u.x);
 return a;
}
C life(V u,V p,C c){
 float lake=smoothstep(.500,.520,u.y)*smoothstep(.72,.60,u.y+.28*u.x*0+.10*smoothstep(.2,.6,u.x))*smoothstep(.62,.50,u.x)*cool(c);
 c+=C(1,.99,.92)*.62*glints(u,.49)*lake*(.30+.70*glow(V(u.x-.17,0),.13));
 // Bubbles rise in the lemonade
 V q=(u-V(.853,.72))*V(1.777,1);
 float glass=smoothstep(.052,.040,abs(q.x))*smoothstep(.200,.18,-q.y+.0)*smoothstep(.0,.02,.0-q.y+.02);
 V b=V(q.x*75,q.y*52+T*(.9+.5*rnd(V(floor(q.x*75),1))));float r=rnd(floor(b));
 c+=glass*.30*step(.72,r)*smoothstep(.34,.04,length(frac(b)-.5+.2*sin(r*40)));
 // Sun between the leaves plays on the cloth
 float cloth=smoothstep(.60,.72,u.y)*smoothstep(.28,.42,u.x);
 c*=1+cloth*.15*(smoothstep(.3,.7,N(V(p.x*6+.3*sin(T*.5),p.y*10+.25*sin(T*.36+1))))-.5);
 c+=C(1,.93,.66)*.10*beams(p,V(.55,-.15),4)*smoothstep(.95,.3,u.y);
 c+=C(1,.95,.70)*.42*sparks(p+1,7)*smoothstep(.40,.6,u.y);
 PAINT(ink(0x5c7488),.6*birds(V(p.x+.2,p.y+.02),77)*smoothstep(.50,.46,u.x));
 PAINT(ink(0xfffaf2),.85*petals(p*1.3,.6));
 return c;
}
