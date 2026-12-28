// name: Moon Phases
// shelves: Space, Calm
// day: Night, Evening
// effort: 82
// colours: 0d1c30 f7efdc e3b659 4d7ba0
// night: yes
// dial: 0
// clock: 0.180 0.150
// widgets: 0.13
// stamp: 14
#define FOCUS .50
static const float SEA=.676;
V move(V u){
 V a=u*0;float d=max(0,u.y-SEA),w=smoothstep(0,.03,d);
 // Long swells: every golden line is the crest of a wave
 a.y+=w*(.0035+.030*d)*(.7*sin(u.x*9-T*.55+u.y*22)+.3*sin(u.x*19+T*.42-u.y*31));
 a*=smoothstep(1,.96,u.y);
 a.x+=w*smoothstep(0,.04,min(u.x,1-u.x))*(.004+.030*d)*sin(u.y*24-T*.48+u.x*4);
 a+=ripple(u,SEA,.0016)*w;
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1),at=V(.5015,.396);
 float sky=smoothstep(SEA,SEA-.01,u.y),gold=smoothstep(.10,.32,c.r-c.b);
 // Light wanders through the phases, from new to new
 float turn_=frac(T/15.0)*1.30-.15,x=(u.x-.19)/.625;
 float band=smoothstep(.125,.070,abs(u.y-.404))*sky;
 float now=glow(V(x-turn_,0),.085);
 c*=1+band*gold*(.55*now-.10);
 c+=C(1,.76,.36)*.16*now*glow(V((u.y-.404),0),.085)*sky;
 float r=length((u-at)*k);
 c+=C(1,.78,.40)*(.11*smoothstep(.40,.10,r)*smoothstep(.094,.104,r)+.03*glow(V(r,0),.45))*(1+.30*sin(T*.42));
 // It runs down the rays into the water
 float run=.5+.5*sin(r*34-T*1.9);
 c*=1+sky*gold*smoothstep(.51,.53,u.y)*1.15*run*run*smoothstep(.42,.12,r);
 float path=glow(V(u.x-.5015,0),.075+.05*(u.y-SEA)),sea=1-sky;
 c+=C(1,.80,.42)*sea*(.62*glints(u,.66)*path+.16*glints(u,.66)*gold);
 c+=C(1,.88,.58)*.80*gleam(p,95)*sea*path;
 c+=C(.92,.94,1)*.80*(stars(p*1.0+1)+.5*stars(p*1.8+6))*sky*smoothstep(.60,.40,u.y)*(1-gold)*smoothstep(.095,.12,r);
 // A shooting star now and then
 float t=frac(T/27)*16;V m=p-V(.15+.62*t,.05+.20*t);V q=normalize(V(.62,.20));
 float along=dot(-m,q),side=m.x*q.y-m.y*q.x;
 c+=C(1,.93,.78)*sky*step(t,1)*smoothstep(.20,0,along)*step(0,along)*exp(-abs(side)*430)*sin(t*3.14);
 return c;
}
