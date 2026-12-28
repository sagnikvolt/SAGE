// name: Stitched Meadow
// shelves: Nature, Calm
// day: Morning, Afternoon
// effort: 101
// colours: f1e3c8 4d3f2c b93353 6f86c4
// night: no
// dial: 1
// clock: 0.190 0.140
// widgets: 0.15
// stamp: 6
#define FOCUS .60
/// A stitched bee bobs along its thread.
V bee(V u,V at,float phase){return zone(u,at,V(.036,.066))*V(.0050*sin(T*.8+phase),.0120*sin(T*1.5+phase)+.0016*sin(T*11+phase));}
V move(V u){
 V a=u*0;
 // The flowers are sewn on, yet a breeze goes through them
 float bed=smoothstep(.47,.66,u.y+.16*smoothstep(.40,.05,u.x))*smoothstep(1.06,.82,u.y);
 a+=bed*V(.0040*wind(u.x*2.4,T*.8-u.y)+.0012*sin(u.x*33-T*1.2),.0010*sin(T*.9+u.x*17));
 a+=zone(u,V(.188,.560),V(.090,.140))*V(.0022*sin(T*.8),.0034*sin(T*.67+1))+zone(u,V(.745,.780),V(.105,.140))*V(.0022*sin(T*.72+2),.0034*sin(T*.6+3))+zone(u,V(.950,.510),V(.055,.070))*V(.0030*wind(4,T),.0016*wind(5,T));
 a+=grow(u,V(.055,.75),V(.065,.42),.0040,1)+grow(u,V(.330,.66),V(.055,.18),.0030,2.4)+grow(u,V(.730,.66),V(.045,.14),.0030,3.2);
 a+=bee(u,V(.702,.378),0)+bee(u,V(.785,.275),2.4);
 // The sun rocks to and fro
 V k=V(1.777,1),d=(u-V(.895,.148))*k;float r=length(d);
 [branch]if(r<.195)a+=(turn(d,.13*sin(T*.42))-d)/k*smoothstep(.195,.165,r);
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 // Silk thread shines where the light passes
 float thread=smoothstep(.10,.28,max(c.r,max(c.g,c.b))-min(c.r,min(c.g,c.b)));
 float band=.6*N(V((p.x*.8+p.y*.5)*3.0-T*.11,1))+.4*N(V((p.x*.8+p.y*.5)*7-T*.17,4));
 c*=1+(.10+.26*thread)*(band-.46);
 c+=C(1,.95,.80)*.42*thread*gleam(p,95);
 float r=length((u-V(.895,.148))*k);
 c+=C(1,.80,.34)*(.07*glow(V(r,0),.11)+.05*glow(V(r,0),.30))*(1+.4*sin(T*.6));
 // Soft shade of leaves over the linen
 c*=1+.10*(N(V(p.x*2.2+.3*sin(T*.3),p.y*2.8+.3*sin(T*.23+1)))-.5)*(1-thread);
 c+=C(1,.93,.74)*.45*sparks(p+3,6.5)*smoothstep(.25,.6,u.y);
 return c;
}
