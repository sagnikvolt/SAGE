// name: Ice Palace
// shelves: Adventure, Nature
// day: Night
// effort: 200
// colours: 16264f f2f8ff 7fe0dc f0a6cf
// night: yes
// dial: 0
// clock: 0.170 0.170
// widgets: 0.16
// stamp: 17
#define FOCUS .70
static const float DOWN=396;
#define REEDS 11
static const float4 REED_AT[11]={float4(834,936,109,221),float4(1446,936,83,162),float4(945,936,181,192),float4(319,1174,91,149),float4(1128,936,194,180),float4(745,1174,40,74),float4(412,1174,80,116),float4(0,1174,147,157),float4(1596,936,68,117),float4(494,1174,101,109),float4(597,1174,146,80)};
static const float4 REED_ON[11]={float4(-6,572,6,850),float4(43,634,55,880),float4(79,607,61,868),float4(127,663,110,880),float4(160,644,158,868),float4(105,729,125,872),float4(210,719,215,890),float4(303,699,293,900),float4(261,732,290,895),float4(327,758,330,900),float4(378,800,400,892)};
static const int REED_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,3,7,9,10,10,10,10,10,10,10,10,10,10,10,10,10,15,22,28,32,33,33,33,33,33,33,33,33,33,33,33,33,38,45,52,58,61,62,62,62,62,62,62,62,62,62,62,62,63,66,72,78,81,82,82,82,82,82,82,82,82,82,82,82};
static const int REED_IN[82]={0,1,2,0,1,2,4,2,4,4,0,1,2,3,5,0,1,2,3,4,5,6,2,3,4,6,7,8,4,6,7,8,7,0,1,2,3,5,0,1,2,3,4,5,6,2,3,4,6,7,8,9,4,6,7,8,9,10,7,9,10,10,3,3,4,6,3,4,6,7,8,9,4,6,7,8,9,10,7,9,10,10};
#define SKY V(0,936),V(832,236),DOWN
#define SKY_ 0,936,832,236
#define GLIDE V(149,1174),V(168,150),DOWN
#define GLIDE_ 149,1174,168,150
#define STAND V(1531,936),V(63,158),DOWN
#define STAND_ 1531,936,63,158
#define TURN V(1324,936),V(120,172),DOWN
#define TURN_ 1324,936,120,172
/// Rounds of 48 seconds: she glides over the ice in long bows, turns on the spot, and glides on.
float now(){return frac(T/48)*48;}
V move(V u){return u*0;}
/// Curtains of light: a few bands whose lower edge swings, with rays that run along them
C aurora(V u){
 C a=0;
 [unroll]for(int i=0;i<3;i++){
  float t=T*(.050+.014*i)+i*2.7,x=u.x*(1.5+.35*i);
  float edge=.255+.055*i+.060*sin(x*2.6+t*2.1)+.028*sin(x*6.1-t*3.3+i)+.012*sin(x*13+t*4.1);
  float h=(edge-u.y)/(.17+.05*sin(x*3+t));
  float ray=.55*N(V(x*17+t*2.2+1.5*sin(t),i*7+t*.9))+.45*N(V(x*46-t*3.1,i*3+t*1.4));
  float body=smoothstep(-.34,.30,h)*exp(-max(h,0)*(1.25+1.5*(1-ray)));
  float strong=(.45+.55*N(V(x*1.7-t*1.3,i*5)))*(.75+.25*sin(t*3+i));
  a+=lerp(C(.16,.95,.66),lerp(C(.30,.50,1),C(.95,.36,.74),smoothstep(.5,1.5,h+.25*i)),smoothstep(.10,.95,h))*body*ray*strong*(1.15-.22*i);
 }
 return a;
}
/// Where her blade touches the ice, how large she is, how far a turn is, which picture
void skate(float t,out V at,out float size,out float dir,out float spin,out int which){
 // The path over the ice: a long flat eight; she stops in its middle
 float s=t<17?t/17:t<27?1:1+(t-27)/21;float e=s<1?1-pow(1-s,1.6):1+pow(saturate(s-1),1.5);
 float a=TAU*(.25+.5*e)+(1.5708);
 at=V(770+300*sin(a),738+40*sin(2*a));
 float n=a+.03;dir=(300*sin(n)-300*sin(a))>0?1:-1;
 size=(at.y-560)/178.;spin=smoothstep(16.2,17.4,t)*smoothstep(27,25.6,t);
 which=t>16.2&&t<17.2||t>25.8&&t<27.2?1:spin>.5?2:0;
}
/// Her long scarf: it streams behind her, and winds around her in the turn
float scarf(V d,float t,float dir,float spin){
 float x=d.x*dir,l=saturate(x/64);float y=-104+spin*-8+10*l+(3+8*l)*sin(x*.085-T*5.2)+3*sin(x*.19-T*7.1)*l;
 return smoothstep(5.2-1.6*l,3.6-1.6*l,abs(d.y-y))*step(0,x)*smoothstep(66,62,x);
}
/// Her picture: `d` from the blade, up is negative. Colour and cover.
float4 her(V d,float t,float dir,float spin,int which){
 float4 f=0;
 [branch]if(which==2){
  // Turning: the picture narrows and widens as a skirt does that spins, and shows its other side
  float w=T*7.5,s=cos(w);float wide=(s<0?-1:1)*(.80+.20*abs(s));V e=V(d.x/wide,d.y);
  e.x+=2.2*sin(e.y*.09+w*2)*smoothstep(-30,-60,e.y)*smoothstep(-110,-80,e.y);
  f=part(e+V(60,170),TURN);f.rgb*=1+.14*sin(w+e.x*.05);
 }else if(which==1){f=part(V(d.x*dir,d.y)*V(-1,1)*V(-1,1)+V(27,156),STAND);}
 else{V e=V(-d.x*dir,d.y);float lift=smoothstep(10,120,e.x)*smoothstep(-40,-70,e.y);e.y+=lift*4*sin(T*1.5);
  float hem=smoothstep(-72,-46,e.y)*smoothstep(-30,-46,e.y);e.x+=hem*3.2*sin(T*5+e.x*.10);f=part(e+V(52,148),GLIDE);}
 return f;
}
void skater(V q,inout C c){
 float t=now();V at;float size,dir,spin;int which;skate(t,at,size,dir,spin,which);
 V d=(q-at)/size;
 [branch]if(abs(d.x)>150||abs(d.y)>185)return;
 float lean=which==0?.07*dir*sin(T*.9):0;
 // Her image in the ice, softer the further it is from the blade
 [branch]if(d.y>0){V m=V(d.x+1.2*sin(d.y*.30+T*1.3)*(d.y/60),-d.y*1.06);float4 f=her(turn(m,-lean),t,dir,spin,which);
  c=lerp(c,f.rgb*C(.45,.62,.92),f.a*.66*smoothstep(175,20,d.y));}
 c*=1-.38*glow(d*V(1,3.6),20);
 // Snow that the blade throws up
 [unroll]for(int i=0;i<6;i++){float f=frac(T*1.9+rnd(V(i,4))),r=rnd(V(i,9));V a=V(-dir*(6+34*f*(.4+r)),-(26*r+8)*f+40*f*f);
  c+=C(.9,.96,1)*.8*glow(d-a,1.7)*(1-f)*(which==1?.2:1);}
 if(which!=1&&spin<.5){float k=scarf(d*V(-1,1),t,dir,spin);c=lerp(c,ink(0xf3ecf6)*(.86+.14*sin(d.x*.2-T*5)),k*.96);}
 float4 f=her(turn(d,lean),t,dir,spin,which);c=lerp(c,f.rgb*C(.90,.94,1.0),f.a);
}
/// The track she draws: it shines, and fades as she goes on
float track(V q){
 float t=now(),best=0;
 [branch]if(q.y<690||q.y>790||q.x<450||q.x>1090)return 0;
 [loop]for(int i=1;i<15;i++){V a,b;float s,g,h;int w;skate(max(t-i*.42,0),a,s,g,h,w);skate(max(t-(i-1)*.42,0),b,s,g,h,w);
  V m=b-a;float l=dot(m,m);[branch]if(l>1){float k=saturate(dot(q-a,m)/l);best=max(best,smoothstep(1.9,.5,length((q-a-m*k)*V(1,1.5)))*(1-i/15.));}}
 return best;
}
C life(V u,V p,C c){
 V k=V(1.777,1),q=u*V(1664,936);
 // The sky: stars, and the light that moves by itself, behind mountains and towers
 [branch]if(q.y<472){float sky=part(q*.5,SKY).a;
  [branch]if(sky>.01){C a=aurora(u);c+=C(.88,.94,1)*.85*stars(p*1.05)*sky*(1-saturate(light(a)*1.6));c=lerp(c,1-(1-c)*(1-saturate(a*.88)),sky);}
  // It also lights the snow of the peaks and the ice of the towers a little
  c+=(1-sky)*c*lerp(C(.05,.30,.22),C(.26,.10,.22),.5+.5*sin(T*.21+u.x*3))*.35;
 }
 // Candles in a thousand rooms of ice
 float warm=smoothstep(.0,.16,c.r-c.b)*smoothstep(.60,.80,light(c))*smoothstep(.10,.20,u.y)*smoothstep(.68,.64,u.y);
 [branch]if(warm>.01)c*=1+warm*.20*(2*N(V(p.x*15,p.y*13)+T*.6)-1);
 c+=C(1,.70,.38)*(.15*glow((u-V(.785,.420))*k,.075)+.05*glow((u-V(.78,.44))*k,.24))*flame(2,.5);
 float ice=smoothstep(.10,.30,c.b-c.r)*zone(u,V(.800,.420),V(.200,.420));
 [branch]if(ice>.01)c+=C(.85,1,1)*.95*gleam(p,85)*ice*smoothstep(.62,.55,u.y);
 // The fall under the palace runs behind its ice: threads of light go down
 [branch]if(q.x>1070&&q.x<1200&&q.y>510&&q.y<620){float f=zone(u,V(.685,.605),V(.036,.052)),n=N(V(q.x*.24,q.y*.030-T*1.5))*.6+.4*N(V(q.x*.55,q.y*.05-T*2.3));f*=smoothstep(.10,.28,c.b-c.r);c+=C(.45,.95,1)*f*(.42*smoothstep(.45,.85,n)-.05);}
 // The ice: the aurora lies on it as in a dark mirror, the lights in it tremble
 float lake=smoothstep(.668,.70,u.y)*smoothstep(-6,30,(810+.10*q.x+.00006*q.x*q.x)-q.y);
 [branch]if(lake>.01){
  V m=V(u.x+.006*sin(u.y*90+T*.7),.665-(u.y-.665)*1.55+.010*sin(u.x*30+T*.5));
  c+=aurora(m)*C(.55,.75,.85)*.34*lake*smoothstep(1.0,.72,u.y);
  c*=1+lake*smoothstep(.35,.7,light(c))*.18*(2*N(V(p.x*14,p.y*5+T*.45))-1);
  c+=C(.92,.97,1)*.85*gleam(p+3,70)*lake;
  c+=C(.75,.92,1)*.50*track(q)*lake;
 }
 float low=smoothstep(.56,.64,u.y)*smoothstep(.72,.66,u.y);
 [branch]if(low>0)PAINT(ink(0xc7d3f2),.42*low*smoothstep(.40,.72,mist(p*V(2.2,9)+V(T*.032,0))));
 skater(q,c);
 // Frozen reeds, each from its own root; a gust goes through them from left to right
 [branch]if(q.x<570&&q.y>530)[loop]for(int i=0;i<REEDS;i++){
  float4 at=REED_AT[i],on=REED_ON[i];V m=q-on.xy;
  [branch]if(m.x>-20&&m.x<at.z+20&&m.y>-12&&m.y<at.w+8){
   V d=q-on.zw;float l=saturate(length(d)/330),n=i*1.9,g=pow(saturate(sin(T*.41-on.z*.0022)),6);
   d=turn(d,l*(.085*wind(n,T*.95-l)+.030*sin(T*1.8+n-l)+.13*g+.035*g*sin(T*4.4-2*l+n)));
   float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.05*sin(T+n)),f.a);
  }
 }
 PAINT(C(.96,.98,1),lerp(.26,.55,smoothstep(.35,.62,u.y))*snow(p*1.2+6));
 return c;
}
