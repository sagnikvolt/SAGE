// name: Star Shepherd
// shelves: Adventure, Calm, Space
// day: Night
// effort: 201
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
//SIGNS
static const float3 STAR[119]={float3(491.4,93.0,1.45),float3(716.6,179.8,2.25),float3(782.6,240.3,1.95),float3(788.6,275.0,1.30),float3(60.2,49.1,2.40),float3(237.3,121.7,1.50),float3(256.4,136.8,1.35),float3(269.3,156.4,1.45),float3(245.0,158.8,1.55),float3(224.0,155.8,2.80),float3(47.6,139.1,1.75),float3(328.1,180.6,1.55),float3(424.5,192.4,1.40),float3(432.4,198.9,1.45),float3(1019.7,28.5,2.45),float3(1101.6,53.3,1.25),float3(1196.3,130.7,1.75),float3(1269.3,170.3,1.80),float3(1297.5,170.3,1.60),float3(982.5,86.8,2.70),float3(1070.3,178.3,1.50),float3(1125.9,199.6,1.35),float3(1217.9,262.6,2.30),float3(1077.4,260.5,1.45),float3(1191.5,315.5,1.55),float3(985.4,141.7,1.45),float3(804.9,26.5,1.25),float3(817.7,143.9,1.25),float3(812.4,197.3,1.30),float3(759.6,298.5,1.25),float3(920.4,341.5,1.50),float3(1618.5,161.4,1.75),float3(1598.5,133.9,1.30),float3(1529.2,165.7,1.55),float3(1519.6,209.6,2.25),float3(1556.3,247.4,1.50),float3(1553.3,306.1,2.55),float3(1362.8,201.2,1.95),float3(1261.5,274.2,2.20),float3(1362.5,263.7,1.60),float3(807.7,130.4,1.45),float3(749.7,164.5,1.30),float3(704.7,181.0,1.90),float3(666.0,145.9,1.55),float3(638.3,84.2,1.85),float3(651.6,228.8,1.25),float3(629.2,283.8,2.75),float3(589.8,197.8,1.55),float3(528.3,191.8,1.25),float3(432.3,209.0,1.40),float3(511.2,262.8,1.25),float3(452.8,272.2,1.30),float3(1176.0,254.1,1.60),float3(1220.5,121.0,1.88),float3(1132.5,25.0,1.95),float3(1070.0,103.0,1.30),float3(1064.9,295.4,1.45),float3(1059.5,319.0,1.40),float3(101.5,29.2,1.95),float3(121.4,42.2,2.10),float3(139.6,63.1,1.80),float3(107.3,81.5,1.80),float3(100.2,94.8,2.75),float3(99.9,112.6,1.85),float3(109.0,165.3,2.10),float3(124.3,190.9,1.75),float3(140.6,221.2,1.45),float3(121.2,243.9,1.60),float3(86.5,266.8,2.30),float3(59.4,258.4,1.75),float3(61.1,246.4,2.05),float3(64.0,225.4,2.45),float3(679.4,210.9,1.75),float3(620.1,200.4,1.90),float3(607.7,281.5,2.35),float3(592.9,121.8,1.85),float3(523.8,149.8,1.65),float3(486.3,137.5,2.25),float3(440.6,161.9,1.60),float3(457.5,201.3,1.95),float3(648.4,44.0,1.35),float3(633.2,324.0,1.70),float3(1070.0,56.5,1.45),float3(1057.2,92.5,1.70),float3(961.8,261.0,1.25),float3(939.9,287.5,1.25),float3(807.6,215.1,1.40),float3(730.0,114.2,1.85),float3(756.5,122.7,1.40),float3(824.2,125.4,1.25),float3(886.3,131.8,1.25),float3(1464.5,192.3,1.35),float3(1367.0,157.3,1.80),float3(1291.1,110.4,1.80),float3(1255.9,120.0,1.35),float3(1239.9,107.8,1.40),float3(1225.5,108.7,1.25),float3(1247.9,95.3,1.25),float3(1266.5,177.0,1.25),float3(1187.2,175.2,1.40),float3(1139.0,161.6,1.25),float3(1135.5,188.7,1.25),float3(1193.8,228.8,1.25),float3(1182.6,248.7,1.60),float3(88.8,24.9,1.25),float3(98.8,69.4,1.25),float3(87.9,153.1,1.45),float3(76.7,210.4,1.25),float3(60.8,271.1,1.35),float3(93.9,236.7,1.25),float3(114.0,224.5,1.25),float3(162.3,193.6,1.25),float3(190.8,187.0,1.25),float3(288.4,161.6,1.25),float3(329.0,159.1,1.25),float3(350.3,145.7,1.25),float3(379.2,163.2,1.40),float3(365.4,185.2,1.25),float3(334.7,190.7,1.25)};
static const int2 LINE[119]={int2(0,1),int2(1,2),int2(2,3),int2(4,5),int2(5,6),int2(6,7),int2(7,8),int2(8,9),int2(9,10),int2(7,11),int2(11,12),int2(12,13),int2(14,15),int2(15,16),int2(16,17),int2(17,18),int2(14,19),int2(19,20),int2(20,21),int2(21,22),int2(20,23),int2(23,24),int2(19,25),int2(26,27),int2(27,28),int2(28,29),int2(28,30),int2(31,32),int2(32,33),int2(33,34),int2(34,35),int2(35,36),int2(34,37),int2(37,38),int2(38,39),int2(39,36),int2(37,39),int2(40,41),int2(41,42),int2(42,43),int2(43,44),int2(42,45),int2(45,46),int2(46,47),int2(47,43),int2(47,48),int2(48,49),int2(46,50),int2(50,51),int2(52,53),int2(53,54),int2(54,55),int2(55,53),int2(55,56),int2(56,57),int2(58,59),int2(59,60),int2(59,61),int2(61,62),int2(62,63),int2(63,64),int2(64,65),int2(65,66),int2(66,67),int2(67,68),int2(68,69),int2(69,70),int2(70,71),int2(81,74),int2(74,72),int2(72,73),int2(73,74),int2(74,79),int2(79,76),int2(76,73),int2(73,75),int2(75,76),int2(76,77),int2(77,78),int2(78,79),int2(75,80),int2(82,83),int2(83,84),int2(84,85),int2(85,86),int2(86,87),int2(87,88),int2(88,89),int2(89,90),int2(90,83),int2(91,92),int2(92,93),int2(93,94),int2(94,95),int2(95,96),int2(95,97),int2(93,98),int2(98,99),int2(99,100),int2(100,101),int2(99,103),int2(99,102),int2(102,103),int2(104,105),int2(105,106),int2(106,107),int2(107,108),int2(108,109),int2(109,110),int2(110,111),int2(111,112),int2(112,113),int2(113,114),int2(114,115),int2(115,116),int2(116,117),int2(117,118),int2(118,114),int2(104,106)};
static const int STARS_OF[13]={0,4,14,26,31,40,52,58,72,82,91,104,119};
static const int LINES_OF[13]={0,3,12,23,27,37,49,55,68,81,90,103,119};
static const float4 BOX[12]={float4(461,63,819,305),float4(18,19,462,229),float4(952,-1,1328,345),float4(730,-3,950,371),float4(1232,104,1648,336),float4(402,54,838,314),float4(1029,-5,1251,349),float4(29,-1,171,297),float4(411,14,709,354),float4(700,26,1100,318),float4(1106,65,1494,279),float4(31,-5,409,301)};
//END SIGNS
/// One sign of the zodiac, `age` seconds after its stars begin to wake: they brighten, fine broken lines draw themselves from star to
/// star with a light that travels along them, then the lines fade and the stars settle back into the sky
void sign136(V q,int k,float age,float sky,inout C c){
 float4 box=BOX[k];
 [branch]if(age>10.||any(q<box.xy)||any(q>box.zw))return;
 int s0=STARS_OF[k],s1=STARS_OF[k+1],l0=LINES_OF[k],l1=LINES_OF[k+1];float n=l1-l0;
 float drawn=saturate((age-1.1)/3.6)*n,fade=smoothstep(8.6,7.0,age),line_=0,haze=0,tip=0,grain=.80+.40*N(q*.33);
 [loop]for(int i=l0;i<l1;i++){
  float h0=i-l0,g=saturate(drawn-h0);
  V A=STAR[LINE[i].x].xy,B=STAR[LINE[i].y].xy,e=B-A;float len=length(e),gap=min(9.,.24*len);V D=e/len;
  V d=q-A;float x=dot(d,D),y=dot(d,V(-D.y,D.x)),reach=gap+(len-2*gap)*g,h=clamp(x,gap,reach),off=length(V(x-h,y));
  // Far from this line there is nothing to add
  [branch]if(g>0&&off<34){
   float along=(h0+saturate((h-gap)/(len-2*gap)))/n,w=frac(age*.30-along*.9+.15)-.5,lit=exp(-w*w*30);
   // Fine as a hair: thinner towards the stars, with a little grain of the paper
   float ends=smoothstep(gap-2,gap+16,x)*smoothstep(len-gap+2,len-gap-16,x);
   line_=max(line_,(exp(-off*off*(1.30-.55*lit))*(.36+.30*ends+.45*lit)*grain+exp(-off*.40)*(.03+.15*lit))*(g<1?1:.72+.28*ends));
   haze=max(haze,exp(-off*.075)-.078);
   if(g<1)tip+=glow(d-D*reach,2.6)+.3*glow(d-D*reach,9);
  }
 }
 float wake=smoothstep(1.0,4.5,age)*fade;
 c+=sky*(C(1,.83,.55)*(.88*line_*fade+1.05*tip*fade)+C(.55,.62,.95)*.050*haze*wake);
 float light_=0;C tint=0;
 [loop]for(int i=s0;i<s1;i++){
  float3 s=STAR[i];V d=q-s.xy;
  [branch]if(dot(d,d)<900){
   float m=i-s0,on=smoothstep(.09*m,.09*m+1.1,age)*smoothstep(9.9,7.9,age),tw=.90+.10*sin(T*(1.3+.37*frac(m*.618))+i*2.4),r=s.z;
   float v=glow(d,r*1.10)*1.15+glow(d,r*3.4)*.20;
   // The brightest have four fine rays, as the painted ones do
   if(r>1.75){V a=abs(d);v+=saturate((r-1.75)*1.4)*.65*(exp(-a.y*a.y*1.3-a.x*a.x/(r*r*14))+exp(-a.x*a.x*1.3-a.y*a.y/(r*r*20)));}
   light_+=v*on*tw;
  }
 }
 c+=sky*light_*1.33*C(1,.80,.46);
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
 // A new sign every five seconds, all twelve in a minute; the one before is still fading
 {float k=t/5;int now=(int)k;float age=frac(k)*5;
  sign136(q,now%12,age,sky,c);sign136(q,(now+11)%12,age+5,sky,c);}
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
