// name: Ink Koi
// shelves: Nature, Calm
// day: Morning, Evening
// effort: 163
// colours: f3e8d6 2a2724 bf3424 8a8378
// night: no
// dial: 2
// clock: 0.180 0.190
// widgets: 0.165
// stamp: 14
#define FOCUS .66
static const float DOWN=376;
/// The koi swims round, now wider, now closer. Where its mouth is at a time:
float turned(float t){return t*.200+.16*sin(t*.55);}
V middle(float t){return V(690+60*sin(t*.061),545+24*sin(t*.083+1));}
V mouth(float t){float g=turned(t);return middle(t)+258*V(cos(g),-sin(g));}
/// Its ink: it only ever darkens the paper. In the sheet it is straight, here it is bent along its way.
C koi(V q){
 V d=q-middle(T);float r=length(d);
 [branch]if(abs(r-258)>176)return 1;
 float x=frac((turned(T)+atan2(d.y,d.x))/TAU)*TAU*258/.82+36,y=(258-r)/.82;
 float e=saturate(x/840),push=T*.55,beat=T*2.1+.9*sin(push);
 y+=(4+58*e*e)*sin(beat-e*4.4)*(.75+.25*cos(push));
 float fin=smoothstep(110,190,x)*smoothstep(470,300,x)*smoothstep(50,125,abs(y));
 x-=fin*26*sin(beat*.5+(y>0?0.:1.6));
 float4 f=part(V(x,y+186),V(0,936),V(843,373),DOWN);
 return lerp(1,f.rgb,f.a);
}
V move(V u){
 V a=u*0;
 // Bamboo: leaves dance, the canes hardly move
 float tip=zone(u,V(.645,.250),V(.085,.180));
 [branch]if(tip>0){C v=art(u);tip*=1-smoothstep(.12,.30,v.r-v.g);}
 a+=tip*V(.0050*wind(.4,T),.0085*wind(1,T));
 a+=zone(u,V(.760,.060),V(.075,.110))*V(.0030*wind(2,T),.0036*wind(2.4,T))+zone(u,V(.965,.260),V(.045,.200))*V(.0026*wind(3,T),.0040*wind(3.5,T))+zone(u,V(.920,.800),V(.050,.110))*V(.0024*wind(4,T),.0036*wind(4.4,T))+zone(u,V(.870,.470),V(.045,.060))*V(.0018*wind(5,T),.0028*wind(5.4,T));
 return a;
}
C life(V u,V p,C c){
 // Where its mouth touches the surface rings stay behind and open, drawn with a dry brush
 V q0=u*V(1664,936);float brush=0;
 for(int i=0;i<4;i++){
  float a=T/3.4-i,t=(frac(a)+i)/4;V q=(q0-mouth(floor(a)*3.4))*V(1,1.7)/936;
  float l=length(q);
  [branch]if(abs(l-.03-.42*t)<.022)l+=.010*(N(q*11)-.5),brush+=smoothstep(.006+.007*t,0,abs(l-.03-.42*t))*smoothstep(0,.06,t)*pow(1-t,1.5)*smoothstep(.22,.55,N(V(atan2(q.y,q.x)*7+i,l*26)));
 }
 float dry=1;
 float paper=smoothstep(.62,.80,light(c));
 c*=1-.36*brush*dry*paper;
 // The ink
 c*=koi(q0);
 // The sun bleeds a little into the paper
 float d=length((u-V(.574,.172))*V(1.777,1));
 float red=smoothstep(.20,.45,c.r-c.g);
 c*=lerp(1,C(1,.90,.87),.35*(.5+.5*sin(T*.45))*smoothstep(.24,.12,d)*(1-red));
 c*=1+red*.10*(mist(p*6+V(T*.05,-T*.03))-.5);
 // Ink clouds under water, hardly there
 float cloud=smoothstep(.52,.80,mist(p*V(1.7,3.2)+V(-T*.028,T*.006)))*smoothstep(.45,.70,u.y)*smoothstep(.12,.40,u.x);
 c*=1-.075*cloud*paper;
 PAINT(ink(0x3a3632),.50*petals(p*.95+4,.85)*smoothstep(.45,.62,u.x));
 return c;
}
