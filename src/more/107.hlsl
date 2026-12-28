// name: Cherry Tram
// shelves: City lights, Nature
// day: Morning, Afternoon
// effort: 162
// colours: fff4f6 27453a 377d5e f08fb4
// night: no
// dial: 5
// clock: 0.745 0.135
// widgets: 0.80
// stamp: 6
#define FOCUS .35
static const float DOWN=548;
/// The tram comes up the hill, stops, and goes back. All of it grows from the place where the rails meet; `z` says how far it is.
float far(){float t=frac(T/36+.13)*36;return t<15?1+7.5*(1-t/15)*(1-t/15):t<16.5?1:t<32.5?1+7.5*(t-16.5)*(t-16.5)/256:99;}
float4 tram(V q,out float s){
 float z=far();s=1/z;
 [branch]if(z>9)return 0;
 V o=V(128,587),d=q-o;d.x+=2600*pow(max(.20-s,0),2);            // the bend at the end of the street
 float go=saturate(abs(z-1)*3);d.y+=s*go*(1.3*sin(T*9)+.8*sin(T*14.3));d=turn(d,.0035*go*sin(T*5.1));
 V w=(d/s+o-V(250,215));
 if(any(w<0)||w.x>410||w.y>547)return 0;
 if(s>.62)return part(w,V(0,936),V(410,547),DOWN);
 if(s>.31)return part(w*.5,V(420,936),V(205,274),DOWN);
 return part(w*.25,V(630,936),V(102,137),DOWN);
}
V move(V u){
 V a=u*0;
 // Blossom moves more the further it is from the trunk; the tram and its wire stay out of it
 float far=smoothstep(.06,.60,u.x)*smoothstep(.74,.62,u.x)*smoothstep(.30,.16,u.y);
 a+=far*V(.0030*wind(.4+u.x,T),.0052*wind(1.3,T-.8*u.x));
 a+=smoothstep(.17,.08,u.x)*smoothstep(.62,.45,u.y)*smoothstep(.40,.50,u.y)*V(.0024*wind(2,T),.002*wind(3,T));
 // Flowers on the wall and beside it
 a+=grow(u,V(.840,.84),V(.056,.16),.0036,1.2)+grow(u,V(.026,.86),V(.034,.19),.0032,2.0);
 a+=zone(u,V(.930,.520),V(.075,.095))*V(.0024*wind(3.1,T),.0010*wind(4,T));
 a+=grow(u,V(.765,.40),V(.090,.17),.0030,4.2);
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);float s;float4 tr=tram(q0,s);
 // Trunk and flowers at the left stand in front of it
 tr.a*=smoothstep(108,120,q0.x)*smoothstep(.115,.15,s);
 {
  // Its shadow on the road, and blossom that it whirls up
  V d=(q0-V(128,587))/max(s,.01);float under=smoothstep(155,185,d.y+.08*(d.x-300))*smoothstep(235,185,d.y)*smoothstep(90,170,d.x)*smoothstep(560,500,d.x+0*d.y);
  c*=1-.42*under*step(.12,s)*(1-tr.a);
  C k=tr.rgb;float dap=N(V(q0.x/90+T*.1,q0.y/60)+V(far()*2.6,0));k*=.90+.30*smoothstep(.45,.75,dap);
  c=lerp(c,lerp(C(.80,.86,.93),k,saturate(.55+s)),tr.a);
 }
 V k=V(1.777,1);
 c+=C(1,.86,.52)*(.30*glow((q0-V(128,587)-V(412,21)*s)/936,.030)+.10*glow((q0-V(128,587)-V(412,21)*s)/936,.11))*flame(1,0)*smoothstep(.1,.3,s)*(.6+.4*s);
 // Sun through the leaves walks over the road
 float road=smoothstep(.74,.84,u.y)*smoothstep(.02,.12,u.x);
 float spot=N(V(p.x*7+.25*sin(T*.5),p.y*17+.20*sin(T*.37+1)));
 c*=1+road*(1-tr.a)*.20*(smoothstep(.35,.75,spot)-.45);
 c+=C(1,.95,.85)*.06*beams(p,V(-.25,-.25),3)*smoothstep(.9,.3,u.y);
 PAINT(ink(0x4a6a86),.6*birds(V(p.x,p.y+.12),83));
 PAINT(ink(0xffc3d8),.95*petals(p*1.05,1.0));
 PAINT(ink(0xffe4ee),.80*petals(p*1.9+3,.9));
 return c;
}
