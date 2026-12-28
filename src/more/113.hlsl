// name: Tulip Mill
// shelves: Nature
// day: Morning, Afternoon
// effort: 156
// colours: fff8ee 27406b d3362b e9a93a
// night: no
// dial: 5
// clock: 0.180 0.150
// widgets: 0.17
// stamp: 6
#define FOCUS .66
// Four sails of lattice and canvas. q: from the hub, in heights of the painting. Gives colour and cover.
float4 sails(V q){
 float r=length(q);if(r>.262)return 0;
 q=turn(q,-T*.30);
 // Every quarter is the same sail
 float quarter=floor(atan2(q.x,-q.y)/1.5708+.5);
 V s=turn(q,-quarter*1.5708);float y=-s.y;
 float paint_=N(q*190)*.55+N(V(s.x*420,y*60))*.45;
 float spar=aa(max(abs(s.x)-lerp(.0062,.0034,saturate(y/.25)),max(y-.250,-y)));
 float x=s.x-.004,inside=aa(max(max(-x,x-.036),max(y-.244,.052-y)));
 float bars=max(smoothstep(.0020,.0008,abs(frac(y/.0160)-.5)*.0160),max(smoothstep(.0022,.0010,abs(x-.0345)),smoothstep(.0018,.0007,abs(x-.0175))));
 float canvas=inside*step(x,.0345);
 C wood=lerp(ink(0x4a4250),ink(0x9a8a7c),paint_);
 C cloth=lerp(ink(0xcfc6bd),ink(0xf6efe2),paint_);
 float lit=.86+.14*dot(turn(V(0,-1),quarter*1.5708+T*.30),normalize(V(.6,-.8)));
 C c=lerp(cloth*lit,wood,saturate(bars*.85));
 float a=canvas*(.60+.34*step(x,.0175)+.4*bars);
 c*=.93+.14*N(q*70);
 c=lerp(c,wood*lit,spar);a=max(a,spar);
 float hub=aa(r-.0135);c=lerp(c,lerp(ink(0x4d3a33),ink(0xb08a63),smoothstep(.013,-.010,q.y+q.x)),hub);a=max(a,hub);
 return float4(c,saturate(a));
}
/// The water between its two banks.
float canal(V u){float d=max(0,u.x-.55);return smoothstep(.0,.05,u.x-.60*u.y-.09)*smoothstep(0,.018,u.y-.640-.16*d-.28*d*d);}
V move(V u){
 V a=u*0;
 // Wind over the tulips in long waves, stronger close by
 float field=smoothstep(.55,.66,u.y)*smoothstep(.0,.06,.62*u.y+.12-u.x+.05);
 float near=smoothstep(.55,1.0,u.y);
 a.x+=field*(.0008+.0042*near)*wind(u.y*4-u.x*2,T)*(.6+.4*sin(u.x*24-T*1.3+u.y*13));
 a.y+=field*.0012*near*sin(u.x*31-T*1.5);
 a+=zone(u,V(.610,.520),V(.065,.090))*V(.0014*wind(2,T),.0008*wind(3,T))+zone(u,V(.945,.520),V(.060,.120))*V(.0016*wind(4,T),.0009*wind(5,T));
 a+=ripple(u,.58,.0022)*canal(u);
 // Towers of cloud lean slowly with the wind
 a+=.007*V(N(u*V(5,6)+V(T*.045,0))-.5,.6*(N(u*V(5,6)+V(T*.045,9))-.5))*smoothstep(.52,.40,u.y);
 return a;
}
C life(V u,V p,C c){
 V hub=V(.7536,.2724),k=V(1.7777,1);
 // The mill's body catches the shadow of its sails
 float4 shade=sails((u-hub)*k-V(.012,.016));
 c*=1-.22*shade.a*zone(u,V(.775,.42),V(.075,.22));
 float4 m=sails((u-hub)*k);c=lerp(c,m.rgb,m.a);
 // Their image in the canal
 float water=canal(u);
 V r=(u-V(.758,.865))*k;r.x+=.009*sin(u.y*150+T*1.9)+.006*sin(u.y*83-T*1.3+u.x*20);r.y=-r.y*1.08;
 float4 i=sails(r);
 c=lerp(c,i.rgb*C(.50,.64,.86),i.a*.36*water);
 c+=C(1,.99,.93)*.50*glints(u,.58)*water*cool(c);
 // Cloud shadows cross the fields
 float land=smoothstep(.54,.60,u.y)*(1-water);
 c*=1-.17*land*smoothstep(.45,.70,N(V(p.x*1.6-T*.055,p.y*5)));
 PAINT(ink(0x40609a),.65*birds(V(p.x+.25,p.y+.03),63)*smoothstep(.40,.34,u.x));
 c+=C(1,.95,.75)*.32*sparks(p+2,6)*smoothstep(.5,.7,u.y);
 return c;
}
