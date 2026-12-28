// name: Starwhale
// effort: 200
// A new painting for the older wallpaper of this name.
#define FOCUS .6
static const float DOWN=944;
#define LID V(507,1752),V(92,70),DOWN
#define CALF V(0,1752),V(381,128),DOWN
#define ARM V(383,1752),V(122,92),DOWN
/// Rounds of 66 seconds: the calf swims behind its mother, runs ahead to her face, is greeted, falls back and turns a somersault.
float now(){return frac(T/66)*66;}
/// How far an eye is shut
float blink(float t,float every){return smoothstep(.16,.05,abs(frac(t/every)-.5)*every);}
/// The whale swims to the right through a sky that goes by. Its own place wanders a little; the beat runs from the chest to the tail.
float4 whale(V q){
 float beat=T*1.05;
 V m=V(960+46*sin(T*.11),452+34*sin(T*.17+1)-10*sin(beat-.6));
 V d=q-m;
 [branch]if(abs(d.x)>690||abs(d.y)>450)return 0;
 d=turn(d,.055*sin(T*.17+2.4)+.018*sin(beat));
 V o=d+V(960,452);                                   // where it is in the painting
 // Body: a wave in height, from the shoulders (x=1150) to the flukes (x=360)
 float s=saturate((1130-o.x)/760),flip=0;
 float w=s*s*78*sin(beat-s*2.3)+s*8*sin(beat*2-s*4)*s;
 V a=V(0,w);a.x+=s*s*24*cos(beat-s*2.3);
 // The flukes fold after the beat
 float fl=smoothstep(560,380,o.x);a.y+=fl*fl*30*sin(beat-3.5);
 float up=smoothstep(330,215,o.y)*smoothstep(570,650,o.x)*smoothstep(700,680,o.x);a.y+=up*20*sin(beat-3.4);
 // The far one, seen from below
 V g=o-V(1290,545);float far=saturate(dot(g,normalize(V(1,.75)))/200);
 a+=far*smoothstep(520,575,o.y)*V(-16*far*cos(beat*.5+.2),44*far*sin(beat*.5+.2));
 float4 all=part(o+a-V(345,200),V(0,936),V(1235,520),DOWN);
 // She blinks, and shuts her eyes for long when her calf is there
 [branch]if(abs(o.x-1266)<46&&abs(o.y-375)<35){
  float t=now(),shut=max(blink(T,6.3),smoothstep(31,31.7,t)*smoothstep(34.6,34,t));
  float4 lid=part(o-V(1220,340),LID);all.rgb=lerp(all.rgb,lid.rgb,lid.a*smoothstep(3,-3,o.y-lerp(338,412,shut)));
 }
 // The near flipper rows from the shoulder at 1175,470: the arm turns, its end follows late, like a wing in water
 V f=o-V(1175,470);float along=saturate(length(f)/480),row=beat*.5-.6;
 f=turn(f,-(.17*sin(row)+.26*along*along*sin(row-.9)-.05));f*=1+.06*along*cos(row);
 float4 fin=part(f+V(1175,470)-V(725,435),V(0,1460),V(490,285),DOWN);
 float l=1+.22*cos(row-.4)*along;                    // it catches the light as it turns
 all.rgb=lerp(all.rgb,fin.rgb*l,fin.a);all.a=max(all.a,fin.a);
 return all;
}
/// Where the calf is, and in w how fast it hurries
float3 path(float t){
 float go=smoothstep(12,24,t)-smoothstep(37,53,t),near=smoothstep(24,30,t)*smoothstep(42,36,t),r=6.2832*smoothstep(55.5,60.5,t);
 V at=V(505+885*go,712-70*sin(3.1416*go)+22*sin(t*.55)-48*near)+V(18*sin(t*.31),0)+74*V(sin(r),cos(r)-1);
 return float3(at,r);
}
float4 calf(V q,out V d){
 float t=now();float3 a=path(t),b=path(t+.25);V v=(b.xy-a.xy)*4;d=q-a.xy;
 [branch]if(dot(d,d)>290*290)return 0;
 bool roll=a.z>.001&&a.z<6.282;float hurry=saturate(v.x/90),beat=T*2.1+3.2*smoothstep(12,24,t)*6;
 d=turn(d,roll?a.z:-clamp(v.y/140,-.35,.35)-.05*sin(beat-.5));d.y+=5*sin(beat-.7);
 float s=saturate((70-d.x)/250);V o=d;
 o.y+=s*s*(30+14*hurry)*sin(beat-s*2.4);o.x+=s*s*9*cos(beat-s*2.4);
 float4 f=part(o+V(200,72),CALF);
 // It blinks; its eye lies at 108,-23
 V e=(o-V(108,-23))/V(9.5,8.5);f.rgb=lerp(f.rgb,ink(0x2b6f92),smoothstep(1.15,.8,length(e))*max(blink(T+1,4.1),smoothstep(31,31.7,t)*smoothstep(34.6,34,t)));
 // The flipper beats from the shoulder
 V m=o-V(62,10);float l=saturate(length(m)/110),row=beat*.62;m=turn(m,-(.30*sin(row)+.45*l*sin(row-.9)));
 float4 w=part(m+V(112,8),ARM);w.rgb*=1+.22*cos(row-.4)*l;
 return float4(lerp(f.rgb,w.rgb,w.a),max(f.a,w.a));
}
V move(V u){return 0;}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 // The clouds go by below, the nearer the faster; the nebula hardly
 [branch]if(u.y>.52){
  float deep=smoothstep(.52,1.05,u.y),x=frac(T/6.),z=frac(T/6.+.5);V o=V(.100*deep+.010,0);
  V e=u+o*(x-.5),f=u+o*(z-.5)+V(0,.006*deep);e.x=1-abs(1-e.x);f.x=1-abs(1-f.x);e.x=abs(e.x);f.x=abs(f.x);
  c=lerp(c,lerp(art(e),art(f),smoothstep(.12,.88,abs(2*x-1))),smoothstep(.52,.58,u.y));
 }
 C sky=c;float4 wh=whale(q0);c=lerp(c,wh.rgb,wh.a);
 float teal=smoothstep(.09,.22,c.g-c.r),in_=wh.a;
 float dark=smoothstep(.26,.12,light(c))*(1-teal*in_);
 // Light runs from the head to the tail
 float run=pow(.5+.5*sin(T*.85+u.x*8.5),5);
 c+=C(.25,1,.92)*teal*in_*(.03+.17*run)*(.3+light(c));
 // The stars it carries
 float star=smoothstep(.62,.88,light(c))*in_*smoothstep(.66,.60,u.x+.1*u.y);
 c+=C(.85,1,1)*star*.55*(.5+.5*sin(T*1.6+u.x*70+u.y*50));
 c+=C(.7,1,1)*.75*gleam(p,60)*teal*in_;
 // The calf, with stardust running off its tail
 V cd;float4 cf=calf(q0,cd);
 V tail=q0-path(now()).xy;                              // measured from the calf, without its turn: the dust has no edge
 [branch]if(tail.x<-90&&tail.x>-520&&abs(tail.y)<230){float hush=smoothstep(.0,.05,path(now()).z)*smoothstep(6.283,6.23,path(now()).z);[loop]for(int i=0;i<10;i++){float g=frac(T*.42+i*.1),r=rnd(V(i,floor(T*.42+i*.1)));V e=tail-V(-185-210*g,(r-.5)*(24+110*g)-10);c+=(1-hush)*C(.75,.95,1)*(1-g)*smoothstep(0,.15,g)*(.9*glow(e,3.2)+.25*glow(e,10));}}
 {C l=cf.rgb*1.06;l+=C(.25,1,.92)*.16*pow(.5+.5*sin(T*1.7+cd.x*.022),6)*smoothstep(-.05,.15,l.g-l.r);l+=C(.8,1,1)*.5*smoothstep(.62,.9,light(l))*(.5+.5*sin(T*2.3+cd.x*.3))*smoothstep(110,60,cd.x);c=lerp(c,l,cf.a);in_=max(in_,cf.a);dark*=1-cf.a;}
 // Its trail of dust
 float trail=0;
 c+=C(.75,.90,1)*(1.1*gleam(p+V(T*.004,0),95)+.8*sparks(p*1.3+2,9))*trail;
 c+=C(.92,.94,1)*.85*stars(p*.95+V(T*.006,0))*dark*(1-in_);
 // Dust of stars that streams back from the flukes and fades
 {
  V d=(q0-V(560,470-60*sin(T*1.05-2.3)))/936;float back=-d.x,wide=.03+.20*max(back,0);
  float in2=smoothstep(-.02,.06,back)*smoothstep(.62,.15,back)*exp(-pow(abs((d.y+.16*back*back-.02)/wide),2.));
  V g=V(p.x+T*.085,p.y+.012*sin(p.x*9+T))*46;float r=rnd(floor(g));V f=frac(g)-.5+.3*sin(V(r*63,r*91));
  c+=C(.75,.92,1)*in2*(1-in_)*(smoothstep(.55,1,r)*(1.3*glow(f,.055)+.35*glow(f,.16))*(.5+.5*sin(T*2+r*70))+.05);
 }
 // The nebula breathes, lightning-soft light in the clouds
 float violet=smoothstep(.04,.20,c.r-c.g);
 c*=1+.26*violet*(mist(p*2.2+V(T*.03,-T*.02))-.45);
 float low=smoothstep(.60,.80,u.y);
 PAINT(ink(0x7d74dc),.24*low*smoothstep(.48,.80,mist(p*V(1.2,3)+V(-T*.035,T*.006))));
 c+=ink(0xb48cff)*.10*low*pow(.5+.5*sin(T*.37+p.x*2),6);
 // A shooting star now and then
 float t=frac(T/13+.35);V d=p-V(-.75+1.5*t*2.2,.03+.40*t);d=turn(d,-.12);
 c+=C(.9,.95,1)*.8*smoothstep(.0022,0,abs(d.y))*smoothstep(-.17,0,d.x)*step(d.x,0)*smoothstep(0,.04,t)*smoothstep(.40,.25,t)*dark;
 return c;
}
