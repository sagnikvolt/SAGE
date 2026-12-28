// name: Mushroom Village
// shelves: Adventure, Nature
// day: Night, Evening
// effort: 154
// colours: 14283f fdf0d6 ffc866 e06a5a
// night: yes
// dial: 5
// clock: 0.165 0.175
// widgets: 0.17
// stamp: 10
#define FOCUS .62
V move(V u){
 V a=u*0;
 // Fern heads nod, each in its own time
 a+=grow(u,V(.085,.90),V(.075,.46),.0050,.3)+grow(u,V(.160,.86),V(.032,.28),.0040,1.1);
 a+=grow(u,V(.955,1.02),V(.060,.50),.0042,2.0)+grow(u,V(.850,.98),V(.038,.28),.0036,2.8);
 a+=hang(u,V(.900,-.03),V(.110,.24),.0036,3.5)+hang(u,V(.620,-.03),V(.110,.13),.0030,4.2);
 // Clover and flowers by the path
 a+=grow(u,V(.180,1.00),V(.120,.30),.0030,5.0)+grow(u,V(.780,1.00),V(.090,.24),.0030,5.8)+grow(u,V(.415,.72),V(.050,.14),.0026,6.3);
 a+=grow(u,V(.540,.565),V(.048,.10),.0022,7.0);
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 C warm=C(1,.68,.28);
 // Somebody is at home: each window has its own small fire
 c+=warm*(.22*glow((u-V(.675,.315))*k,.045)*flame(1,.6)+.20*glow((u-V(.585,.450))*k,.042)*flame(2,.6)+.20*glow((u-V(.780,.460))*k,.045)*flame(3,.6));
 c+=warm*.075*glow((u-V(.68,.55))*k,.24)*flame(1,.3);
 c+=warm*(.30*glow((u-V(.390,.470))*k,.026)*flame(5,.6)+.28*glow((u-V(.328,.520))*k,.020)*flame(6,.6)+.24*glow((u-V(.268,.495))*k,.018)*flame(7,.6));
 // Night mist between the trees
 float far=smoothstep(.55,.30,u.x+.10*sin(u.y*5))*smoothstep(.12,.4,u.y)*smoothstep(.74,.55,u.y);
 PAINT(ink(0x6f97c2),.42*far*smoothstep(.40,.74,mist(p*V(2.0,5)+V(T*.034,T*.006))));
 c+=C(.45,.65,1)*.10*beams(p,V(-.15,-.2),2)*smoothstep(.7,.2,u.y)*smoothstep(.55,.35,u.x);
 // Fireflies near and far, and spores under the cap
 c+=C(1,.86,.36)*1.15*sparks(p+2,4)*smoothstep(.18,.45,u.y);
 c+=C(1,.90,.55)*.55*sparks(p*1.4+7,7)*smoothstep(.35,.6,u.y);
 // Dew on the clover
 c+=C(.8,.95,1)*.60*gleam(p,75)*smoothstep(.66,.78,u.y);
 return c;
}
