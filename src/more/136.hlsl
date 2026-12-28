// name: Star Shepherd
// shelves: Adventure, Calm, Space
// day: Night
// effort: 208
// colours: 101c38 fff3dc ffc765 d9673c
// night: yes
// dial: 0
// clock: 0.180 0.180
// widgets: 0.165
// stamp: 19
#define FOCUS .70
static const float DOWN=312;
#define COATS 1
static const float4 COAT_AT[1]={float4(0,936,254,240)};
static const float4 COAT_ON[1]={float4(1128,444,1218,471)};
#define HOODS 1
static const float4 HOOD_AT[1]={float4(1012,936,128,112)};
static const float4 HOOD_ON[1]={float4(1167,358,1224,463)};
#define WOOLS 4
static const float4 WOOL_AT[4]={float4(807,936,203,137),float4(1142,936,198,112),float4(561,936,244,140),float4(256,936,303,159)};
static const float4 WOOL_ON[4]={float4(767,625,927,680),float4(1380,555,1422,600),float4(1342,639,1393,701),float4(828,709,1044,806)};
#define HERBS 23
static const float4 HERB_AT[23]={float4(86,1178,47,64),float4(728,1178,34,25),float4(764,1178,32,24),float4(341,1178,55,47),float4(197,1178,38,61),float4(0,1178,41,67),float4(1519,936,55,70),float4(492,1178,53,42),float4(1342,936,87,94),float4(661,1178,34,32),float4(598,1178,40,41),float4(1431,936,60,82),float4(547,1178,49,42),float4(237,1178,50,61),float4(1576,936,72,68),float4(398,1178,44,46),float4(444,1178,46,43),float4(43,1178,41,67),float4(135,1178,37,64),float4(697,1178,29,26),float4(640,1178,19,36),float4(1493,936,24,73),float4(174,1178,21,64)};
static const float4 HERB_ON[23]={float4(302,822,321,881),float4(369,839,381,904),float4(396,854,406,914),float4(427,775,449,851),float4(451,819,464,886),float4(516,824,532,909),float4(548,791,571,888),float4(569,739,591,789),float4(580,772,619,862),float4(583,873,597,940),float4(678,794,690,852),float4(714,761,738,838),float4(1244,837,1263,909),float4(1291,792,1310,872),float4(1311,777,1340,890),float4(1408,829,1423,912),float4(1417,794,1434,843),float4(1545,767,1560,858),float4(1593,638,1607,710),float4(1605,575,1613,632),float4(1507,467,1514,568),float4(984,591,990,661),float4(1023,605,1030,664)};
static const int HERB_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,1,1,1,3,4,4,4,4,5,7,7,7,7,7,7,8,9,9,9,11,12,12,12,12,12,14,14,14,15,19,24,28,33,35,35,35,35,36,39,43,46,47,47,47,48,52,57,61,66,68,68,68,68,69,72,76,79,80};
static const int HERB_IN[80]={20,21,22,22,20,18,19,7,7,21,22,22,18,19,0,0,1,2,3,1,2,3,4,5,5,6,7,8,6,7,8,10,11,10,11,12,12,13,14,13,14,15,16,15,16,17,17,0,0,1,2,3,1,2,3,4,5,5,6,8,9,6,8,9,10,11,10,11,12,12,13,14,13,14,15,16,15,16,17,17};
#define NOVA V(289,1178),V(50,50),DOWN
#define NOVA_ 289,1178,50,50
/// A star that falls: it shoots along a bow, its tail glows on and crumbles into sparks
void falls(V p,int i,float sky,inout C c){
 float per=3.7+1.3*i,k=T/per+i*.37,n=floor(k),t=frac(k)*per;[branch]if(t>2.6)return;
 float r=rnd(V(n,i+3)),r2=rnd(V(n+7,i));V from=V(-.02+.98*r,.02+.14*r2),D=normalize(V(-1,.34+.22*r2)),e=p-from;
 float L=.62+.34*r2,go=L*(1-exp(-t*1.5)),along=dot(e,D),side=dot(e,V(-D.y,D.x))+.20*along*along-.02;
 [branch]if(along<-.03||along>go+.05||abs(side)>.09)return;
 float back=go-along,out_=smoothstep(2.6,1.3,t)*smoothstep(0,.16,t),tail=step(0,back)*exp(-back*(2.2+t*1.3))*smoothstep(-.01,.05,along);
 float wide=.0020+.0050*exp(-back*14);
 c+=C(1,.84,.50)*sky*out_*tail*(1.7*exp(-side*side/(wide*wide))+.30*exp(-abs(side)*90));
 V g=V(floor(along*150),floor(side*150)),w=frac(V(along,side)*150)-.5;float s=rnd(g+n*3+i);
 c+=C(1,.88,.60)*sky*tail*step(.86,s)*smoothstep(.030,.004,abs(side))*glow(w,.26)*(.4+.6*sin(T*9+s*90))*smoothstep(2.6,1.4,t);
 V d=V(back,side);c+=C(1,.93,.74)*sky*out_*(1.1*glow(d,.0055)+.42*glow(d,.022)+.55*exp(-abs(d.x)*70)*exp(-abs(d.y)*900)+.55*exp(-abs(d.y)*70)*exp(-abs(d.x)*900));
}
/// Dream sheep of star dust that leap over the sky one after another, for whoever counts them
void dream(V p,float sky,inout C c){
 [branch]if(p.y>.46||p.y<.08)return;
 [unroll]for(int i=0;i<3;i++){
  float way=frac(T/54.+i/3.),x=lerp(-1.02,1.05,way),hop=way*9+i*.31,f=frac(hop),j=4*f*(1-f);
  V at=V(x,.372-.150*j),d=(p-at)/2.1;[branch]if(dot(d,d)<.0070){
   d=turn(d,.75*(f-.5));float fade=smoothstep(0,.05,way)*smoothstep(1,.95,way);
   // Fleece, head, ear, tail; legs drawn up in the leap
   float s=min(min(length(d-V(-.012,.001))-.0125,length(d-V(.001,-.004))-.0135),min(length(d-V(.012,.001))-.0120,length(d-V(0,.004))-.0130));
   s-=.0030*abs(sin(atan2(d.y,d.x*.8)*5.5))-.0014;
   float head=length((d-V(.0265,-.0055))/V(1,.76))-.0082,ear=length((turn(d-V(.0205,-.0105),.7))/V(1,.45))-.0052,lift=.5+.5*j;
   float g=lerp(-.0035,.0105,lift),legs=1;
   [unroll]for(int k=0;k<4;k++){V A=V(k<2?-.014+k*.006:.006+(k-2)*.006,.010),B=A+V(k<2?-g-.001*k:g+.001*k,.0125-.003*lift),e=B-A;legs=min(legs,length(d-A-e*saturate(dot(d-A,e)/dot(e,e)))-.0019);}
   float all=min(s,min(min(head,ear),legs));
   // Drawn with a line of light; stars twinkle in the fleece
   float in_=smoothstep(.0006,-.0006,all),line_=exp(-abs(s)*1100)*step(0,min(head,ear)+.0004)+exp(-abs(min(head,ear))*1300)+exp(-abs(legs)*1500)*step(-.0006,s);
   V w=d*V(105,120);w.x+=.5*(floor(w.y)-2*floor(w.y*.5));w=frac(w)-V(.5,.35);float curl=exp(-abs(length(w)-.36)*16)*smoothstep(-.1,.15,w.y)*smoothstep(-.0015,-.0035,s)*step(0,min(head,ear));
   c=lerp(c,ink(0x2a3558),in_*.45*sky*fade);
   c+=sky*fade*(C(1,.86,.55)*(min(line_,1)*.78+in_*.10+curl*.32)+C(1,.85,.55)*.12*glow(d,.030)+C(1,.95,.8)*in_*.9*stars(p*2.4+i));
  }
  // Star dust where it pushed off
  V l=p-V(lerp(-1.02,1.05,(floor(hop)-i*.31)/9),.425);
  c+=C(1,.88,.6)*sky*.45*glow(l*V(.6,1.6),.018)*smoothstep(.45,0,f)*(.4+N(p*300+T));
 }
}
V move(V u){
 V q=u*V(1664,936);
 float g=smoothstep(0,46,q.y-(898-.245*q.x));
 g*=1-smoothstep(132,94,length((q-V(1092,700))*V(1,1.94)));
 g*=1-smoothstep(79,57,length((q-V(1223,708))*V(1,1.16)));
 g*=1-smoothstep(127,90,length((q-V(749,893))*V(1,1.73)));
 g*=1-smoothstep(134,93,length((q-V(1560,917))*V(1,1.75)));
 g*=1-smoothstep(68,39,length((q-V(331,822))*V(1,1.8)));
 return g*V(3.9*wind(u.x*3,T)+1.25*sin(q.x*.054+q.y*.025+T*1.6),.52*sin(q.x*.029+T))/V(1664,936);
}
V guide136(float t){
 float a=smoothstep(2,21,t),b=smoothstep(34,53,t),h=a-b;
 return V(1580-493*a-438*sin(a*3.14159)+455*b-290*sin(b*3.14159)+h*24*sin(t*.65),
 43+486*h+80*sin(a*3.14159)-52*sin(b*3.14159)+h*14*cos(t*.92));
}
void layer136(V q,float4 at,float4 on,inout C c){
 float4 f=part(q-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb,f.a);
}
C life(V u,V p,C c){
 V q=u*V(1664,936);
 float t=frac(T/60)*60;
 float sky=smoothstep(.45,.36,u.y+.04*u.x);
 c+=C(.92,.94,1)*.80*(stars(p*1.05)+.7*stars(p*1.9+7))*sky;
 dream(p,sky*smoothstep(.22,.46,u.x),c);
 [unroll]for(int i=0;i<3;i++)falls(p,i,sky,c);
 C warm=C(1,.66,.26);
 c+=warm*(.30*glow(q-V(325,677),20)*flame(3,.6)+.16*glow(q-V(461,614),31)*flame(5,.7)+.15*glow(q-V(519,564),25)*flame(7,.65)+.13*glow(q-V(753,611),19)*flame(8,.55)+.12*glow(q-V(668,575),24)*flame(2,.5));
 c+=.22*C(.8,.85,1)*steam((q-V(338,645))/360,1);
 float nearLamp=smoothstep(17,22,t)*smoothstep(39,34,t);
 float bow=smoothstep(13,20,t)*smoothstep(43,36,t);
 [branch]if(q.x>1098&&q.x<1410&&q.y>333&&q.y<704){
  float hem=smoothstep(469,668,q.y),gust=wind(.41,T);
  V z=q-hem*V(8*gust+2*sin(T*1.8+q.x*.021),-3*abs(gust)+1.5*sin(q.x*.045+T));
  layer136(z,COAT_AT[0],COAT_ON[0],c);
  V neck=HOOD_ON[0].zw;
  layer136(neck+turn(q-neck-V(0,bow*3),.134*bow+.024*sin(T*.47)),HOOD_AT[0],HOOD_ON[0],c);
 }
 [branch]if(q.y>528&&q.x>735){
  [loop]for(int j=0;j<4;j++){
   float4 on=WOOL_ON[j],at=WOOL_AT[j];V d=q-on.xy;
   [branch]if(all(d>-19)&&all(d<at.zw+19)){
    float r=sin(T*(1.09+.067*j)+j*2.3),up=smoothstep(at.w-11,14,d.y);
    float nod=j==3?smoothstep(18,21,t)*smoothstep(36,31,t):.33*smoothstep(.78,1,sin(T*.41+j*2));
    V m=q-on.zw;
    float face=smoothstep(-60,-8,m.x*((j==3||j==0)?1:-1))*smoothstep(53,31,m.y);
    V z=q+V(-1.7*r*(d.x/at.z-.5),3.7*r)*up;
    z=lerp(z,on.zw+turn(m,(j==3||j==0?1:-1)*nod*.17)+V(0,nod*5+sin(T*1.6+j)+r),face);
    layer136(z,at,on,c);
   }
  }
 }
 [branch]if(q.y>425){LEAVESG(HERB,q,.083,.18,V(0,0))}
 float f=flame(1,1)+.35*nearLamp;
 c+=warm*(.215*glow(q-V(1095,630),23)+.082*glow(q-V(1096,665),134)+.051*glow((q-V(1140,710))*V(.86,1.6),201))*f;
 V star=guide136(t);
 float alive=smoothstep(1,4,t)*smoothstep(56,52,t);
 V d=q-star;
 float4 gem=part(turn(d,.21*T)+25,NOVA);
 c+=alive*(gem.rgb*gem.a*.83+warm*(.31*glow(d,20)+.17*glow(d,79)+.09*glow(d,166)));
 [branch]if(dot(d,d)<65536){
  [loop]for(int k=1;k<=8;k++){
   float w=k/9.;V e=q-guide136(t-w*1.72)-V(6*sin(k*17+T),w*10*sin(k*24+T*2));
   c+=alive*warm*(1-w)*(.49*glow(e,1.8)+.082*glow(e,7));
  }
 }
 c+=C(1,.88,.48)*.68*sparks(p+5,6.5)*smoothstep(.62,.78,u.y+.12*u.x);
 return c;
}
