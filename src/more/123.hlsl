// name: Bunny Meadow
// shelves: Nature, Calm
// day: Morning
// effort: 154
// colours: fdf4e9 4b3f36 b6496e 86a267
// night: no
// dial: 5
// clock: 0.205 0.125
// widgets: 0.17
// stamp: 10
#define FOCUS .60
V move(V u){
 V a=u*0;
 // The small one sleeps, the big one keeps watch: breath, a nose that never rests, an ear that turns
 a+=breath(u,V(.390,.675),V(.105,.145),.0052,3.7)+breath(u,V(.742,.690),V(.095,.140),.0036,2.9);
 float sniff=smoothstep(.1,.6,sin(T*.53)+.3*sin(T*.19));
 a.y+=.0017*zone(u,V(.553,.462),V(.022,.030))*sin(T*11)*sniff;
 float turn_=pow(saturate(sin(T*.37)),24)+pow(saturate(sin(T*.23+2)),30);
 a.x+=.0085*zone(u,V(.712,.235),V(.046,.150))*turn_*smoothstep(.40,.16,u.y);
 a.x-=.0060*zone(u,V(.645,.215),V(.030,.130))*pow(saturate(sin(T*.29+4)),30)*smoothstep(.38,.16,u.y);
 // A butterfly that opens and closes its wings
 float fly=zone(u,V(.360,.378),V(.034,.060));
 a+=fly*V((u.x-.358)*.42*(.5+.5*sin(T*5.2)),0)+fly*.0035*V(sin(T*1.1),sin(T*1.7));
 // Grass, clover, buttercups
 a+=grow(u,V(.560,.45),V(.115,.46),.0044,.6)*smoothstep(.16,.02,u.y)+grow(u,V(.930,.62),V(.085,.62),.0050,1.4);
 a+=grow(u,V(.180,1.02),V(.110,.36),.0046,2.1)+grow(u,V(.290,.88),V(.040,.32),.0036,2.8)+grow(u,V(.850,1.04),V(.110,.34),.0050,3.5);
 a+=grow(u,V(.630,1.02),V(.055,.19),.0040,4.3)+grow(u,V(.505,1.02),V(.070,.18),.0036,5.0)+grow(u,V(.060,.85),V(.060,.28),.0034,5.7);
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1),s=(u-V(.243,.250))*k;
 c+=C(1,.72,.46)*(.12*glow(s,.05)+.08*glow(s,.28))*(1+.1*sin(T*.4));
 float far=smoothstep(.22,.34,u.y)*smoothstep(.62,.48,u.y)*smoothstep(.56,.46,u.x)*(1-zone(u,V(.358,.378),V(.040,.070)));
 PAINT(ink(0xfbe9df),.50*far*smoothstep(.40,.72,mist(p*V(2.1,7)+V(T*.026,0))));
 c+=C(1,.90,.66)*.10*beams(p,V(-.46,.24),5)*smoothstep(.25,.4,u.y);
 // Dew
 c+=C(1,1,.94)*.75*gleam(p,60)*smoothstep(.66,.80,u.y);
 // Seeds that sail through the light
 PAINT(C(1,.99,.95),.75*sparks(p*.9+4,5)*smoothstep(.12,.4,u.y));
 PAINT(ink(0x8a7580),.55*birds(V(p.x+.25,p.y+.05),75)*smoothstep(.50,.42,u.x));
 return c;
}
