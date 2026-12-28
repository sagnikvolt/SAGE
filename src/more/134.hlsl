// name: Rooftop Dusk
// shelves: City lights, Calm
// day: Evening
// effort: 147
// colours: 4a2350 ffeef0 ff9db0 ffc46b
// night: yes
// dial: 4
// clock: 0.200 0.170
// widgets: 0.165
// stamp: 10
#define FOCUS .64
V move(V u){
 V a=u*0;
 // Her hair in the evening wind; both of them breathe
 a+=zone(u,V(.728,.520),V(.032,.080))*smoothstep(.750,.715,u.x)*V(.0050*wind(1,T*1.2),.0028*sin(u.x*90+T*1.7));
 a+=zone(u,V(.760,.530),V(.050,.040))*V(.0012*wind(1.4,T),0);
 a+=breath(u,V(.768,.680),V(.060,.110),.0026,5.2)+breath(u,V(.669,.800),V(.024,.060),.0030,3.6);
 // Cherry trees below, flowers in the pot
 a+=zone(u,V(.070,.880),V(.075,.095))*V(.0022*wind(2,T),.0013*wind(3,T))+zone(u,V(.170,.785),V(.045,.050))*V(.0016*wind(4,T),0)+zone(u,V(.310,.870),V(.045,.070))*V(.0020*wind(5,T),.0011*wind(5.7,T));
 a+=zone(u,V(.940,.640),V(.060,.075))*V(.0020*wind(6,T),.0010*wind(6.8,T));
 // Clouds drift apart slowly
 float sky=smoothstep(.46,.36,u.y)*smoothstep(.815,.74,u.x);
 a+=sky*.0100*V(N(u*V(4,9)+V(T*.035,0))-.5,.5*(N(u*V(4,9)+V(T*.035,9))-.5));
 a+=ripple(u,.560,.0014)*smoothstep(.570,.590,u.y)*smoothstep(.345,.30,u.x+.5*max(0,u.y-.61))*smoothstep(.69,.66,u.y);
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 // Windows go on and off all over town
 float town=smoothstep(.535,.57,u.y)*smoothstep(.93,.90,u.y)*smoothstep(.45,.62,c.r)*smoothstep(.10,.26,c.g-c.b)*(1-zone(u,V(.669,.77),V(.035,.13)));
 float on=N(floor(p*V(70,46))*1.7+T*.16);
 c*=1+town*(.75*smoothstep(.35,.65,on)-.42);
 // The bay keeps the last light
 float sea=smoothstep(.575,.60,u.y)*smoothstep(.345,.30,u.x+.5*max(0,u.y-.61))*smoothstep(.70,.67,u.y);
 c+=C(1,.70,.55)*.30*glints(u,.555)*sea;
 float beat=pow(saturate(.5+.5*sin(T*1.15)),10);
 c+=C(1,.92,.75)*beat*(.8*glow((u-V(.1215,.605))*k,.0045)+.16*glow((u-V(.1215,.605))*k,.030));
 c+=C(1,.70,.36)*(.13*glow((u-V(.965,.42))*k,.10)+.10*glow((u-V(.565,.775))*k,.05))*flame(3,.4);
 // First stars, and an aeroplane on its way
 c+=C(1,.93,.95)*.8*stars(p*.9+5)*smoothstep(.24,.05,u.y)*smoothstep(.88,.84,u.x);
 float t=frac(T/64);V at=V(lerp(-1.0,.75,t),.30-.20*t);
 float lit=smoothstep(0,.05,t)*smoothstep(1,.90,t);
 c+=lit*(C(1,.96,.9)*.7*glow(p-at,.0035)+C(1,.25,.25)*step(.80,frac(T*.8))*glow(p-at,.008));
 PAINT(ink(0xffc3d6),.88*petals(p*1.15+2,.9)*smoothstep(.30,.55,u.y+.3*u.x));
 return c;
}
