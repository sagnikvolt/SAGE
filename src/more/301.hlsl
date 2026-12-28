// name: Poppy Diary
// effort: 140
// A new painting for the older wallpaper of this name.
#define FOCUS .62
V move(V u){
 V a=u*0;
 // Wind over the field; the tall ones in front answer slowly, all in one piece from the ground up
 float high=smoothstep(1.05,.05,u.y);
 a.x+=.0105*high*wind(u.x*1.3,T*.62-u.y*.6)+.0016*smoothstep(.55,.75,u.y)*wind(u.x*9,T*1.2);
 a.y+=.0020*high*sin(T*.7+u.x*7);
 // Petals as thin as paper
 a+=zone(u,V(.745,.215),V(.205,.240))*V(.0024*sin(u.y*16-T*1.2+u.x*9),.0042*sin(u.x*15-T*1.1))+zone(u,V(.545,.475),V(.165,.180))*V(.0022*sin(u.y*17-T*1.3+u.x*8),.0040*sin(u.x*17-T*1.2+2));
 a+=zone(u,V(.845,.515),V(.130,.130))*V(.0020*sin(u.y*18-T*1.25),.0034*sin(u.x*19-T*1.15+4));
 // Buds nod on their bent necks
 a+=zone(u,V(.925,.365),V(.045,.100))*V(.0050*wind(2,T*.8),.0016*wind(3,T))+zone(u,V(.385,.615),V(.040,.095))*V(.0050*wind(4,T*.8),.0016*wind(5,T))+zone(u,V(.770,.750),V(.034,.085))*V(.0036*wind(6,T*.8),0);
 return a;
}
C life(V u,V p,C c){
 // Sun behind the petals: it glows through where they are thin
 float red=smoothstep(.22,.55,c.r-c.b),thin=smoothstep(.22,.50,c.g);
 float sun=.5+.5*sin(T*.42+p.x*2.6-p.y*2);
 c+=C(1,.42,.12)*red*(.05+.13*sun)*(.35+.65*thin);
 c+=C(1,.90,.72)*.07*beams(p,V(.35,-.35),2)*smoothstep(1,.3,u.y);
 float air=mist(p*V(1.5,3)+V(-T*.030,T*.008));
 PAINT(ink(0xfff1dc),.34*smoothstep(.45,.75,air)*smoothstep(.45,.75,u.y)*smoothstep(1.02,.80,u.y));
 c+=C(1,.90,.62)*.40*sparks(p+3,6.5)*smoothstep(.30,.60,u.y);
 PAINT(ink(0xe5472f),.80*petals(p*.95+5,1.1)*smoothstep(.35,.55,u.x));
 return c;
}
