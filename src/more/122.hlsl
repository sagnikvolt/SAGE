// name: Balcony Stars
// shelves: City lights, Calm
// day: Night, Evening
// effort: 193
// colours: 17154a fff1de ffba5e f0809f
// night: yes
// dial: 5
// clock: 0.235 0.155
// widgets: 0.19
// stamp: 14
#define FOCUS .66
static const float DOWN=640;
#define BLOOMS 7
static const float4 BLOOM_AT[7]={float4(1037,1332,108,97),float4(1475,1332,58,40),float4(1147,1332,143,97),float4(1535,1332,43,37),float4(1613,936,49,73),float4(1292,1332,81,81),float4(855,1332,180,114)};
static const float4 BLOOM_ON[7]={float4(85,630,139,716),float4(215,612,244,654),float4(302,585,375,677),float4(429,675,452,711),float4(473,689,496,752),float4(77,747,112,824),float4(159,667,251,770)};
#define HERBS 10
static const float4 HERB_AT[10]={float4(374,936,555,361),float4(1079,936,249,311),float4(399,1332,182,225),float4(0,1332,214,241),float4(216,1332,181,238),float4(583,1332,164,152),float4(1330,936,229,277),float4(0,936,372,394),float4(931,936,146,314),float4(1375,1332,98,65)};
static const float4 HERB_ON[10]={float4(-6,581,285,840),float4(1421,631,1582,935),float4(788,530,888,581),float4(923,395,1034,483),float4(1001,204,1111,438),float4(1131,351,1212,457),float4(841,-6,930,0),float4(1059,-6,1260,0),float4(1416,-6,1511,0),float4(959,550,1006,609)};
static const int HERB_GO[145]={0,0,0,0,0,0,0,0,1,2,4,6,7,8,10,12,13,13,13,13,13,13,13,13,14,15,18,21,23,24,26,28,29,29,29,29,29,29,29,29,30,31,34,37,39,40,42,44,45,45,45,45,45,45,45,45,45,46,49,53,57,59,61,63,64,64,64,64,64,64,64,64,65,67,70,73,76,77,77,77,77,78,79,80,81,82,83,83,84,87,90,93,95,96,97,98,99,100,101,102,103,104,105,105,106,109,112,114,115,115,116,117,118,119,120,121,122,123,124,124,125,126,127,127,127,127,128,129,130,131,132,133,134,135,136,136,136,136,136,136,136,136,137,138,139};
static const int HERB_IN[139]={6,6,6,7,6,7,7,7,7,8,7,8,8,6,6,4,6,7,4,6,7,4,7,7,7,8,7,8,8,6,6,4,6,7,4,6,7,4,7,7,7,8,7,8,8,3,3,4,7,3,4,5,7,3,4,5,7,5,7,7,8,7,8,8,2,2,3,2,3,4,3,4,5,3,4,5,5,0,0,0,0,0,0,2,2,3,9,2,3,9,3,5,9,3,5,5,1,1,1,0,0,0,0,0,0,2,2,3,9,2,3,9,3,9,3,1,1,1,0,0,0,0,0,0,2,2,2,1,1,1,0,0,0,0,0,0,1,1,1};
#define SILK V(1561,936),V(50,92),DOWN
#define SILK_ 1561,936,50,92
#define FAN V(749,1332),V(104,118),DOWN
#define FAN_ 749,1332,104,118
float bell122(float t,float a,float w){float d=(t-a)/w;return exp2(-d*d);}
float cord122(V q){
 float x=q.x-1262;
 float y=q.x<1224?329-.0068*(q.x-1130)*(q.x-1130):270-.0037*x*x;
 return smoothstep(31,12,abs(q.y-y-4))*smoothstep(1130,1169,q.x)*smoothstep(1440,1395,q.x);
}
float swing122(float x){return 1.64*sin(1.31*T+.006*x+.31*sin(T*.72));}
V move(V u){
 V q=u*V(1664,936);
 float river=zone(q,V(448,559),V(34,34))+zone(q,V(393,573),V(16,23))+zone(q,V(398,461),V(39,10))+zone(q,V(457,432),V(29,8));
 river+=zone(q,V(447,581),V(43,23))+zone(q,V(526,554),V(25,19))+zone(q,V(422,480),V(35,6))+zone(q,V(367,463),V(25,9));
 river=saturate(river);
 float hem=zone(q,V(1338,763),V(126,42))*smoothstep(0,12,q.y-721-.32*(q.x-1220));
 float gust=pow(.5+.5*sin(.72*T+.6*sin(.35*T)),3);
 float cloud=smoothstep(210,292,q.y)*smoothstep(345,317,q.y)*smoothstep(980,780,q.x);
 return V(hem*gust*1.8*sin(3*T+q.x*.092)+13*cloud*sin(.105*T)+river*1.7*sin(.59*q.y+T*2),-cord122(q)*swing122(q.x)+river*.71*sin(T*1.8+q.x*.12))/V(1664,936);
}
V flight122(float t){
 float a=smoothstep(0,19,t),b=smoothstep(23,36,t),d=smoothstep(42,59,t);
 float r=TAU*smoothstep(17,24,t);
 V m=lerp(V(-95,417),V(1472-79*cos(r),187-69*sin(r)),a);
 m+=sin(a*3.14159)*V(48*sin(.96*t),124*sin(.61*t));
 m=lerp(m,V(1005,563),b)+sin(b*3.14159)*V(64*sin(.92*t),51*sin(.88*t));
 m=lerp(m,V(-105,190),d)+sin(d*3.14159)*V(36*sin(t),-130+72*sin(.78*t));
 return m+V(6*sin(2.37*t),10*sin(2.7*t))*(1-smoothstep(31,34,t)+smoothstep(44,47,t));
}
static const V bulbs122[24]={V(51,623),V(185,575),V(287,589),V(394,539),V(472,541),V(543,513),V(615,487),V(675,507),V(726,506),V(773,493),V(807,480),V(850,452),V(887,466),V(914,457),V(934,430),V(954,438),V(1147,334),V(1173,326),V(1196,308),V(1235,277),V(1328,261),V(1369,237),V(1403,209),V(1434,177)};
C life(V u,V p,C c){
 V q=u*V(1664,936);
 float t=frac(T/60)*60;
 float rest=smoothstep(35.7,36.3,t)-smoothstep(41.9,42.35,t);
 float dip=4*rest+2*bell122(t,36.4,.15)-2.1*bell122(t,42.45,.2);
 float seed=rnd(floor(q/V(6,7)));
 float city=smoothstep(345,396,q.y)*smoothstep(560,402,q.y)*smoothstep(1050,910,q.x)*smoothstep(.39,.84,c.r);
 c*=1+city*.32*sin(T*(.63+seed)+seed*54);
 c+=C(.8,.89,1)*smoothstep(283,166,q.y)*smoothstep(.31,.7,c.r)*smoothstep(850,800,q.x)*(.25+.25*sin(T*2+seed*49));
 float water=zone(q,V(438,574),V(47,30))+zone(q,V(399,462),V(49,11))+zone(q,V(449,432),V(31,8))+zone(q,V(527,552),V(21,17))+zone(q,V(367,600),V(33,24));
 c+=water*cool(c)*C(.19,.26,.48)*pow(saturate(.54+.36*sin(1.32*q.y+2*T+.11*q.x)+.21*sin(.31*q.x-1.4*T+q.y)),5);
 float f=frac((T+15)/29)*10;
 V tail=turn(q-lerp(V(744,38),V(276,267),f),.455);
 c+=C(.71,.85,1)*smoothstep(0,.19,f)*smoothstep(.96,.67,f)*(.75*glow(tail,2)+.47*glow((tail-V(32,0))*V(.025,1),1.2));
 float breeze=sin(T*.81+.7*sin(T*.51))+.38*sin(T*1.63);
 int cell=int(q.x/104)+16*int(q.y/104);
 [loop]for(int k=HERB_GO[cell];k<HERB_GO[cell+1];k++){
    int i=HERB_IN[k];
    float4 a=HERB_AT[i],h=HERB_ON[i];
    V z=q-h.xy;
    [branch]if(all(z>-10)&&all(z<a.zw+10)){
      float phase=i*4.7+q.x*.041+q.y*.014;
      float w=saturate((abs(q.y-h.w)+.21*abs(q.x-h.z))/(i==9?48:155));
      V sway=w*V((2.5*breeze+1.9*sin(phase+T*1.31)+.7*sin(T*2.2+.08*q.x)),1.45*sin(phase+T*1.04));
      if(i==4)sway*=smoothstep(1167,1100,q.x)*smoothstep(5,16,abs(q.x-1128));
      if(i==7||i==4){
        sway*=smoothstep(11,19,abs(q.x-1202));
        sway=lerp(sway,V(0,swing122(q.x)),cord122(q));
      }
      if(i==9)sway=sway*.32+w*V(-.54*dip,dip);
      float4 leaf=part(z-sway,a.xy,a.zw,DOWN);
      c=lerp(c,leaf.rgb*(1+.044*w*sin(phase+1.7*T)),leaf.a);
    }
 }
 [branch]if(q.x<546&&q.y>570&&q.y<846){
   [loop]for(int n=0;n<BLOOMS;n++){
     float4 a=BLOOM_AT[n],h=BLOOM_ON[n];
     V z=q-h.xy;
     if(all(z>-10)&&all(z<a.zw+10)){
       float phase=q.x*.041+q.y*.014;
       float w=saturate((abs(q.y-840)+.21*abs(q.x-285))/155);
       V sway=w*V(2.5*breeze+1.9*sin(phase+T*1.31)+.7*sin(T*2.2+.08*q.x),1.45*sin(phase+T*1.04));
       V nod=V(1.65*sin(T*1.66+n*3.7),.94*cos(T*1.37+n*1.7))*saturate((h.w-q.y)/42);
       float4 petal=part(z-sway-nod,a.xy,a.zw,DOWN);
       c=lerp(c,petal.rgb*(1+.05*sin(T*1.61+n)),petal.a);
     }
   }
 }
 [branch]if((q.x>1060&&q.y>102&&q.y<380)||(q.x<1030&&q.y>360&&q.y<706)){
    // Bulbs are ordered by x. Skip whole spans outside the 70 px halo.
    int first=q.x>1060?(q.x>1305?20:16):(q.x>920?12:q.x>745?8:q.x>464?4:0);
    int last=q.x>1060?(q.x<1258?20:24):(q.x<402?4:q.x<656?8:q.x<817?12:16);
    [loop]for(int j=first;j<last;j++){
      V l=q-bulbs122[j];
      if(j>=16)l.y-=swing122(q.x);
      if(dot(l,l)<4900)c+=C(1,.58,.16)*glow(l,19)*(.09+.079*sin(T*1.64+j*8)+.047*sin(T*3.73+j*13));
    }
 }
 float heat=sin(3.9*T+.7*sin(T*2))+.55*sin(T*7.7)+.21*sin(T*10.8);
 V lamp=q-V(1473,190);
 c+=C(1,.56,.17)*(.14+.095*heat)*glow(lamp,48);
 c*=1+C(.065,.049,.035)*heat*(glow(lamp,220)+glow(q-V(1285,812),165)+glow(q-V(1056,644),94));
 V cup=(q-V(1094,601))/613;
 c+=C(1,.89,.79)*.24*(steam(cup,0)+steam(cup+V(.013,0),1.7)+steam(cup-V(.012,0),3.9));
 V m=flight122(t)+V(0,2*rest)+V(-.54*dip,dip);
 V z=q-m;
 c*=1-.26*rest*glow((z-V(-3,9))*V(.55,1),6);
 c+=C(1,.61,.2)*.116*glow(z,34);
 [branch]if(dot(z,z)<2500){
   V v=flight122(t+.38)-flight122(t-.38);
   float settle=smoothstep(33.5,35.9,t)-smoothstep(42,44,t);
   v=lerp(v/max(.001,length(v)),V(-.45,-.89),settle);
   V d=turn(z,-atan2(v.x,v.y*-1+.001));
   float flap=.64+.35*sin(T*27+2*sin(T*2.8));
   flap=lerp(flap,.43+.16*sin(T*2.1),rest);
   float size=.19+.09*smoothstep(9,28,t);
   V wing=V(abs(d.x)/flap,d.y)/size;
   wing.y+=wing.x*.19*(1-flap);
   float4 a=part(wing+V(3,59),FAN);
   c=lerp(c,a.rgb*(.75+.25*flap),a.a);
   float4 body=part(d/(size*.91)+V(25,36),SILK);
   c=lerp(c,body.rgb,body.a);
 }
 return c;
}
