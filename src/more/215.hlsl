// name: Glass Garden
// shelves: Nature, Calm
// day: Night, Evening
// effort: 128
// colours: 2c1138 fdeef6 f2a6c0 a9c4f0
// night: yes
// dial: 4
// clock: 0.190 0.180
// widgets: 0.145
// stamp: 18
#define FOCUS .68
static const float DOWN=848;
#define GLASSS 17
static const float4 GLASS_AT[17]={float4(0,936,678,508),float4(0,1446,418,202),float4(1326,936,306,212),float4(680,936,291,304),float4(1385,1446,121,139),float4(420,1446,305,182),float4(973,936,351,225),float4(817,1650,58,76),float4(727,1446,255,169),float4(170,1650,199,122),float4(984,1446,228,157),float4(1214,1446,169,143),float4(0,1650,168,134),float4(371,1650,210,122),float4(718,1650,97,93),float4(1508,1446,154,107),float4(583,1650,133,101)};
static const float4 GLASS_ON[17]={float4(751,16,1211,391),float4(823,699,1218,869),float4(1000,515,1281,706),float4(1339,268,1350,566),float4(1454,107,1473,230),float4(573,543,750,694),float4(1319,579,1488,777),float4(885,631,899,692),float4(557,361,649,486),float4(281,511,388,604),float4(129,611,246,729),float4(1501,392,1597,499),float4(1304,771,1459,894),float4(1002,808,1215,905),float4(500,442,574,516),float4(1062,599,1137,681),float4(66,709,131,780)};
static const int GLASS_GO[145]={0,0,0,0,0,0,0,1,2,3,4,5,6,7,9,10,11,11,11,11,11,11,11,12,13,14,15,16,17,18,20,21,22,22,22,22,22,22,22,23,24,25,26,27,28,30,33,35,37,37,37,37,37,37,38,40,42,44,45,46,47,49,51,53,55,55,55,56,57,59,62,65,68,71,73,75,77,80,82,84,86,87,88,90,92,94,97,100,103,107,111,114,117,121,124,127,130,132,134,137,139,140,141,142,144,147,151,154,157,160,161,162,163,165,167,169,170,170,171,172,174,177,182,186,190,194,196,198,199,200,201,202,202,202,202,202,203,204,206,208,210,212,213,214,214};
static const int GLASS_IN[214]={0,0,0,0,0,0,0,0,4,4,4,0,0,0,0,0,0,0,0,4,4,4,0,0,0,0,0,0,0,3,0,3,4,3,4,3,4,8,0,8,0,8,0,8,0,0,0,0,3,0,3,3,11,3,11,9,9,9,14,5,8,14,0,5,8,0,5,8,0,5,8,0,2,0,2,0,2,0,2,3,0,3,3,11,3,11,10,10,9,10,9,10,9,14,5,8,14,0,5,8,0,5,8,0,5,7,8,0,2,7,15,0,2,15,0,2,15,0,2,3,6,0,3,6,3,6,11,3,6,11,10,16,10,16,9,10,16,9,10,9,5,5,1,5,1,5,7,1,2,7,15,1,2,15,1,2,15,1,2,6,6,6,6,10,16,10,16,10,16,10,5,5,1,5,1,5,7,1,2,7,13,15,1,2,13,15,1,2,13,15,1,2,6,12,6,12,6,12,6,16,16,16,1,1,1,13,1,13,1,13,1,12,12,12};
#define DEW V(877,1650),V(44,40),DOWN
#define DEW_ 877,1650,44,40
V stem215(V q){
 float h=saturate((904-q.y)/475);
 float k=wind(q.x*.0011,T)*(.9+4.2*h)+1.6*sin(q.x*.026+T*1.1);
 return V(k,.29*k)*smoothstep(917,747,q.y);
}
V move(V u){return -stem215(u*V(1664,936))/V(1664,936);}
float flex215(float t){
 float a=max(0,t-20),b=max(0,t-37);
 return .036*smoothstep(19.9,20.25,t)*smoothstep(37.35,37,t)
 +.023*sin(a*7)*exp(-a*1.26)-.023*sin(b*7)*exp(-b*1.45);
}
float bend215(int j,float t){
 float a=wind(.39+j*.831,T*.72);
 return j==0?.023*a+.008*sin(.56*T):j==1?.017*a-flex215(t):(.038+.016*step(4,j))*a;
}
void bead215(V d,float size,float stretch,inout C c){
 float4 f=part(d*V(stretch,1/stretch)/max(.001,size)+V(22,20),DEW);
 c=lerp(c,f.rgb,f.a*smoothstep(.01,.12,size));
 c+=C(1,.82,.64)*size*(.43*glow(d+V(9,6)*size,4)+.15*glow(d,23));
}
V arc215(V a,V b,V d,float h){return lerp(lerp(a,b,h),lerp(b,d,h),h);}
C life(V u,V p,C c){
 V q=u*V(1664,936),z=q-stem215(q);
 float t=T%60;
 int g=clamp(int(q.x/104),0,15)+16*clamp(int(q.y/104),0,8);
 [loop]for(int n=GLASS_GO[g+1]-1;n>=GLASS_GO[g];n--){
 int j=GLASS_IN[n];float4 on=GLASS_ON[j],at=GLASS_AT[j];
 V d=z-on.xy;
 [branch]if(all(d>-23)&&all(d<at.zw+23)){
 V b=turn(z-on.zw,-bend215(j,t))+on.zw;
 float4 f=part(b-on.xy,at.xy,at.zw,DOWN);
 c=lerp(c,f.rgb*(1+.055*sin(T*.79+j*2.47)),f.a);
 }}
 // Each corolla carries its own warm core. Light follows the impact outwards.
 float echo=glow(V(t-37.55-length(q-V(835,897))*.006,0),.86);
 float l=glow(q-V(1125,326),122)*(.16+.095*sin(T*.73)+.024*sin(T*2.61));
 l+=glow(q-V(743,668),65)*(.18+.11*sin(T*.85+1));
 l+=glow(q-V(1510,742),73)*(.18+.12*sin(T*.69+3));
 l+=(glow(q-V(668,471),59)+glow(q-V(252,712),54)+glow(q-V(381,589),49)+glow(q-V(1603,475),55))*(.12+.1*sin(T*.83+q.x*.009));
 float glass=smoothstep(.22,.58,light(c));
 float w=q.x*.025+q.y*.016+1.8*sin(T*.49+q.y*.013)-1.16*T;
 c+=glass*(.052+.05*cos(w+C(0,2.1,4.2))+.59*gleam(p,67));
 c+=C(1,.58,.27)*(l+echo*(.27*glass+.06));
 [branch]if(q.x>705&&q.x<1100&&q.y>380){
 V root=V(1211,391);
 V lip=root+turn(V(935,511)-root,bend215(0,t));
 lip+=stem215(lip);
 float grow=.05+.92*smoothstep(0,18.8,t);
 float h=saturate(t-19);
 float stretch=1+.27*smoothstep(17.7,19,t)*smoothstep(20,19,t);
 V start=lip+V(0,12*grow*stretch);
 float roll=saturate((t-22)/15);roll*=roll;
 V base=roll<.5?arc215(V(965,726),V(924,730),V(892,758),2*roll):arc215(V(892,758),V(842,798),V(833,866),2*roll-1);
 V leaf=V(1218,869);
 float release=.017*wind(1.221,(T-max(0,t-37))*.72)-.036;
 V drop=leaf+turn(base-leaf,t>37?release:bend215(1,t));
 drop+=stem215(drop);
 float fall=saturate((t-37)*2.5);
 drop+=V(-10*fall,21*fall*fall);
 float join=smoothstep(19.94,20.04,t);
 float size=(.79+.36*join)*smoothstep(37.43,37.21,t)+.79*smoothstep(45,60,t);
 bead215(q-drop,size,1-.24*glow(V(t-20.08,0),.14),c);
 if(t<20.08)bead215(q-lerp(start,drop,h*h),grow*(1-join),stretch,c);
 float impact=max(0,t-37.3);
 V r=(q-V(823,900))*V(.68,1.8);
 c+=C(1,.62,.28)*.56*glow(V(length(r)-impact*44,0),8)*smoothstep(37.25,37.46,t)*exp(-impact*1.7);
 }
 c+=C(1,.77,.66)*.77*sparks(p+2,6.5);
 c+=C(.7,.78,1)*.51*sparks(p*1.4+8,7)*smoothstep(.45,.75,u.y);
 return c;
}
