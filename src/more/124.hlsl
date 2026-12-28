// name: Hydrangea Steps
// shelves: Nature, Calm
// day: Morning, Afternoon
// effort: 171
// colours: f5f9ff 22355e 3d62c6 df8fb4
// night: no
// dial: 1
// clock: 0.155 0.135
// widgets: 0.15
// stamp: 6
#define FOCUS .55
V move(V u){
 V a=u*0;
 // Heavy heads of blossom: they nod slowly, one after the other
 a+=zone(u,V(.110,.720),V(.130,.200))*V(.0026*wind(.4+u.y,T*.8),.0018*wind(1.5+u.x,T*.7));
 a+=zone(u,V(.290,.620),V(.110,.150))*V(.0022*wind(2.1+u.y,T*.8),.0014*wind(2.8,T*.7));
 a+=zone(u,V(.460,.480),V(.085,.130))*V(.0016*wind(3.4,T*.8),.0010*wind(3.9,T*.7));
 a+=zone(u,V(.905,.760),V(.125,.260))*V(.0030*wind(4.6+u.y,T*.8),.0020*wind(5.3+u.x,T*.7));
 a+=zone(u,V(.880,.390),V(.120,.190))*V(.0018*wind(6.0,T*.8),.0012*wind(6.6,T*.7));
 a+=grow(u,V(.040,.70),V(.045,.20),.0036,7.1);
 // The branch over the house
 float bough=smoothstep(.29,.36,u.x)*smoothstep(.66,.54,u.x)*smoothstep(.27,.17,u.y);
 a+=bough*V(.0026*wind(.9+u.y,T),.0048*wind(1.9,T-.6*u.x));
 a+=ripple(u,.365,.0014)*smoothstep(.30,.22,u.x-.10*(.5-u.y))*smoothstep(.56,.47,u.y+.25*max(0,u.x-.10))*(1-zone(u,V(.102,.41),V(.018,.05)));
 a+=zone(u,V(.102,.405),V(.018,.040))*V((u.y-.43)*.06*sin(T*.8),.0012*sin(T*.6));
 return a;
}
C life(V u,V p,C c){
 float sea=smoothstep(.375,.40,u.y)*smoothstep(.60,.48,u.y+.3*max(0,u.x-.08))*smoothstep(.36,.27,u.x)*cool(c);
 c+=C(1,.99,.92)*.72*glints(u,.365)*sea*(.22+.78*glow(V(u.x-.175,0),.085));
 // Shade of leaves wanders over the steps
 float steps=smoothstep(.36,.46,u.y)*smoothstep(.55,.62,u.x+.42*(u.y-.38))*smoothstep(.80,.72,u.x-.05*(u.y-.5))*smoothstep(.12,.02,abs(c.b-c.r)-.02);
 float spot=N(V(p.x*8+.35*sin(T*.45),p.y*15+.28*sin(T*.33+1)));
 c*=1+steps*.30*(smoothstep(.35,.72,spot)-.5);
 c+=C(1,.96,.80)*.09*beams(p,V(.35,-.2),4)*smoothstep(.95,.2,u.y);
 c+=C(1,.97,.85)*.36*sparks(p+9,7)*smoothstep(.3,.6,u.y);
 PAINT(ink(0xa9c0f4),.88*petals(p*1.15+3,.85)*smoothstep(.18,.4,u.y));
 PAINT(ink(0x56749a),.6*birds(V(p.x+.28,p.y+.0),81)*smoothstep(.42,.36,u.x));
 return c;
}
