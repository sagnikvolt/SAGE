// name: Papercut Moon
// shelves: Calm, Adventure
// day: Night, Evening
// effort: 127
// colours: 1b2350 f4f0ff ffcf7a 8f9ad6
// night: yes
// dial: 0
// clock: 0.190 0.190
// widgets: 0.17
// stamp: 14
#define FOCUS .68
/// A paper star on its thread: it swings, and turns so that it looks narrower.
V star(V u,V at,float phase){
 V a=u*0,d=u-at;
 [branch]if(abs(d.x)<.036&&d.y<.075){
  float swing=wind(phase,T*.7);
  a.x=.0060*swing*smoothstep(.036,.018,abs(d.x))*saturate((d.y+at.y)/at.y)*smoothstep(.075,.050,d.y);
  a.x+=d.x*(.75-.75*cos(T*.55+phase*2.3))*zone(u,at,V(.030,.055))*.8;
 }
 return a;
}
V move(V u){
 V a=u*0;
 a+=star(u,V(.547,.278),.3)+star(u,V(.603,.487),1.5)+star(u,V(.655,.126),2.6)+star(u,V(.877,.080),3.4)+star(u,V(.916,.418),4.3);
 // Paper clouds slide in front of the moon
 float slide=.0085*sin(T*.21)*zone(u,V(.655,.375),V(.185,.110))+.0085*sin(T*.18+2)*zone(u,V(.915,.265),V(.160,.150));
 [branch]if(slide!=0){C v=art(u);a.x+=slide*smoothstep(.06,-.04,v.r-v.b);}
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 float sky=smoothstep(.52,.40,u.y);
 float r=length((u-V(.771,.310))*k);
 c+=C(1,.80,.45)*(.10*smoothstep(.42,.20,r)*smoothstep(.195,.215,r)+.05*smoothstep(.21,.19,r))*(1+.45*sin(T*.45));
 // Lamps behind the layers of paper
 float lamp=smoothstep(.0,.22,c.r-c.b)*smoothstep(.50,.58,u.y);
 c*=1+lamp*.24*sin(T*.6+u.x*11+u.y*7);
 c+=C(1,.70,.35)*.10*lamp;
 // The river: a strip of foil
 float river=smoothstep(.34,.60,light(c))*smoothstep(.83,.86,u.y)*smoothstep(.30,.34,u.x)*smoothstep(.62,.56,u.x);
 c+=C(1,.90,.70)*.55*river*glints(u,.80);
 float flow=N(V(p.x*7+p.y*5,p.y*20-T*.9));
 c*=1+river*.35*(flow-.5);
 float dark=smoothstep(.34,.24,light(c))*sky;
 c+=C(1,.92,.72)*.75*stars(p*.95+2)*dark;
 c+=C(1,.86,.52)*.80*gleam(p,60)*smoothstep(.10,.3,c.r-c.b)*sky;
 // Snippets of paper sink through the night
 PAINT(ink(0xdfe3ff),.62*petals(p*1.3+5,.62)*smoothstep(.25,.45,u.x));
 c+=C(1,.84,.50)*.60*sparks(p+7,6)*smoothstep(.55,.75,u.y);
 return c;
}
