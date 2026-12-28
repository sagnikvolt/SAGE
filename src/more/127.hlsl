// name: Ballet Morning
// shelves: Calm
// day: Morning, Afternoon
// effort: 131
// colours: fff3ef 5a3f55 b44f6b d9a566
// night: no
// dial: 1
// clock: 0.200 0.170
// widgets: 0.17
// stamp: 22
#define FOCUS .58
V move(V u){
 V a=u*0;
 // Three curtains of tulle; the air comes in between them
 float one=smoothstep(.555,.585,u.x)*smoothstep(.735,.700,u.x),two=smoothstep(.815,.860,u.x);
 float cloth=(one*smoothstep(.60,.48,u.y)+two*smoothstep(.62,.46,u.y))*smoothstep(-.05,.35,u.y);
 // The window frames show through: they keep still
 cloth*=1-.8*zone(u,V(.615,.24),V(.040,.36));
 a.x+=cloth*(.75+.25*sin(T*.29))*(.0040*sin(u.x*30-T*.95+u.y*3)+.0022*sin(u.x*57+T*.7+u.y*6));
 // The skirt breathes, the loose ends of the ribbons stir
 a+=zone(u,V(.880,.780),V(.160,.200))*V(.0016*sin(T*.7+u.x*14),.0026*sin(T*.55+u.x*17));
 a+=zone(u,V(.345,.790),V(.095,.070))*V(.0008*sin(T*.8),.0034*sin(T*1.1-u.x*36));
 a+=zone(u,V(.735,.925),V(.080,.075))*V(.0008*sin(T*.7),.0028*sin(T*1.0+u.x*34));
 return a;
}
C life(V u,V p,C c){
 // The sun moves behind blossom: its beams open and close over wall and floor
 float ray=(p.x+.15)*.52+(p.y-.38);
 float shaft=N(V(ray*13+T*.045,1))*.6+N(V(ray*31-T*.06,6))*.4;
 float where=smoothstep(.70,.50,u.x)*smoothstep(.02,.4,u.x)*smoothstep(.02,.25,u.y);
 c+=C(1,.80,.56)*.24*where*(shaft-.42);
 float floor_=smoothstep(.54,.62,u.y)*smoothstep(.62,.40,u.x);
 c*=1+floor_*.20*(smoothstep(.3,.7,N(V(p.x*3.4+.2*sin(T*.4),p.y*14+.18*sin(T*.31))))-.5);
 c+=C(1,.90,.72)*.07*(1+sin(T*.33))*glow((u-V(.66,.22))*V(1.777,1),.34);
 // Dust that dances in the light
 c+=C(1,.90,.72)*.80*sparks(p+3,7)*smoothstep(.10,.35,u.x)*smoothstep(.98,.7,u.y);
 c+=C(1,.93,.80)*.45*sparks(p*1.5+8,8)*zone(u,V(.45,.50),V(.40,.42));
 c+=C(1,.95,.93)*.55*gleam(p,95)*zone(u,V(.88,.80),V(.17,.22));
 PAINT(ink(0xf5bccb),.90*petals(p*1.05+6,.9)*smoothstep(.40,.55,u.x));
 return c;
}
