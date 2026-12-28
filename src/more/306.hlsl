// name: Saffron Dunes
// effort: 182
// A new painting for the older wallpaper of this name.
#define FOCUS .66
/// The crest that they walk on, and the near dune that hides its beginning
float crestAt(float x){float t=saturate((x-650)/1014);return x<650?684+(650-x)*.05:684-122*pow(t,1.1);}
float nearAt(float x){return x<230?632+pow((230-x)/230,2)*55:632+23*smoothstep(230,450,x)+(x>450?(x-450)*.20:0);}
// Shapes measured in points of the painting (936 high)
float p_aa(float d){return aa(d/936);}
float p_disc(V p,float r){return aa((length(p)-r)/936);}
float p_oval(V p,V r){return aa((length(p/r)-1)*min(r.x,r.y)/936);}
float p_bar(V p,V a,V b,float r){V d=b-a;return p_disc(p-a-d*saturate(dot(p-a,d)/dot(d,d)),r);}
/// A camel, 100 high, its feet at 0. A foot stands still on the sand while the body goes on, then it is lifted and set down in front.
float4 camel(V q,float step_,int load){
 float s=0,back=0;V k=q;float bob=1.6*sin(step_*TAU*2);k.y-=bob;
 [unroll]for(int i=0;i<4;i++){
  float f=frac(step_+(i<2?0.:.5)+(i%2)*.18),hx=i%2?17.:-19.;
  float x=f<.62?lerp(13,-13,f/.62):lerp(-13,13,smoothstep(.62,1,f)),up=f<.62?0:9*sin((f-.62)/.38*3.1416);
  V hip=V(hx,-52+bob),foot=V(hx+x,-1.5-up),knee=(hip+foot)*.5+V(i%2?3.+up*.5:-2.+up*.3,-1);
  float leg=max(p_bar(q,hip,knee,3.6),max(p_bar(q,knee,foot,2.2),p_bar(q,foot,foot+V(3,0),2.2)));
  if(i<2)back=max(back,leg);else s=max(s,leg);
 }
 float nod=2.4*sin(step_*TAU*2+1);
 float b=max(p_oval(k-V(-1,-58),V(28,12)),p_oval(k-V(-3,-70),V(13,12)));
 b=max(b,max(p_bar(k,V(20,-58),V(35,-58),6.2),max(p_bar(k,V(35,-58),V(43+nod*.3,-80+nod*.4),4.6),p_bar(k,V(43+nod*.3,-82+nod*.4),V(55+nod*.3,-79+nod),4))));
 b=max(b,max(p_bar(k,V(-27,-60),V(-31+2*sin(step_*TAU),-43),1.3),p_bar(k,V(42+nod*.3,-86+nod*.4),V(40+nod*.3,-90+nod*.4),1.5)));
 float all=max(s,max(b,back));C c=lerp(ink(0x5e3034),ink(0x85452f),smoothstep(-30,-85,k.y));
 c=lerp(c,ink(0x512a30),back*(1-max(s,b)));
 // Its load: a cloth with a border, and bundles
 float cloth=max(p_oval(k-V(-3,-68),V(16,13)),p_aa(max(abs(k.x+3)-15,abs(k.y+61)-9)));
 C col=load==0?ink(0xb8433f):load==1?ink(0x2f7f86):ink(0xc4772a);
 c=lerp(c,lerp(col,ink(0xf3cf7e),step(.5,frac(k.x*.16))*step(abs(k.y+54),1.6)),cloth);all=max(all,cloth);
 float pack=max(p_oval(k-V(-13,-72),V(9,8)),p_oval(k-V(9,-71),V(8,7)));c=lerp(c,ink(0x93583a),pack);all=max(all,pack);
 // The low sun from the right
 c=lerp(c,ink(0xe58a4e),.62*smoothstep(-.1,1.0,(k.x*.02-k.y*.010)-.7)*(1-back));
 return float4(c,all);
}
/// The one who leads them, with a stick
float4 guide(V q,float step_){
 float f=sin(step_*TAU);V k=q-V(0,.8*abs(f));
 float a=max(p_bar(q,V(0,-24),V(8*f,-2),2.4),p_bar(q,V(0,-24),V(-8*f,-2),2.4));C c=ink(0x4c2830);
 float robe=p_aa(max(abs(k.x+.10*(k.y+30)-1.2*f*smoothstep(-30,-10,k.y))-(4+.13*(k.y+50)),max(-k.y-50,k.y+9)));
 c=lerp(c,ink(0xe9d2b4),robe);a=max(a,robe);
 float head=p_disc(k-V(1,-55),4.6),scarf=max(p_disc(k-V(.3,-57),4.9)*step(k.y,-55),p_bar(k,V(-3,-53),V(-9-2*f,-46),1.8));
 c=lerp(c,ink(0x7a4434),head);c=lerp(c,ink(0xb8433f),scarf);a=max(a,max(head,scarf));
 float stick=p_bar(k,V(11,-38),V(12+5*f,-1),1.1);c=lerp(c,ink(0x4c2830),stick*(1-robe));a=max(a,max(stick,p_bar(k,V(2,-42),V(11,-34),2)));
 c+=C(.16,.08,.02)*smoothstep(-2,5,k.x);
 return float4(c,a);
}
V move(V u){
 V a=0;
 // Hot air over the far dunes
 float hot=smoothstep(.46,.53,u.y)*smoothstep(.625,.55,u.y);
 a.x+=.0016*hot*sin(u.y*210-T*2.3+3*sin(u.x*17+T*.4));
 a.y+=.0011*hot*sin(u.x*60+T*1.9);
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 [branch]if(q0.y>430&&q0.y<740){
  float go=T*21.6+760;                                  // points a second: just as far as their steps reach
  [loop]for(int i=0;i<7;i++){
   float x=frac((go-i*182)/2150.)*2150-190;V d=q0-V(x,crestAt(x)+3);
   [branch]if(abs(d.x)<84&&d.y>-112&&d.y<22){
    d=turn(d,.09*smoothstep(600,760,x));
    float st=T/1.94+i*.37;float4 f=i==0?guide((d-V(-26,0))/.95,T/1.25):camel(d,st,i%3);
    float hide=smoothstep(nearAt(q0.x)+2,nearAt(q0.x)-3,q0.y);
    // Shadow: close under the feet, and long behind them away from the sun
    PAINT(ink(0x7a3b3a),(.46*glow((d-V(-22,5))*V(1,7),44)+.50*glow((d-V(-1,2.5))*V(1,8),i==0?9:27))*hide*step(-1.5,d.y));
    c=lerp(c,f.rgb,f.a*hide);
   }
  }
 }
 V k=V(1.777,1),s=(u-V(.877,.497))*k;
 c+=C(1,.66,.30)*(.13*glow(s,.20)+.10*glow(s,.09))*(1+.45*sin(T*.45));
 float land=smoothstep(.62,.70,u.y);
 // Sand flies along the crests: thin veils, all the way down the slope
 float slope=u.y-.15*sin(u.x*2.1+.4)*0-.055*u.x;
 float veil=N(V(p.x*3.2-T*.42,slope*46))*.6+N(V(p.x*8-T*.95,slope*95+7))*.4;
 float crest=smoothstep(.42,.66,light(c))*land;
 PAINT(ink(0xffdc9a),.62*smoothstep(.50,.80,veil)*crest);
 PAINT(ink(0xffd2a0),.20*smoothstep(.56,.85,veil)*land);
 // Grains that flash in the low sun
 c+=C(1,.84,.50)*.85*gleam(p,105)*land*smoothstep(.30,.60,light(c));
 // Light wanders over the dunes
 c*=1+.13*land*(mist(p*V(.9,1.8)+V(-T*.035,0))-.5);
 PAINT(ink(0xffcdb4),.32*smoothstep(.45,.78,mist(p*V(1.1,5)+V(-T*.028,2)))*smoothstep(.09,.0,abs(u.y-.575)));
 PAINT(ink(0x6a3340),.65*birds(p+V(0,.03),58));
 c+=C(1,.88,.60)*.45*sparks(p+V(T*.02,0),6)*smoothstep(.35,.70,u.y);
 return c;
}
