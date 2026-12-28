// name: Cherry Tram
// shelves: City lights, Nature
// day: Morning, Afternoon
// effort: 183
// colours: fff4f6 27453a 377d5e f08fb4
// night: no
// dial: 5
// clock: 0.745 0.135
// widgets: 0.80
// stamp: 6
#define FOCUS .35
static const float DOWN=548;
//TRACK
static const float SM=133.4869,D0=119.4869,WB=4.8148,AC=1.0471,AR=-5.5256,OV=0.300,F=1800.0,Y0=592.0;
static const V R0=V(-2.63029,11.25000),DR=V(0.40490,-0.91436),NR=V(0.91436,0.40490);
static const float3 TRK[64]={float3(-2.6303,11.2500,0.9983),float3(-2.6438,11.2808,0.9983),float3(-2.6842,11.3733,0.9979),float3(-2.7511,11.5276,0.9964),float3(-2.8463,11.7429,0.9935),float3(-2.9759,12.0164,0.9892),float3(-3.1318,12.3519,0.9841),float3(-3.3094,12.7514,0.9782),float3(-3.5106,13.2140,0.9712),float3(-3.7369,13.7391,0.9638),float3(-3.9889,14.3263,0.9567),float3(-4.2743,14.9723,0.9493),float3(-4.5910,15.6780,0.9400),float3(-4.9304,16.4473,0.9273),float3(-5.3048,17.2746,0.9093),float3(-5.7071,18.1631,0.8851),float3(-6.1216,19.1198,0.8582),float3(-6.5633,20.1380,0.8349),float3(-7.0399,21.2143,0.8174),float3(-7.5576,22.3458,0.8038),float3(-8.1144,23.5335,0.7928),float3(-8.6895,24.7868,0.7850),float3(-9.2913,26.1018,0.7808),float3(-9.9304,27.4737,0.7781),float3(-10.5764,28.9164,0.7728),float3(-11.2749,30.4088,0.7615),float3(-12.0008,31.9628,0.7439),float3(-12.7244,33.5919,0.7226),float3(-13.4611,35.2886,0.7030),float3(-14.2196,37.0492,0.6897),float3(-15.0111,38.8688,0.6831),float3(-15.8292,40.7502,0.6807),float3(-16.6644,42.6975,0.6801),float3(-17.5207,44.7089,0.6800),float3(-18.3989,46.7841,0.6799),float3(-19.2944,48.9250,0.6799),float3(-20.2038,51.1330,0.6799),float3(-21.1337,53.4052,0.6799),float3(-22.0790,55.7438,0.6799),float3(-23.0304,58.1524,0.6799),float3(-23.9910,60.6296,0.6799),float3(-24.9672,63.1729,0.6799),float3(-25.9601,65.7819,0.6799),float3(-26.9566,68.4613,0.6799),float3(-27.9600,71.2099,0.6799),float3(-28.9746,74.0260,0.6799),float3(-29.9870,76.9142,0.6799),float3(-30.9959,79.8748,0.6799),float3(-32.0086,82.9052,0.6799),float3(-33.0938,85.9815,0.6799),float3(-34.2227,89.1139,0.6799),float3(-35.3632,92.3134,0.6799),float3(-36.4602,95.5993,0.6799),float3(-37.5784,98.9490,0.6799),float3(-38.7180,102.3624,0.6799),float3(-39.7354,105.8829,0.6799),float3(-40.7053,109.4879,0.6799),float3(-41.6926,113.1579,0.6799),float3(-42.2402,116.9794,0.6799),float3(-42.6772,120.8900,0.6799),float3(-43.3668,124.8204,0.6799),float3(-44.4461,128.7442,0.6799),float3(-45.5433,132.7328,0.6799),float3(-46.6583,136.7863,0.6799)};
//END
/// The tram: a box that stands on the rails. Its front, its side and its wheels are three flat walls, and each is painted from the one
/// painted view. A place on a wall now is the same place of the tram at the stop, so there the painting is met exactly.
// It turns round at FAR, just where the whole of it has gone behind the wall at the far bend
static const float VEL=D0/13.75,SLOW=4,FAR=113,RUN=FAR/VEL+SLOW*.5,WAIT=12,HIDE=.5,CYCLE=2*RUN+WAIT+HIDE;
float come(float t){return t<RUN-SLOW?VEL*(RUN-SLOW-t+SLOW*.5):VEL*(RUN-t)*(RUN-t)/(2*SLOW);}
/// How far up the track its front wheel is; `stop` is how long it has stood.
float away(float t,out float stop){
 stop=t-RUN;
 return t<RUN?come(max(t,0)):t<RUN+WAIT?0:t<RUN*2+WAIT?come(RUN*2+WAIT-t):FAR;
}
float3 track(float s){
 float i=sqrt(saturate(s/SM))*63;int k=min((int)i,62);float a=SM*k*k/3969.,b=SM*(k+1)*(k+1)/3969.;
 return lerp(TRK[k],TRK[k+1],saturate((s-a)/(b-a)));
}
float cr(V a,V b){return a.x*b.y-a.y*b.x;}
/// Where the eye's ray through `q` meets the upright wall from O along e: depth, way along the wall, height.
float3 wall(V q,V O,V e){
 V r=V((q.x-832)/F,1);float den=cr(r,e);den=abs(den)<1e-4?1e-4:den;
 float t=cr(O,e)/den;return float3(t,cr(O,r)/den,1-(q.y-Y0)*t/F);
}
V shot(V W,float h){return V(832+W.x*F/W.y,Y0+F*(1-h)/W.y);}
float skirt(float x){return 5.5+(x<270?645+(x-258)*.42:x<393?650+(x-270)*.2276:x<400?678+(x-393)*2.29:x<650?694-(x-400)*.016:690);}
float4 look(V q,float m){
 V w=q-V(250,220.5);
 if(w.x<1||w.y<1||w.x>408||w.y>545)return 0;
 float4 a=0;
 [branch]if(m>.56)a=part(w,V(0,936),V(410,547),DOWN);
 else if(m>.28)a=part(w*.5,V(420,936),V(205,273),DOWN);
 else a=part(w*.25,V(630,936),V(102,136),DOWN);
 return a;
}
/// Poles, the wall at the far bend and the flowers at the left stand before what is deeper than they are.
float clear(V q,float z){
 float a=smoothstep(108,119,q.x);
 a*=1-smoothstep(171,174,q.x)*smoothstep(52,58,z);
 a*=1-step(q.y,624)*smoothstep(175.5,177,q.x)*smoothstep(184,182.5,q.x)*step(F/31,z);
 a*=1-step(q.y,640)*smoothstep(240.5,242,q.x)*smoothstep(251,249.5,q.x)*step(F/47.5,z);
 a*=1-step(q.y,699)*smoothstep(681,682.5,q.x)*smoothstep(698.5,697,q.x)*step(F/105,z);
 return a;
}
float line2(V p,V a,V b){V d=b-a;return length(p-a-d*saturate(dot(p-a,d)/dot(d,d)));}
/// The wire that the pantograph touches, as it is painted.
float wire(float x){
 return x<225?415-(x-225)*.6:x<300?415-(x-225)*.667:x<375?365-(x-300)*.707:x<450?312-(x-375)*.533:x<550?272-(x-450)*.56:216-(x-550)*.54;
}
void tram(V q,inout C c){
 float stop,t=fmod(T+9,CYCLE),D=away(t,stop);
 [branch]if(D>D0+1)return;
 float3 f0=track(D),f1=track(D+WB*f0.z);
 float k=f0.z;V P=f0.xy,d=normalize(P-f1.xy),n=V(-d.y,d.x);
 float moving=saturate(min(D*.25,1));
 float zr=R0.y,zn=P.y,m=k*zr/zn;                       // how large it is, 1 at the stop
 // Light goes through leaves on to the ground: its own shadow lies under it, darkest where wheel meets rail
 [branch]if(q.y>Y0+12){
  V g=V((q.x-832)/F,1)*(F/(q.y-Y0))-P;float a=dot(g,d)/k,b=dot(g,n)/k;
  float edge=length(max(V(abs(a-(AC+AR)*.5-.1)-(AC-AR)*.5,abs(b-.62)-.82),0));
  float sh=.62*smoothstep(.65,-.1,edge);
  float w=exp(-(a*a*3+b*b*22))+exp(-((a+WB)*(a+WB)*3+b*b*22))+.7*exp(-(a*a*3+(b-1)*(b-1)*22))+.7*exp(-((a+WB)*(a+WB)*3+(b-1)*(b-1)*22));
  sh=saturate(sh+.40*w)*clear(q,F/(q.y-Y0));
  c*=lerp(C(1,1,1),C(.46,.47,.60),sh);
 }
 // Nothing of it can be far from the place where it stands
 V foot=shot(P,0);float size=F/zn*k;
 if(q.x>foot.x+size*3.2+8||q.x<foot.x-size*9-8||q.y>foot.y+size*1.6+8||q.y<foot.y-size*5-8)return;
 // A little shake of the body as it rolls; the wheels stay on the rails
 float shake=moving*m*(.7*sin(T*11.3)+.5*sin(T*17.1));
 // As it stops it settles on its springs
 shake+=stop>0&&stop<2.2?m*4.5*sin(stop*9)*exp(-2.4*stop)*smoothstep(2.2,1.6,stop):0;
 // While it waits a soft light burns inside; before it goes back, the front lamp turns into a dim red tail lamp
 float inside=smoothstep(.8,2.0,stop)*smoothstep(WAIT+.6,WAIT-.6,stop),red=smoothstep(WAIT-.25,WAIT+.15,stop);
 float4 col=0;float depth=zn,up=0;V hw=P,at=-999;
 float3 h=wall(q,P+d*AC*k,n);
 V ref=h.x>.5?shot(R0+DR*AC+NR*(h.y/k),h.z/k):V(-999,0);
 if(ref.x>=393&&!(ref.x<445&&ref.y>skirt(ref.x))){at=ref+V(0,ref.y<skirt(ref.x)?-shake:0);col=look(at,m);depth=h.x;up=h.z/k;hw=V((q.x-832)/F,1)*h.x;}
 else if(dot(P-n*OV*k,n)>0){                             // the eye sees this side
  h=wall(q,P-n*OV*k,d);
  ref=h.x>.5?shot(R0-NR*OV+DR*(h.y/k),h.z/k):V(999,0);
  if(ref.x<393&&ref.y<skirt(ref.x)){at=ref+V(0,-shake);col=look(at,m);depth=h.x;up=h.z/k;hw=V((q.x-832)/F,1)*h.x;}
  else{
   h=wall(q,P,d);ref=h.x>.5?shot(R0+DR*(h.y/k),h.z/k):V(999,0);
   if(ref.x<445&&ref.y>=skirt(ref.x)){col=look(ref,m);depth=h.x;}
  }
 }
 // Panes of the front and of the side
 [branch]if(inside>0){
  float pane=0;V w=at;
  pane=max(pane,smoothstep(0,4,min(min(w.x-417,476-w.x),min(w.y-431,552-w.y))));
  pane=max(pane,smoothstep(0,4,min(min(w.x-491,570-w.x),min(w.y-431,552-w.y))));
  pane=max(pane,smoothstep(0,4,min(min(w.x-585,633-w.x),min(w.y-438,552-w.y))));
  float top=484-(w.x-278)*.43,bot=567-(w.x-278)*.08;
  pane=max(pane,smoothstep(0,4,min(min(w.x-277,362-w.x),min(w.y-top,bot-w.y))));
  float low=smoothstep(430,540,w.y);
  col.rgb=lerp(col.rgb,col.rgb*C(1.22,1.02,.72)+C(.22,.13,.03)*(1-.35*low),pane*inside*.85);
 }
 // The lamp's glass, dark red when it is the back of the tram
 col.rgb=lerp(col.rgb,C(.20,.04,.04)+C(.28,.05,.03)*light(col.rgb),red*smoothstep(20,17,length(at-V(538,613.5))));
 // The pantograph, from its foot on the roof up to the wire
 float3 mh=wall(V(455,350.5),R0+DR*AC,NR);
 V M=shot(P+d*AC*k+n*mh.y*k,mh.z*k);M.y+=shake;
 float tall=clamp(M.y-wire(M.x+7*m),56*m,118*m),pa=0;
 [branch]if(q.x>M.x-95*m-3&&q.x<M.x+115*m+3&&q.y<M.y+6*m+2&&q.y>M.y-tall-8*m-3){
  float v=(M.y-q.y)/max(tall,1);V p=V((q.x-M.x)/m+455,345-v*113);
  float sy=max(tall/(113*m),.4);V s=V(1,sy);
  float e=min(min(line2(p*s,V(410,350)*s,V(396,322)*s),line2(p*s,V(396,322)*s,V(428,238)*s)),min(line2(p*s,V(452,346)*s,V(466,296)*s),line2(p*s,V(466,296)*s,V(431,238)*s)));
  e=min(e,min(line2(p*s,V(466,326)*s,V(503,240)*s),line2(p*s,V(396,322)*s,V(466,326)*s)*1.5));
  float head=min(line2(p*s,V(405,236)*s,V(520,236)*s)-1.6,min(line2(p*s,V(405,236)*s,V(388,251)*s),line2(p*s,V(520,236)*s,V(542,256)*s))-.4);
  e=min(min(e,line2(p*s,V(396,322)*s,V(466,296)*s)+.5)-.6,head);
  pa=saturate(.5-(e-1.6)*max(m,.33))*smoothstep(1.10,1.0,v-.02)*saturate(m*3+.25);
 }
 float air=saturate((depth-22)/110);
 float a=col.a*clear(q,depth);pa*=clear(q,zn)*(1-a);
 C body=col.rgb;
 // Shadows of the blossom glide over roof and front as it passes beneath
 float dap=N(hw*V(1.5,.9)+V(up*.9+T*.12,up*.4));
 body*=1+(.20*smoothstep(.45,.72,dap)-.11)*smoothstep(1.0,2.0,up)*moving;
 body=lerp(body,C(.76,.84,.94),air*.6);
 c=lerp(c,lerp(lerp(C(.14,.15,.14),C(.42,.44,.40),.5*saturate(1-pa*2)*pa*2),C(.60,.68,.80),air),pa);
 c=lerp(c,body,a);
 // Its lamp; at the stop it blinks twice to the ring of its bell
 float3 lh=wall(V(538,613.5),R0+DR*AC,NR);V L=shot(P+d*AC*k+n*lh.y*k,lh.z*k);L.y+=shake;
 float ring=(stop>1.2&&stop<2.6)||(stop>WAIT-1.6&&stop<WAIT-.2)?pow(saturate(sin(stop*TAU*1.4)),2):0;
 V o=(q-L)/max(m,.12);
 c+=(C(1,.86,.52)*(.22*glow(o/936,.028)+.07*glow(o/936,.09)+ring*(.55*glow(o/936,.036)+.20*glow(o/936,.11)))*(1-red)*flame(1,0)
    +C(.30,-.02,-.02)*red*(.5*glow(o/936,.017)+.15*glow(o/936,.045)))*clear(L,zn);
}
V move(V u){
 V a=u*0;
 // Blossom moves more the further it is from the trunk; the tram and its wire stay out of it
 float far=smoothstep(.06,.60,u.x)*smoothstep(.74,.62,u.x)*smoothstep(.30,.16,u.y);
 a+=far*V(.0030*wind(.4+u.x,T),.0052*wind(1.3,T-.8*u.x));
 a+=smoothstep(.17,.08,u.x)*smoothstep(.62,.45,u.y)*smoothstep(.40,.50,u.y)*V(.0024*wind(2,T),.002*wind(3,T));
 // Flowers on the wall and beside it
 a+=grow(u,V(.840,.84),V(.056,.16),.0036,1.2)+grow(u,V(.026,.86),V(.034,.19),.0032,2.0);
 a+=zone(u,V(.930,.520),V(.075,.095))*V(.0024*wind(3.1,T),.0010*wind(4,T));
 a+=grow(u,V(.765,.40),V(.090,.17),.0030,4.2);
 return a;
}
C life(V u,V p,C c){
 tram(u*V(1664,936),c);
 // Sun through the leaves walks over the road
 float road=smoothstep(.74,.84,u.y)*smoothstep(.02,.12,u.x);
 float spot=N(V(p.x*7+.25*sin(T*.5),p.y*17+.20*sin(T*.37+1)));
 c*=1+road*.20*(smoothstep(.35,.75,spot)-.45);
 c+=C(1,.95,.85)*.06*beams(p,V(-.25,-.25),3)*smoothstep(.9,.3,u.y);
 PAINT(ink(0x4a6a86),.6*birds(V(p.x,p.y+.12),83));
 PAINT(ink(0xffc3d8),.95*petals(p*1.05,1.0));
 PAINT(ink(0xffe4ee),.80*petals(p*1.9+3,.9));
 return c;
}
