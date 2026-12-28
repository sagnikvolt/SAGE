// name: Kintsugi
// shelves: Calm
// day: Morning, Evening
// effort: 113
// colours: 4a3b32 f7ece0 d9a441 2f4a6b
// night: yes
// dial: 2
// clock: 0.200 0.180
// widgets: 0.17
// stamp: 14
#define FOCUS .66
V move(V u){
 V a=u*0;
 // The bough is held by the vase; its tip has the longest way
 float bough=smoothstep(.815,.50,u.x)*smoothstep(.425,.375,u.y)*smoothstep(.40,.46,u.x);
 a+=bough*V(.0014*wind(1,T*.8),.0080*wind(.3,T*.75));
 a+=zone(u,V(.785,.105),V(.050,.085))*V(.0024*wind(2,T*.9),.0010*wind(3,T));
 // Its shadow follows, softer and later
 float shade=smoothstep(.62,.72,u.x)*smoothstep(.56,.48,u.y)*(1-zone(u,V(.840,.40),V(.060,.26)))*(1-bough);
 a+=shade*V(.0040*wind(.8+u.x,T*.75-.6),.0046*wind(1.6+u.y,T*.75-.6));
 return a;
}
C life(V u,V p,C c){
 // The gold in the cracks: light travels along it
 float gold=smoothstep(.16,.34,c.r-c.b)*smoothstep(.02,.10,c.r-c.g)*smoothstep(.30,.55,c.r);
 float bowl=smoothstep(1.0,.90,length((u-V(.614,.70))/V(.165,.185)))*smoothstep(.575,.60,u.y);
 float vase=smoothstep(1.0,.88,length((u-V(.844,.62))/V(.070,.185)))*smoothstep(.42,.45,u.y);
 float where=max(bowl,vase)*gold;
 float run=frac(T/9.0),line_=(u.y-.42)/.45;
 c+=C(1,.74,.28)*where*(.12+.10*sin(T*.7)+.70*glow(V((line_-1.25+run*1.7)*.8,0),.085));
 c+=C(1,.90,.62)*where*.9*gleam(p,120);
 // Sun through leaves on the wall
 float wall=smoothstep(.72,.66,u.y)*smoothstep(.30,.60,u.x+.3*(.5-u.y));
 c*=1+.20*wall*(N(V(p.x*2.4+.2*sin(T*.33),p.y*3+.2*sin(T*.27+1)))-.5)*smoothstep(.25,.5,light(c));
 // Glaze that shines
 c+=C(.55,.72,1)*.05*bowl*(.5+.5*sin(T*.5+u.x*9))*smoothstep(.05,.2,c.b-c.r);
 c+=C(1,.90,.72)*.60*sparks(p+3,7)*smoothstep(.35,.6,u.x)*smoothstep(.9,.6,u.y);
 PAINT(ink(0xf3c4c4),.90*petals(p*1.05+8,.95)*smoothstep(.46,.52,u.x)*smoothstep(.92,.86,u.y));
 return c;
}
