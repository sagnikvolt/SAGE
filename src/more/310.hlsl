// name: Pearl Bath
// effort: 159
// A new painting for the older wallpaper of this name.
#define FOCUS .55
V move(V u){
 V a=u*0;
 a+=hang(u,V(.940,-.04),V(.110,.76),.0110,.5)+hang(u,V(.690,-.03),V(.050,.38),.0075,1.8)+hang(u,V(.500,-.04),V(.060,.18),.0050,2.7);
 a+=grow(u,V(.900,1.05),V(.280,.42),.0085,3.4)+grow(u,V(.080,1.05),V(.130,.50),.0080,4.5)+grow(u,V(.280,1.04),V(.110,.20),.0060,5.2)+grow(u,V(.560,1.0),V(.180,.60),.0040,6);
 return a;
}
C life(V u,V p,C c){
 // Sun through the tall window
 float ray=beams(p,V(.62,-.30),2);
 c+=C(1,.97,.74)*.20*ray*smoothstep(1.05,.1,u.y)*smoothstep(.10,.5,u.x);
 PAINT(ink(0xf6fbe8),.30*smoothstep(.45,.78,mist(p*V(1.3,2)+V(T*.020,-T*.022))));
 c+=C(1,1,.80)*.40*sparks(p+3,6)*smoothstep(.15,.4,u.y);
 // Soap bubbles rise: the room upside down and small inside, colours that swim, the window as a bright spot
 for(int i=0;i<10;i++){
  float r=.026+.066*pow(rnd(V(i,2)),1.6),slow=25+14*rnd(V(i,5)),t=frac(T/slow+i*.381+.13);
  V at=V(-.72+1.50*frac(i*.618+.21)+.035*sin(T*.37+i*2.3),1.12-1.30*t);
  V d=p-at;d*=1+.035*V(sin(T*1.7+i),-sin(T*1.7+i));
  float l=length(d)/r;
  [branch]if(l<1.02){
   float in_=aa((l-1)*r),e=l*l;V n=d/r;
   C back=art(saturate(u-d*V(.5625,1)*(1.15+1.6*e)));
   C b=lerp(c,back,.42)*1.02;
   float film=l*1.5+.55*mist(n*1.6+V(T*.13+i,-T*.09))+.25*n.y+i*.17;
   C rain=.5+.5*cos(TAU*(film+C(0,.33,.62)));
   b+=(rain-.56)*(.05+.40*pow(l,5));
   b+=C(1,1,1)*.26*pow(l,14);
   V g=n-V(.42,-.46);b+=C(1,1,.96)*(.85*glow(turn(g,.75)*V(1,2.3),.13)+.10*glow(g,.26));
   b+=C(1,1,.96)*.22*glow(n+V(.50,-.54),.11);
   b*=1-.16*smoothstep(.70,.96,l);
   c=lerp(c,b,in_*smoothstep(0,.02,t));
  }
 }
 return c;
}
