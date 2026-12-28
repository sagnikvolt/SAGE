// name: Marble Tide
// shelves: Calm
// day: Morning, Afternoon
// effort: 160
// colours: fdf6f3 3f3447 a45b75 c79a55
// night: no
// dial: 1
// clock: 0.24 0.24
// widgets: 0.18
// stamp: 1
#define DRAWN
// Ink poured on resin, drawn out by a slow tide.
C draw(V u,V p){
 V q=turn(p,-.45)*V(1.0,2.1)+V(2,1);
 V w=V(mist(q*1.3+V(T*.022,0)),mist(q*1.3+V(5,-T*.018)));
 V z=q+1.55*(w-.5)+.10*V(sin(q.y*3+T*.12),sin(q.x*3-T*.10));
 float a=mist(z*1.35+3),b=N(z*3.1+a*2);
 C c=lerp(ink(0xfcf6f2),ink(0xf0c9cd),smoothstep(.40,.60,a));
 c=lerp(c,ink(0xb77f9f),smoothstep(.55,.72,a)*.85);
 c=lerp(c,ink(0x5a5288),smoothstep(.66,.84,a)*.75);
 c=lerp(c,ink(0xc9dbe2),smoothstep(.42,.24,a)*.85);
 // White cells where the colours part
 c=lerp(c,C(1,.985,.97),.65*smoothstep(.10,.0,abs(b-.52))*smoothstep(.34,.5,a));
 // Hair-fine lines that follow the current
 c*=1-.09*smoothstep(.55,1,sin(a*92+b*7));
 // Veins of gold leaf: thin, broken, and bright where the light passes
 float v=abs(a-.545+.020*(b-.5)),leaf=smoothstep(.0105,.0045,v)*smoothstep(.22,.46,N(z*6+9));
 float run=pow(saturate(.5+.5*sin(p.x*3.4-p.y*2.2-T*.42+b*3)),6);
 C g=lerp(ink(0x9a6a2a),ink(0xe9c06d),.35+.65*N(p*70))+C(1,.84,.55)*.36*run;
 c*=1-.16*smoothstep(.022,.008,v);
 c=lerp(c,g,leaf);
 // Resin is wet: one broad, soft reflection
 float l=(w.x-.5)*1.6+(p.x*.55-p.y)*.55+.18*sin(T*.09);
 c+=.10*exp(-pow((l+.10)*5.5,2))+C(1,.90,.68)*.65*gleam(p,64)*smoothstep(.03,.0,v);
 return c*(1-.12*dot(u-.5,u-.5));
}
