// name: Watercolour Bloom
// shelves: Nature, Calm
// day: Morning, Afternoon
// effort: 172
// colours: fdf6ee 5b4a4a d6331c a98ad6
// night: no
// dial: 1
// clock: 0.180 0.160
// widgets: 0.16
// stamp: 22
#define FOCUS .62
V move(V u){
 V a=u*0;
 // The whole bed leans with the air, tall flowers furthest; the paper keeps still as it has no lines
 float high=smoothstep(1.02,.10,u.y);
 a.x+=.0085*high*wind(u.x*1.6,T*.72-u.y);
 a.y+=.0018*high*sin(T*.8+u.x*9);
 // Every blossom nods on its own
 a+=zone(u,V(.775,.480),V(.150,.200))*V(.0024*sin(T*.9),.0034*sin(T*.71+1))+zone(u,V(.555,.700),V(.125,.160))*V(.0024*sin(T*.83+2),.0032*sin(T*.67+3));
 a+=zone(u,V(.870,.120),V(.120,.160))*V(.0026*sin(T*.77+4),.0034*sin(T*.63+2))+zone(u,V(.680,.270),V(.110,.160))*V(.0024*sin(T*.88+5),.0032*sin(T*.7+4))+zone(u,V(.345,.550),V(.085,.120))*V(.0026*sin(T*.8+6),.0034*sin(T*.74+5));
 return a;
}
C life(V u,V p,C c){
 // Wet colour: pigment gathers and thins out again
 float dye=1-smoothstep(.0,.30,min(c.r,min(c.g,c.b))-.55);
 float wash=mist(p*3.2+V(T*.030,-T*.022));
 c=lerp(c,pow(saturate(c),1+.55*(wash-.5)*2),.75*saturate(dye+.35));
 // New drops touch the paper, spread and dry
 for(int i=0;i<3;i++){
  float t=T/11+i*.333,id=floor(t);t=frac(t);
  V at=V(.10+.42*rnd(V(id,i)),.62+.26*rnd(V(i+3,id)));
  float r=.012+.085*sqrt(t),d=length((u-at)*V(1.777,1))+.020*(N((u-at)*V(48,27)+id*7)-.5)+.008*(N(u*V(140,80))-.5);
  float body=smoothstep(r,r*.72,d),rim=smoothstep(r*.20,0,abs(d-r*.90));
  C hue=i==0?ink(0xf0a7a0):i==1?ink(0xc3a8e6):ink(0xf3b6cf);
  c*=lerp(1,hue,(.24*body+.26*rim)*smoothstep(0,.05,t)*smoothstep(1,.45,t));
 }
 PAINT(ink(0xee7f6c),.70*petals(p*1.0+7,1.0)*smoothstep(.30,.55,u.x));
 PAINT(ink(0xb79be2),.55*petals(p*1.35+2,.8)*smoothstep(.25,.50,u.x));
 return c;
}
