// name: Ribbon Aurora
// shelves: Space, Calm, Nature
// day: Night, Evening
// effort: 184
// colours: 1a0d2c f3efff 7fe6cf e07fc4
// night: yes
// dial: 0
// clock: 0.180 0.150
// widgets: 0.17
// stamp: 20
#define FOCUS .60
static const float SHORE=.757;
/// 1 on open sky and on its image: a violet with hardly any green in it, unlike rock, snow and wood.
float open_(C c){return smoothstep(.74,.64,c.g/max(c.r,.02))*smoothstep(.98,1.12,c.b/max(c.r,.02));}
/// Three ribbons of light. Each is a bright hem with a veil of fine rays that stands on it.
C lights(V p){
 C c=0;
 [unroll]for(int i=0;i<3;i++){
  float x=p.x+.13*sin(p.x*2.3+T*.09+i*2)+.05*sin(p.x*5.1-T*.13+i);
  float hem=(i==0?.520:i==1?.365:.235)+.070*sin(x*2.0+T*.11+i*2.2)+.034*sin(x*4.7-T*.17+i*1.3)-.06*p.x;
  float up=hem-p.y,tall=.27+.08*sin(x*1.7+T*.07+i);
  [branch]if(up>-.06){
   float rays=.38+1.05*N(V(x*30+i*9+T*.22,T*.10+i))*(.40+.70*N(V(x*8-T*.12,i+T*.06)));
   float veil=smoothstep(-.014,.012,up)*exp(-max(up,0)/tall*2.4)*rays;
   float strong=(.62+.38*sin(x*2.6+T*.06+i*2.4))*lerp(.50,1,smoothstep(-.75,.0,p.x));
   C low=i==0?C(.22,1,.66):i==1?C(.26,.92,.86):C(1,.46,.80),high=i==0?C(.30,.46,.95):i==1?C(.80,.36,.92):C(.52,.30,.95);
   c+=strong*(lerp(low,high,saturate(up/tall*1.1))*veil*1.05+low*.22*exp(-abs(up)*50));
  }
 }
 return c;
}
static const float DOWN=288;
#define VESSEL V(0,936),V(220,286),DOWN
#define VESSEL_ 0,936,220,286
#define PUP V(491,936),V(156,66),DOWN
#define PUP_ 491,936,156,66
#define FACE V(649,936),V(59,64),DOWN
#define FACE_ 649,936,59,64
#define REEF V(222,936),V(267,69),DOWN
#define REEF_ 222,936,267,69
/// Where the boat is: it crosses the lake in a minute and comes again. Its water line, at its middle.
V ship(){return V(1900-frac(T/60.)*2600,745+1.7*sin(T*1.1));}
/// The boat with its sail up. `d` from the middle of its water line.
float4 boat(V d,C sky){
 d.y-=4.5;
 float4 f=part(d+V(109,279),VESSEL);
 // The sail is full of wind and glows in the colours of the sky
 V s=d-V(-18,-49);float h=saturate(-s.y/196.),leech=(1-h)*(118+9*sin(T*.9))+24*sin(h*3.14)*(1+.10*sin(T*1.7+h*5))+4,foot=s.x*.14-4;
 float in_=smoothstep(-1.2,.6,s.x)*smoothstep(leech+.8,leech-.8,s.x)*smoothstep(1,-1,s.y+foot-7*sin(saturate(s.x/118)*3.14))*step(-196,s.y);
 float w=saturate(s.x/max(leech,1));
 C k=lerp(ink(0xb9a6c8),ink(0x54406e),smoothstep(.1,1,w+.18*sin(T*.9+h*4)))*(.80+.10*sin(w*9+h*3-T*1.1));
 k+=ink(0xffb45c)*.55*exp(-dot(s-V(-6,-46),s-V(-6,-46))/3200.);k+=sky*(.35+.25*w);
 k*=1-.16*smoothstep(1.2,.2,abs(frac(h*5+.05*w)-.5)*39);
 k*=C(.74,.70,.80);f.a*=1-step(3.5,s.x)*step(d.y,-55-.19*(d.x+18));
 f.rgb=lerp(k,f.rgb,f.a*step(in_*.5,f.a*(s.x<8?1:step(-26,s.y)*.9)));f.a=max(f.a,in_*.97);
 return f;
}
V move(V u){
 V a=u*0;
 float w=smoothstep(SHORE,SHORE+.04,u.y);
 a+=ripple(u,SHORE,.0020)*w;
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);float open=max(open_(c),smoothstep(.014,0,u.y-(u.x<.6?.32:.258))),water=smoothstep(SHORE-.002,SHORE+.004,u.y);
 float sky=open*(1-water),deep=open*water;
 // In the lake the same lights lie upside down and waver
 V q=p;
 if(u.y>SHORE){
  float d=u.y-SHORE;
  q=V(p.x+.012*sin(d*(150-190*d)+T*1.3+3*sin(p.x*5+T*.3))*smoothstep(0,.08,d),SHORE-d*2.1+.012*sin(d*210-T*1.6+p.x*9)*smoothstep(0,.08,d));
 }
 C light_=lights(q);
 c+=light_*(sky+deep*.55);
 // Snow and rock take a little of the colour
 float land=(1-open);
 c+=c*light_*land*1.1+light_*land*.035*smoothstep(.2,.5,light(c));
 c+=C(.88,.90,1)*.85*stars(p*1.05)*sky*saturate(1-2.2*light(light_))*smoothstep(.62,.35,u.y);
 c+=(.05+light_*.9)*.42*glints(u,SHORE)*water;
 // The boat, its image, and the light of its lantern
 V q0=u*V(1664,936),at=ship(),d=q0-at;float rock=.022*sin(T*.9)+.010*sin(T*1.7),f=flame(2,.7);C veil=light_*.26+C(.11,.21,.24);
 float lean=rock-.035;V lamp=at+turn(V(-52,-88),-lean)*V(1,1);
 [branch]if(d.y>0&&abs(d.x)<190){
  float y=d.y;V m=V(d.x+(1.5+y*.030)*sin(y*.42-T*2.3+d.x*.02)+2*sin(y*.13+T),-y*1.12);m=turn(m,lean);
  float4 r=boat(m,veil);c=lerp(c,r.rgb*C(.60,.58,.72),r.a*.72*smoothstep(290,90,y));
 }
 [branch]if(d.y<9&&d.y>-300&&abs(d.x)<190){
  V m=d;m=turn(m,lean);float4 r=boat(m,veil);c=lerp(c,r.rgb,r.a*smoothstep(1,-1,d.y));
 }
 // Its wake: two lines that open behind it
 [branch]if(d.y>-6&&d.y<60&&d.x>-112&&d.x<620){
  float back=d.x+104,wide=back*.052,l=exp(-abs(d.y-3-wide)*.55)+.6*exp(-abs(d.y-1-wide*.35)*.8);
  c+=(C(.75,.72,.95)*.24+veil*.35)*l*smoothstep(560,40,back)*smoothstep(-4,14,back)*(.55+.45*sin(back*.11-T*3+d.y*.4));
 }
 V g=(q0-lamp)/936;c+=C(1,.66,.28)*(.42*glow(g,.020)+.13*glow(g,.10))*f;
 V i=(q0-V(lamp.x+3*sin(q0.y*.3+T*2),2*at.y-lamp.y+8))/936;c+=C(1,.66,.28)*.26*glow(i*V(1,.45),.020)*f*(.6+.4*sin(q0.y*.55-T*2.4));
 // The pup follows the lantern, then listens to the wash on the rock.
 V z=q0-V(310,888);
 [branch]if(abs(z.x)<175&&z.y>-173){
  float close=glow(at-V(620,745),323);
  float wash=glow(at-V(35,745),182);
  float phase=length(z*V(.19,1))*.52-T*3.2;
  c+=C(.35,.59,.68)*(.08+.29*wash)*smoothstep(.64,1,sin(phase))*glow(z*V(.18,1),24)*smoothstep(170,137,abs(z.x));
  float mirror=smoothstep(-1,1,z.y);
  V b=V(z.x+mirror*(1+z.y*.1+wash*3)*sin(z.y*.5-T*2.4),-abs(z.y));
  float4 stone=part(b+V(133,66),REEF);
  C tint=C(.63,.60,.78)+C(.30,.16,.04)*close*f;
  float shade=glow((b+V(8,53))*V(.096,1),7);
  C mat=stone.rgb*tint*(1-.69*shade);
  float breath=1.75*sin(T*1.94);
  V body=b+V(89,104);
  body.y+=breath*smoothstep(62,12,body.y);
  body.y+=5*sin(T*2.4)*smoothstep(35,0,body.x)*wash;
  float4 pup=part(body,PUP);
  mat=lerp(mat,pup.rgb*tint,pup.a);
  V neck=b-V(40,-85-breath);
  neck=turn(neck,-.49+.56*close+.14*wash+.052*sin(T*1.35));
  float4 head=part(neck+V(21,47),FACE);
  mat=lerp(mat,head.rgb*tint,head.a);
  c=lerp(c,mat*(1-.38*mirror),max(max(head.a,pup.a),stone.a)*(1-.32*mirror));
 }
 float line_=exp(-abs(u.y-SHORE)*36);
 PAINT(ink(0x9a86c4),.34*line_*smoothstep(.35,.75,mist(p*V(2.2,9)+V(T*.03,0))));
 return c;
}


