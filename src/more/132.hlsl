// name: Rose Carriage
// shelves: Adventure, Calm
// day: Evening, Night
// effort: 125
// colours: 3b2c4a fdeef0 f0a3ae e8b45c
// night: yes
// dial: 1
// clock: 0.180 0.180
// widgets: 0.165
// stamp: 22
#define FOCUS .68
V move(V u){
 V a=u*0;
 // Roses on the arch, in the urn and by the path
 a+=hang(u,V(.580,-.03),V(.050,.26),.0036,.4)+zone(u,V(.700,.03),V(.110,.080))*V(.0016*wind(1.4,T),.0012*wind(2,T));
 a+=zone(u,V(.930,.080),V(.075,.140))*V(.0020*wind(2.6,T),.0014*wind(3.3,T))+zone(u,V(.968,.36),V(.032,.16))*V(.0022*wind(3.8,T),0);
 a+=zone(u,V(.100,.575),V(.065,.085))*V(.0022*wind(4.4,T),.0012*wind(5,T))+hang(u,V(.150,.60),V(.022,.12),.0028,5.2);
 a+=grow(u,V(.110,1.06),V(.130,.33),.0036,5.9);
 // Curtains behind the open windows
 float window=zone(u,V(.795,.470),V(.095,.105));
 [branch]if(window>0){C v=art(u);a.x+=.0014*window*smoothstep(.10,.22,v.r-v.g)*smoothstep(.20,.10,v.g)*sin(u.x*60-T*.9);}
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 float sky=smoothstep(.50,.38,u.y)*smoothstep(.05,.14,c.b-c.g)*smoothstep(.62,.54,u.x+.25*u.y);
 c+=C(1,.90,.95)*.75*stars(p*1.0+3)*sky*smoothstep(.36,.12,u.y);
 c+=C(1,.90,.80)*.10*glow((u-V(.732,.135))*k,.11)*(1+.15*sin(T*.5));
 // Lamps on the coach, and their light on the stones
 C gold=C(1,.68,.28);float f=flame(1,.8),g=flame(4,.8);
 c+=gold*((.36*glow((u-V(.532,.462))*k,.030)+.15*glow((u-V(.532,.47))*k,.12))*f+(.36*glow((u-V(.884,.468))*k,.030)+.15*glow((u-V(.884,.47))*k,.12))*g);
 float stone=smoothstep(.80,.88,u.y);
 c*=1+stone*.20*((f-1)*glow((u-V(.52,.90))*V(1.2,2),.22)+(g-1)*glow((u-V(.93,.90))*V(1.2,2),.18))*2;
 c+=gold*.05*stone*glow((u-V(.70,.90))*V(1,2.4),.26)*(f+g-1);
 // The castle expects someone
 c+=gold*(.26*glow((u-V(.400,.462))*k,.040))*(1+.12*sin(T*.7));
 // Gold that blinks as you walk past it
 float metal=smoothstep(.22,.42,c.r-c.b)*smoothstep(.40,.60,light(c));
 c+=C(1,.93,.72)*.95*gleam(p,85)*metal*smoothstep(.45,.50,u.x);
 c+=C(1,.86,.45)*.95*sparks(p+2,6.5)*smoothstep(.36,.50,u.y);
 PAINT(ink(0xf4a9b6),.90*petals(p*1.05+3,1.0)*smoothstep(.30,.50,u.x));
 return c;
}
