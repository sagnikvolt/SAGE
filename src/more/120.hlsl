// name: Desert Stars
// shelves: Space, Adventure
// day: Night
// effort: 145
// colours: 0d1238 fff0dc ff9a4d 5fc7d6
// night: yes
// dial: 0
// clock: 0.185 0.165
// widgets: 0.17
// stamp: 20
#define FOCUS .68
V move(V u){
 V a=u*0;
 // The canvas of the tent takes a little wind; so does the dry grass
 a+=zone(u,V(.735,.755),V(.068,.085))*smoothstep(.655,.72,u.y)*V(.0011*sin(T*1.3+u.y*30)*(.6+.4*sin(T*.3)),.0008*sin(T*1.1+u.x*50));
 a+=grow(u,V(.520,.815),V(.034,.080),.0044,.4)+grow(u,V(.890,.88),V(.060,.16),.0052,1.4)+grow(u,V(.800,.875),V(.020,.045),.0030,2.2);
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 float sky=smoothstep(.56,.44,u.y);
 // The Milky Way shimmers: dust that slides through its light
 float way=smoothstep(.10,.32,light(c))*sky;
 c*=1+way*.62*(mist(p*V(6,6)+V(T*.045,-T*.030))-.48);
 c+=way*C(.85,.95,1)*gleam(p,110);
 c+=C(.82,.90,1)*.95*stars(p*1.1)*sky*(1-way);
 // The three large stars
 float t=T*.9;
 [unroll]for(int i=0;i<3;i++){
  V q=(u-(i==0?V(.564,.212):i==1?V(.914,.116):V(.405,.470)))*k;
  float e=.55+.45*sin(t*(1+.23*i)+i*2.1);
  c+=C(1,.93,.80)*e*(.45*glow(q,.010)+.16*glow(q,.034)+.30*glow(q*V(1,9),.026)+.30*glow(q*V(9,1),.026));
 }
 // A shooting star, now and then
 float n=floor(T/13),f=frac(T/13)*13;
 if(f<1.1){
  V at=V(-.75+1.1*rnd(V(n,1)),.05+.16*rnd(V(n,2))),d=normalize(V(.90,.34));
  V q=p-at-d*f*.75;float along=dot(q,-d),off=abs(dot(q,V(-d.y,d.x)));
  c+=C(1,.96,.88)*step(0,along)*smoothstep(.26,0,along)*smoothstep(.0032,.0005,off)*smoothstep(1.1,.7,f)*smoothstep(0,.15,f)*sky;
 }
 // Lantern and the light inside the tent
 c+=C(1,.62,.22)*(.45*glow((u-V(.608,.785))*k,.024)+.13*glow((u-V(.62,.80))*k,.13))*flame(1,1);
 c+=C(1,.60,.20)*.13*glow((u-V(.700,.745))*k,.13)*flame(2,.4);
 // Sand that runs over the crests
 float sand=smoothstep(.60,.70,u.y)*N(V(p.x*16-T*1.5+p.y*30,p.y*110))*N(V(p.x*2.5-T*.35,p.y*7));
 c+=C(1,.55,.32)*.10*smoothstep(.34,.75,sand)*smoothstep(.55,.80,c.r)*smoothstep(.62,.55,u.x+.2*(u.y-.6));
 c+=C(1,.72,.34)*.75*sparks(V(p.x,p.y+T*.02)+3,7)*zone(u,V(.62,.70),V(.12,.20));
 return c;
}
