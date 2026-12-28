// name: Gull Point
// effort: 153
// A new painting for the older wallpaper of this name.
#define FOCUS .62
float sea(V u){return smoothstep(.622,.636,u.y)*smoothstep(.0,-.05,u.x-lerp(.60,.40,saturate((u.y-.63)/.22))+.085*smoothstep(.84,.90,u.y))*(1-zone(u,V(.22,.99),V(.17,.10)));}
static const float DOWN=164;
/// A gull on its way over the sea: `x` how far along, `y` its height, `big` its size. It beats its wings a few times, then sails on the wind.
void gull(V q,int kind,float start,float speed,float y,float big,C air,inout C c){
 float side=kind?-1:1,way=frac(start+T*speed),x=lerp(-140,1804,kind?1-way:way);
 V at=V(x,y+34*sin(way*17+start*9)+9*sin(T*.8+start*30));
 V d=(q-at)/big;[branch]if(dot(d,d)>7200)return;
 d=turn(d,-side*.16*cos(way*17+start*9));
 float beat=sin(T*7.4+start*40)*smoothstep(-.1,.45,sin(T*.52+start*21)),r=max(abs(d.x)-7,0);
 // The wings: up and down about the shoulder, the tips a little late
 d.y+=d.x<0||d.x>=0?-r*(.62*beat+.10*sin(T*1.1+start*9))+r*r*.006*cos(T*7.4+start*40)*smoothstep(-.1,.45,sin(T*.52+start*21)):0;
 d.y-=2.6*beat;
 float4 f=kind==0?part((d+V(74,57))*2,V(0,936),V(276,164),DOWN):kind==1?part((d*.72+V(26,31))*2,V(284,936),V(112,124),DOWN):part((d*.86+V(42,38))*2,V(404,936),V(164,128),DOWN);
 c=lerp(c,lerp(f.rgb,air,.10+.25*saturate(1-big)),f.a);
}
/// Water that is thrown up where a wave meets the rocks
void spray(V q,V at,V size,float phase,inout C c){
 V d=(q-at)/size;[branch]if(abs(d.x)<1.2&&d.y>-1.5&&d.y<.4){
  float t=frac(T/6.2+phase),up=smoothstep(0,.16,t)*smoothstep(.75,.2,t),rise=sqrt(saturate(t*3))-t*t*2.2;
  // Jets that fan out, finer towards their tips, and drops that fly off
  float fan=d.x/(.55+.6*saturate(-d.y)),seed=floor(T/6.2+phase)*3+phase*31;
  float top=rise*1.35*(1-.8*d.x*d.x)*(.30+1.0*N(V(fan*7,seed))*(.55+.75*N(V(fan*21,seed+4))));
  float fine=N(V(fan*30,d.y*11+t*26+seed))*.6+N(V(d.x*52,d.y*40+t*50))*.55,in_=top+d.y;
  float a=smoothstep(.40,.05,d.y)*smoothstep(1.1,.6,abs(d.x))*smoothstep(-.10,.45,in_)*smoothstep(.30,.95,fine+.42*saturate(in_*1.4)-.12);
  c=lerp(c,ink(0xffe9dc),saturate(a*up*1.15)*.80);
 }
}
V move(V u){
 V a=u*0;
 float w=sea(u);
 a+=ripple(u,.622,.0024)*w;
 // Long waves come in
 a.y+=w*smoothstep(.70,.80,u.y)*.0065*sin(u.x*9+u.y*22-T*.75);
 // Grass on the cliff bends in gusts; the rocks do not
 float grass=smoothstep(.0,.16,u.y-(1.0-.43*(u.x-.42)/.58))*(1-zone(u,V(.868,.895),V(.115,.135)));
 a.x+=grass*(.0050*wind(u.x*1.6,T*.95-u.y*2)+.0016*wind(u.x*8,T*1.5));
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1),q0=u*V(1664,936);
 float w=sea(u);
 // The waves roll in towards the rocks
 [branch]if(w>.01){
  float deep=smoothstep(.62,1,u.y),x=frac(T/4.4),z=frac(x+.5);V o=-V(.030+.055*deep,.004+.030*deep)*lerp(.25,1,deep);
  V heave=V(0,.006*deep*sin(u.x*11+u.y*20-T*1.1));
  V e=u+o*(x-.5)+heave,f=u+o*(z-.5)+heave;
  C m=lerp(art(e),art(f),smoothstep(.12,.88,abs(2*x-1)));
  c=lerp(c,m,w*sea(e)*sea(f));
 }
 spray(q0,V(850,662),V(62,64),.1,c);spray(q0,V(996,690),V(58,66),.55,c);spray(q0,V(880,780),V(92,84),.32,c);spray(q0,V(318,895),V(120,60),.8,c);
 c+=C(1,.72,.38)*w*glints(u,.622)*(.12+.95*exp(-pow((u.x-.372)/.045,2)));
 float foam=smoothstep(.50,.72,light(c))*w;
 c+=C(1,.94,.90)*.18*foam*(.5+.5*sin(T*.8+u.x*14));
 // Warm clouds glow and fade
 float sky=smoothstep(.62,.45,u.y);
 c+=C(1,.62,.36)*.11*sky*(mist(p*V(1.2,2.8)+V(-T*.025,0))-.45);
 V s=(u-V(.372,.562))*k;c+=C(1,.62,.28)*.16*glow(s,.10)*(1+.4*sin(T*.5));
 C air=ink(0xefb090);
 [branch]if(u.y<.70){
  gull(q0,2,.62,.016,215,.55,air,c);gull(q0,1,.18,.019,300,.72,air,c);gull(q0,2,.24,.021,345,1.0,air,c);gull(q0,0,.05,.017,250,.60,air,c);gull(q0,0,.42,.024,400,1.25,air,c);
 }
 // The beam goes round: long at the sides, a flash as it passes us
 V d=(u-V(.7900,.256))*k;float turnd=T*.62,x=cos(turnd),front=saturate(sin(turnd));
 for(int i=0;i<2;i++){
  float side=i?-1:1,along=d.x*side/(abs(x)+.05);
  float on=step(0,x*side),wide=.010+.060*max(along,0);
  c+=C(1,.86,.56)*on*.42*abs(x)*smoothstep(1,.1,abs(d.y+.05*d.x*side)/wide)*smoothstep(.0,.03,along)*exp(-1.9*max(along,0))*smoothstep(1.0,.5,max(along,0));
 }
 c+=C(1,.82,.48)*(.32*glow(d,.030)+.55*pow(front,14)*glow(d,.060)+.22*pow(front,8)*glow(d,.20));
 float lit=smoothstep(.25,.5,c.r-c.b)*zone(u,V(.868,.495),V(.05,.06));
 c+=C(1,.6,.25)*.12*lit*flame(2,1);
 c+=C(1,.86,.55)*.40*sparks(p+5,6)*smoothstep(.70,.85,u.y)*smoothstep(.42,.6,u.x);
 return c;
}
