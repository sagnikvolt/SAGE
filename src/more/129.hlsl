// name: Sunflower Road
// shelves: Nature
// day: Morning, Afternoon
// effort: 164
// colours: fff8e6 4a3b22 976814 6f9c86
// night: no
// dial: 5
// clock: 0.180 0.140
// widgets: 0.17
// stamp: 6
#define FOCUS .66
V move(V u){
 V a=u*0;
 // The tall ones look over the fence and nod; the field behind runs in waves
 a+=grow(u,V(.895,.47),V(.050,.33),.0056,.3)+grow(u,V(.820,.40),V(.036,.22),.0050,1.2)+grow(u,V(.985,.50),V(.040,.25),.0050,2.0);
 float field=smoothstep(.17,.30,u.x)*smoothstep(.70,.60,u.x)*smoothstep(.31,.37,u.y+.10*(u.x-.4))*smoothstep(.52,.44,u.y);
 field*=(1-zone(u,V(.555,.475),V(.075,.080)))*(1-smoothstep(.335,.36,u.x)*smoothstep(.44,.47,u.y));
 a.x+=.0022*field*wind(u.x*3+u.y*2,T);
 a+=zone(u,V(.785,.350),V(.055,.060))*V(.0020*wind(3,T),.0010*wind(3.6,T));
 // Grass by the road
 a+=grow(u,V(.040,1.04),V(.080,.24),.0040,4.2)+grow(u,V(.260,.72),V(.090,.20),.0030,5)+grow(u,V(.950,.88),V(.050,.18),.0030,5.7);
 a+=zone(u,V(.020,.42),V(.040,.16))*V(.0020*wind(6.5,T),.0010*wind(7,T))+zone(u,V(.088,.475),V(.050,.075))*V(.0012*wind(7.6,T),0);
 a+=.008*V(N(u*V(5,6)+V(T*.04,0))-.5,.6*(N(u*V(5,6)+V(T*.04,9))-.5))*smoothstep(.23,.14,u.y)*smoothstep(.40,.52,u.x)*smoothstep(.80,.66,u.x+max(0,u.y-.12)*2);
 return a;
}
C life(V u,V p,C c){
 // Shade of trees that stand beside you moves over the road
 float road=smoothstep(.60,.72,u.y)*smoothstep(1.0,.86,u.x*.9+.25*(1-u.y))*smoothstep(.02,.10,u.x);
 c*=1+road*.22*(smoothstep(.32,.70,N(V(p.x*5+.3*sin(T*.42),p.y*15+.25*sin(T*.31+1))))-.5);
 // Cloud shadows walk over the hills
 float hills=smoothstep(.28,.33,u.y)*smoothstep(.54,.48,u.y)*smoothstep(.42,.34,u.x);
 c*=1-.20*hills*smoothstep(.45,.70,N(V(p.x*2.6-T*.05,p.y*8)));
 // Chrome that blinks
 c+=C(1,.98,.90)*.75*gleam(p,80)*smoothstep(.52,.72,light(c))*(zone(u,V(.80,.72),V(.10,.18))+zone(u,V(.49,.72),V(.10,.18))+zone(u,V(.69,.33),V(.06,.06)));
 // Bees around the flowers, and seeds in the sun
 float bee=0;
 [unroll]for(int i=0;i<4;i++){
  V at=V(.690+.078*i,.325+.05*(i%2))+V(.050*sin(T*(.41+.07*i)+i*2)+.010*sin(T*2.3+i),.055*sin(T*(.53+.05*i)+i)+.010*sin(T*3.1+i*2));
  bee+=glow((u-at)*V(1.777,1),.0042);
 }
 PAINT(ink(0x4a3212),.85*bee);
 c+=C(1,.93,.66)*.42*sparks(p+2,6)*smoothstep(.25,.5,u.y);
 PAINT(ink(0x5a6f8c),.6*birds(V(p.x+.25,p.y+.05),73)*smoothstep(.46,.40,u.x));
 return c;
}
