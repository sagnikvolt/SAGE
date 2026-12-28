// name: Peony Vanity
// shelves: Calm
// day: Evening, Morning
// effort: 167
// colours: f7ece2 3d3329 a15168 b99a5b
// night: no
// dial: 1
// clock: 0.165 0.165
// widgets: 0.14
// stamp: 21
#define FOCUS .60
V move(V u){
 V a=u*0;
 // Silk that breathes with the window
 float cloth=smoothstep(.0,.07,u.x-.715-.05*smoothstep(.1,.7,u.y))*smoothstep(0,.35,u.y)*smoothstep(1.15,.8,u.y)*lerp(1,smoothstep(.925,.965,u.x),smoothstep(.66,.74,u.y));
 float w=sin(u.x*26+u.y*5-T*1.05)+.5*sin(u.x*15-u.y*9-T*.7);
 a+=cloth*(.7+.3*sin(T*.27))*V(.0056*w,.0022*sin(u.x*20-T*.9));
 // Heavy flowers nod on their stems
 a+=zone(u,V(.315,.400),V(.195,.285))*smoothstep(.475,.430,u.x)*V(.0020*wind(.5+u.y,T*.8),.0014*wind(1.6+u.x,T*.7));
 a+=grow(u,V(.375,.40),V(.040,.27),.0026,2.2)+zone(u,V(.215,.560),V(.080,.120))*V(.0016*wind(3,T),.0014*wind(3.5,T));
 // In the mirror a breeze goes through the garden
 float mirror=smoothstep(.0,-.05,length((u-V(.595,.305))*V(1.777,1.02))-.245)*smoothstep(.47,.54,u.x);
 a+=mirror*V(.0020*wind(4+u.y*3,T),.0016*wind(5+u.x*3,T));
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 float f=flame(1,1),g=flame(4,1);
 V a=(u-V(.532,.510))*k,b=(u-V(.585,.600))*k;
 c+=C(1,.62,.24)*((.36*glow(a,.022)+.10*glow(a,.12)+.030*glow(a,.42))*f+(.34*glow(b,.019)+.09*glow(b,.10)+.022*glow(b,.35))*g);
 // Sun in the garden of the mirror comes and goes
 float mirror=smoothstep(.0,-.03,length((u-V(.595,.305))*V(1.777,1.02))-.262);
 c+=mirror*C(1,.94,.72)*.13*(mist(p*V(3,3)+V(T*.05,T*.02))-.35);
 c+=C(1,.94,.80)*.09*beams(V(-p.x,p.y),V(-.95,-.1),6)*smoothstep(.45,.75,u.x);
 // Crystal and pearls
 float bright=smoothstep(.42,.70,light(c));
 float jewel=zone(u,V(.707,.680),V(.050,.130))+zone(u,V(.590,.800),V(.130,.080));
 c+=C(1,.95,.86)*.75*bright*saturate(jewel)*gleam(p,90);
 c+=C(1,.86,.62)*.30*sparks(p+5,8)*smoothstep(.2,.6,u.x);
 PAINT(ink(0xe9b3bd),.90*petals(p*.92+2,1.15)*smoothstep(.62,.5,u.x)*smoothstep(.72,.64,u.y));
 return c;
}
