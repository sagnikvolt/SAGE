// name: Night Train
// effort: 148
// A new painting for the older wallpaper of this name.
#define FOCUS .58
float box(V q,V a,V b){V m=.5*(a+b),d=abs(q-m)-.5*(b-a);return aa(max(d.x,d.y)+.0006);}
/// Where the front of the train is; it comes from the left, and a while after the last coach it comes again.
float head(){return -1.05+3.55*frac(T/44+.42);}
/// The train. s: how far behind the front, h: height above the rail. w: how much of it covers the picture.
C train(float s,float h,out float w){
 C c=0;w=0;V q=V(s,h);
 #define PUT(col,a) {float m=saturate(a);c=lerp(c,col,m);w=max(w,m);}
 C iron=ink(0x1a1626),edge=ink(0x6d5f92),lamp=C(1,.74,.36);
 [branch]if(s<.236){
  PUT(iron,box(q,V(.012,.007),V(.160,.014)))
  PUT(iron,saturate(aa((abs(h-.027)-.0125))*step(.030,s)*step(s,.118)))
  PUT(edge,aa(abs(h-.0375)-.0009)*step(.032,s)*step(s,.116))
  PUT(ink(0xc79a52),(aa(abs(s-.052)-.0008)+aa(abs(s-.088)-.0008))*step(.015,h)*step(h,.039))
  PUT(iron,disc(V(s-.030,h-.027),.0125))
  PUT(iron,box(q,V(.040,.036),V(.049,.054))+box(q,V(.0375,.052),V(.0515,.056)))
  PUT(ink(0x8d6a3c),oval(V(s-.072,h-.040),V(.0075,.0065)))
  PUT(iron,oval(V(s-.096,h-.040),V(.0060,.0050)))
  PUT(ink(0x2a1f38),box(q,V(.116,.010),V(.158,.050)))
  PUT(iron,box(q,V(.112,.049),V(.163,.0535)))
  PUT(lamp*1.05,box(q,V(.124,.030),V(.135,.043))+box(q,V(.139,.030),V(.150,.043)))
  PUT(iron,aa(max(abs(h-.006)-.005,s*-1+.004+(.011-h)*-.7))*step(s,.022))
  PUT(ink(0x231a30),box(q,V(.168,.009),V(.228,.036)))
  PUT(edge,box(q,V(.168,.0345),V(.228,.0362)))
  PUT(ink(0x100d18),aa(h-.036-.007*sin((s-.170)*52))*step(.170,s)*step(s,.226)*step(.034,h))
  // Four driving wheels with a rod, small ones before and behind
  for(int i=0;i<3;i++){
   V o=V(s-(.066+.026*i),h-.0112);float r=length(o);
   PUT(ink(0x3b2c4a),aa(r-.0112))
   PUT(iron,aa(abs(r-.0062)-.0030)*(.45+.55*step(.2,frac(atan2(o.y,o.x)/TAU*8-T*1.1))))
  }
  V rod=V(cos(T*7),-sin(T*7))*.0048;
  PUT(ink(0xb9a0c8),box(q-rod,V(.064,.0100),V(.120,.0122)))
  PUT(ink(0x3b2c4a),disc(V(s-.026,h-.006),.0060)+disc(V(s-.042,h-.006),.0060)+disc(V(s-.182,h-.0062),.0062)+disc(V(s-.214,h-.0062),.0062))
 }else{
  float n=floor((s-.236)/.186),x=(s-.236)-n*.186;V o=V(x,h);
  [branch]if(n<6){
   C wall=lerp(ink(0x4b1f3c),ink(0x2c2550),step(4.5,n));
   PUT(iron,box(o,V(-.002,.008),V(.188,.012)))
   PUT(wall,box(o,V(.003,.010),V(.179,.046)))
   PUT(ink(0xcaa15c),box(o,V(.003,.0215),V(.179,.0229)))
   PUT(ink(0x15111f),box(o,V(.000,.045),V(.182,.0478))+box(o,V(.010,.047),V(.172,.0500)))
   PUT(edge,box(o,V(.010,.0495),V(.172,.0505)))
   float m=frac((x-.012)/.0198),id=floor((x-.012)/.0198)+n*11;
   float pane=step(.012,x)*step(x,.170)*aa(max(abs(m-.5)*.0198-.0066,abs(h-.0335)-.0066));
   // Some people are awake, some read, one coach sleeps
   float on=lerp(.30,1,step(.22,rnd(V(id,3))))*(.94+.06*sin(T*.9+id*5));
   C glass=lerp(C(1,.66,.28),C(1,.86,.55),smoothstep(.028,.040,h))*on;
   float who=step(.62,rnd(V(id,9)))*(disc(V((m-.5)*.0198,h-.0320),.0026)+box(V((m-.5)*.0198,h),V(-.0036,.026),V(.0036,.0300)));
   PUT(lerp(glass,ink(0x3a1c2a),.75*saturate(who)),pane)
   PUT(ink(0x3b2c4a),disc(V(x-.024,h-.0060),.0060)+disc(V(x-.042,h-.0060),.0060)+disc(V(x-.140,h-.0060),.0060)+disc(V(x-.158,h-.0060),.0060))
  }
 }
 return c;
}
V move(V u){
 // Reeds stand in front of the water
 V a=ripple(u,.742,.0030)*(1-max(zone(u,V(.05,1.0),V(.30,.24)),zone(u,V(.97,1.0),V(.20,.27))));
 a+=grow(u,V(.080,1.03),V(.105,.23),.0085,.6)+grow(u,V(.220,1.03),V(.070,.10),.0050,1.7)+grow(u,V(.950,1.03),V(.105,.22),.0085,3.1);
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 float front=head(),s=front-p.x,h=.5585-u.y,along=smoothstep(.20,.30,s)*smoothstep(1.40,1.28,s),dark=smoothstep(.36,.22,light(c));
 c+=C(.94,.92,1)*.75*stars(p*.9+3)*dark*smoothstep(.40,.25,u.y);
 V m=(u-V(.865,.110))*k;c+=ink(0xcfc0ff)*(.13*glow(m,.13)+.05*glow(m,.34))*(1+.2*sin(T*.4));
 // Houses in the hills
 c+=C(1,.62,.26)*.35*smoothstep(.18,.40,c.r-c.b)*flame(floor(u.x*14),1)*step(u.y,.56);
 [branch]if(u.y<.562&&u.y>.30){
  // Steam: it rises, spreads and stays behind
  float far=s-.045,wide=.010+.060*(1-exp(-1.7*max(far,0))),up=.058+.075*(1-exp(-2.2*max(far,0)));
  [branch]if(far>-.01&&far<1.5){
   float puff=mist(V(p.x*7-T*.12,u.y*11+T*.10))*.7+N(V(p.x*21-T*.3,u.y*30+T*.35))*.3;
   float body=smoothstep(1.15,.0,abs(h-up)/wide+.95*(1-puff)-.35)*smoothstep(-.01,.012,far)*exp(-1.5*far)*smoothstep(1.5,.95,far);
   PAINT(lerp(ink(0xb7a6dd),ink(0xffd9b0),.45*exp(-9*max(far,0))),.62*body);
  }
  [branch]if(s>0&&s<1.36&&h>-.002&&h<.062){float w;C t=train(s,h,w);c=lerp(c,t,w);}
  // The lamp in front lights the way
  V l=V(-s+.018,h-.030);
  c+=C(1,.82,.50)*(.80*glow(l,.010)+.30*glow(l,.040));
  float way=max(l.x,0);
  c+=C(1,.82,.52)*.30*smoothstep(1,.0,abs(l.y+.10*way)/(.006+.11*way))*step(0,l.x)*exp(-4.5*way);
  c+=C(1,.62,.28)*.10*along*exp(-pow((h-.033)/.035,2));
 }
 // Warm light from the windows lies on the bridge and on the water
 float row=.5+.5*sin((s-.248)*TAU/.0198-1.57);
 c+=C(1,.60,.26)*.16*along*smoothstep(.030,.0,abs(u.y-.572));
 float water=smoothstep(.742,.760,u.y),shake=N(V(u.x*30,u.y*170-T*1.3));
 c+=C(1,.62,.28)*water*along*(.10+.42*smoothstep(.45,.85,shake)*(.55+.45*row))*exp(-pow((u.y-.925)/.055,2));
 c+=ink(0xd9ccff)*water*glints(u,.742)*(.07+.95*exp(-pow((u.x-.810)/.030,2)));
 PAINT(ink(0x8d78c0),.30*smoothstep(.42,.75,mist(p*V(1.4,6)+V(-T*.025,0)))*smoothstep(.065,.0,abs(u.y-.715)));
 c+=C(1,.88,.45)*.70*sparks(p+3,6.5)*smoothstep(.74,.90,u.y);
 return c;
}
