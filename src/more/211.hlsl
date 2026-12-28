// name: Lace Mandala
// shelves: Calm
// day: Morning, Afternoon
// effort: 157
// colours: 3c5a78 fbfaf5 ecc6ce c9b48a
// night: no
// dial: 1
// clock: 0.200 0.190
// widgets: 0.17
// stamp: 22
#define FOCUS .66
static const V LACE=V(.7125,.459);
float things(V u){
 // Lace, flowers and ferns lie on the silk: about a ring
 float r=length((u-V(.700,.475))*V(1.777,1));
 return smoothstep(.52,.44,r);
}
V move(V u){
 V a=u*0,k=V(1.777,1),d=(u-LACE)*k;float r=length(d);
 // The lace turns a little, there and back
 [branch]if(r<.228)a+=(turn(d,.16*sin(T*.21))-d)/k*smoothstep(.228,.212,r);
 // Air under the silk: long slow swells
 // The rim of the painting stays in its place
 float cloth=(1-things(u))*smoothstep(0,.09,min(min(u.x,1-u.x),min(u.y,1-u.y)));
 a+=cloth*V(.0085*sin(u.x*5+u.y*7-T*.50)+.0040*sin(u.x*11-u.y*6-T*.37),.0100*sin(u.x*6+u.y*5-T*.44+1)+.0045*sin(u.y*13-T*.6));
 // Dry petals lift at their edges
 a+=zone(u,V(.580,.685),V(.060,.095))*V(.0016*sin(T*.8),.0022*sin(T*.63))+zone(u,V(.885,.485),V(.048,.080))*V(.0016*sin(T*.7+2),.0022*sin(T*.57+1))+zone(u,V(.747,.190),V(.036,.060))*V(.0014*sin(T*.9+4),.0018*sin(T*.7+3));
 a+=zone(u,V(.830,.150),V(.090,.160))*V(.0010*wind(1,T*.7),.0014*wind(2,T*.7))+zone(u,V(.840,.750),V(.090,.150))*V(.0010*wind(3,T*.7),.0014*wind(4,T*.7))+zone(u,V(.500,.720),V(.055,.120))*V(.0010*wind(5,T*.7),.0014*wind(6,T*.7));
 return a;
}
C life(V u,V p,C c){
 // Sheen that runs over the folds
 float silk=smoothstep(.06,.18,c.b-c.r),g=p.x*.55+p.y*.85;
 float s=.6*N(V(g*3.4-T*.13+.5*N(p*2),1))+.4*N(V(g*8-T*.21,p.x*1.5));
 c*=1+silk*.46*(s-.47);
 c+=C(.75,.88,1)*.07*silk*smoothstep(.55,.85,s);
 // Window light with the shade of a tree wanders over everything
 float tree=N(V(p.x*4+.35*sin(T*.4),p.y*5+.3*sin(T*.31+2)));
 c*=1+.13*(tree-.5);
 c+=C(1,.96,.86)*.05*smoothstep(.45,.8,N(V(p.x*1.6-p.y*1.2+T*.03,3)));
 // Pearls and threads that blink
 float white=smoothstep(.62,.82,light(c));
 c+=C(1,.98,.94)*.85*gleam(p,85)*white*things(u);
 c+=C(1,1,.95)*.38*gleam(p+5,110)*things(u);
 PAINT(ink(0xf0c3cb),.80*petals(p*.95+9,.95)*smoothstep(.40,.55,u.x));
 c+=C(1,.96,.86)*.45*sparks(p+4,6.5);
 return c;
}
