// name: Seaside Window
// shelves: Calm, Nature
// day: Morning, Afternoon
// effort: 120
// colours: f7faff 23446b 1b7c91 e0709c
// night: no
// dial: 1
// clock: 0.365 0.125
// widgets: 0.365
// stamp: 12
#define FOCUS .60
V move(V u){
 V a=u*0;
 // The curtain fills with air: waves run down it and grow towards its free edge
 float cloth=smoothstep(.0,.075,u.x-.650-.300*u.y)*smoothstep(.82,.70,u.y-.10*(u.x-.85))*smoothstep(0,.30,u.y);
 float w=sin(u.y*7.5-T*1.15+u.x*9)+.45*sin(u.y*13-T*1.75-u.x*15);
 a+=cloth*(.75+.25*sin(T*.31))*V(.0072*w,.0034*sin(u.x*17-T*1.2));
 // Sweet peas in their glass, bougainvillea outside
 a+=grow(u,V(.700,.605),V(.066,.17),.0036,.7);
 a+=grow(u,V(.225,.70),V(.085,.17),.0032,1.9)+hang(u,V(.520,-.03),V(.040,.32),.0036,2.7);
 a+=grow(u,V(.520,.66),V(.060,.11),.0026,3.4);
 // The sea and the small boat
 float sea=smoothstep(.355,.385,u.y)*smoothstep(.625,.54,u.y)*smoothstep(.34,.44,u.x+.35*(u.y-.45))*smoothstep(.582,.550,u.x);
 float boat=zone(u,V(.490,.392),V(.020,.045));
 a+=ripple(u,.35,.0017)*sea*(1-boat);
 a+=boat*V((u.y-.41)*.05*sin(T*.9),.0016*sin(T*.7));
 return a;
}
C life(V u,V p,C c){
 float sea=smoothstep(.36,.40,u.y)*smoothstep(.625,.54,u.y)*smoothstep(.33,.44,u.x+.35*(u.y-.45))*smoothstep(.580,.550,u.x)*cool(c);
 c+=C(1,1,.96)*.65*glints(u,.35)*sea*(.35+.65*glow(V(u.x-.545,(u.y-.41)*.6),.075));
 // Light on the sill moves as the leaves outside do
 float sill=smoothstep(.70,.78,u.y)*smoothstep(.62,.45,u.x);
 c*=1+sill*.10*(N(V(p.x*5+.3*sin(T*.45),p.y*9+.2*sin(T*.33)))-.5);
 V q=(u-V(.494,.690))*V(1.777,1);
 c=lerp(c,C(1,.99,.97),saturate(.42*(steam(q+V(.010,0),0)+.6*steam(q-V(.012,0),2.4))));
 // Dust in the sun
 c+=C(1,.93,.75)*.22*sparks(p+2,8)*smoothstep(.25,.5,u.y);
 PAINT(ink(0x5b7da3),.65*birds(V(p.x+.22,p.y+.02),67)*smoothstep(.17,.19,u.x)*smoothstep(.565,.55,u.x));
 return c;
}
