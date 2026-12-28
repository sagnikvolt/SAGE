// name: Coral Lagoon
// shelves: Nature, Adventure
// day: Morning, Afternoon
// effort: 189
// colours: f0fbff 0e3f5e da3114 17a3a8
// night: no
// dial: 5
// clock: 0.165 0.115
// widgets: 0.16
// stamp: 25
#define FOCUS .45
static const float DOWN=556;
#define BLADES 38
static const float4 BLADE_AT[38]={float4(277,1286,204,106),float4(747,1286,96,97),float4(0,1420,193,72),float4(845,1286,158,97),float4(1530,1024,107,112),float4(203,1286,72,107),float4(385,1420,73,55),float4(1595,1286,50,50),float4(195,1420,91,66),float4(755,1420,120,42),float4(460,1420,123,52),float4(1363,1286,89,78),float4(1005,1286,62,87),float4(655,1420,54,44),float4(585,1420,68,49),float4(877,1420,107,38),float4(288,1420,95,57),float4(1530,1286,63,70),float4(986,1420,57,38),float4(1152,1420,28,35),float4(1045,1420,67,38),float4(1182,1420,66,34),float4(1250,1420,61,34),float4(711,1420,42,43),float4(1114,1420,36,36),float4(1439,1024,89,154),float4(1205,1024,73,196),float4(498,1024,81,241),float4(369,1024,127,243),float4(581,1024,214,234),float4(797,1024,249,220),float4(1158,1286,203,80),float4(0,1286,201,132),float4(1048,1024,155,198),float4(108,1024,99,249),float4(0,1024,106,260),float4(209,1024,158,249),float4(1280,1024,157,187)};
static const float4 BLADE_ON[38]={float4(1219,97,1415,104),float4(1327,98,1415,104),float4(1229,63,1415,104),float4(1263,14,1415,104),float4(1315,-1,1415,104),float4(1377,4,1415,104),float4(1409,69,1415,104),float4(1409,98,1415,104),float4(1116,183,1198,190),float4(1083,184,1198,190),float4(1082,149,1198,190),float4(1116,119,1198,190),float4(1165,110,1198,190),float4(1192,167,1198,190),float4(1506,136,1566,143),float4(1466,129,1566,143),float4(1476,93,1566,143),float4(1515,80,1566,143),float4(1561,121,1566,143),float4(1559,137,1566,143),float4(1243,222,1302,227),float4(1239,218,1302,227),float4(1245,200,1302,227),float4(1269,188,1302,227),float4(1298,205,1302,227),float4(-6,496,75,635),float4(9,442,75,635),float4(57,401,75,635),float4(69,396,75,635),float4(70,405,75,635),float4(68,426,75,635),float4(1315,766,1515,823),float4(1317,697,1515,823),float4(1363,629,1515,823),float4(1426,576,1515,823),float4(1509,564,1515,823),float4(1512,576,1515,823),float4(1513,638,1515,823)};
static const int BLADE_GO[145]={0,0,0,0,0,0,0,0,0,0,0,2,7,14,24,31,35,35,35,35,35,35,35,35,35,35,35,40,53,66,77,86,92,92,92,92,92,92,92,92,92,92,92,97,108,117,120,121,122,126,130,133,134,134,134,134,134,134,134,134,134,134,134,134,134,140,146,149,150,150,150,150,150,150,150,150,150,150,150,150,150,156,162,165,166,166,166,166,166,166,166,166,166,167,169,174,177,183,189,192,193,193,193,193,193,193,193,193,193,195,198,204,207,207,207,207,207,207,207,207,207,207,207,207,207,210,214,221,224,224,224,224,224,224,224,224,224,224,224,224,224,227,231,238,241};
static const int BLADE_IN[241]={11,12,0,2,3,11,12,0,1,2,3,4,5,12,0,1,2,3,4,5,6,7,15,16,5,6,7,15,16,17,18,15,16,17,18,8,9,10,11,12,0,2,3,8,9,10,11,12,13,20,21,22,23,0,1,2,3,4,5,12,13,20,21,22,23,24,0,1,2,3,4,5,6,7,15,16,24,5,6,7,14,15,16,17,18,19,14,15,16,17,18,19,8,9,10,11,12,0,8,9,10,11,12,13,20,21,22,23,0,1,12,13,20,21,22,23,24,0,1,24,14,14,27,28,29,30,27,28,29,30,28,29,30,30,25,26,27,28,29,30,25,26,27,28,29,30,28,29,30,30,25,26,27,28,29,30,25,26,27,28,29,30,28,29,30,30,33,33,34,33,34,35,36,37,35,36,37,25,26,27,28,29,30,25,26,27,28,29,30,28,29,30,30,32,33,32,33,34,32,33,34,35,36,37,35,36,37,31,32,33,31,32,33,34,31,32,33,34,35,36,37,35,36,37,31,32,33,31,32,33,34,31,32,33,34,35,36,37,35,36,37};
#define SHELL125 V(483,1286),V(262,103),DOWN
#define SHELL125_ 483,1286,262,103
#define NEAR125 V(1069,1286),V(87,83),DOWN
#define NEAR125_ 1069,1286,87,83
#define FAR125 V(1454,1286),V(74,73),DOWN
#define FAR125_ 1454,1286,74,73
/// A fish swims: `d` from its middle in pixels, `z` its size, `face` 1 to the right, -1 to the left and all between while it turns.
float4 fish(V d,float z,float face,float phase){
 float side=face<0?-1.:1.,wide=max(abs(face),.16);
 V q=V(d.x*side/wide,d.y)/z;
 [branch]if(abs(q.x)>72||abs(q.y)>50)return 0;
 // The tail sweeps to us and away: from the side it grows short and long
 float back=saturate((18-q.x)/80),sweep=sin(T*7.5+phase);
 q.x=q.x<18?18-(18-q.x)*(1+.42*back*sweep*sweep):q.x;q.y+=2.6*back*sin(T*7.5+phase-1.2);
 float4 f=z>.60?part(q+V(66,41),V(0,936),V(132,82),DOWN):part((q+V(66,41))*.5,V(140,936),V(66,41),DOWN);
 f.rgb*=1+.16*back*sweep;
 return f;
}
V move(V u){
 V q=u*V(1664,936);
 float y=q.y,x=q.x;
 float water=smoothstep(330,352,y)*smoothstep(452,403,y);
 float swell=7*sin(x*.008-T*.92)+3*sin(x*.023-T*1.61);
 V a=V(3*sin(.17*y+2*T+x*.021),1.4*sin(.26*y+2.3*T)+swell*smoothstep(344,384,y))*water;
 a.x+=smoothstep(282,134,y)*smoothstep(1110,980,x)*5*sin(T*.18+x*.006+y*.01);
 float trunks=min(abs(x-1415-.51*(y-104)),min(abs(x-1198-.55*(y-190)),min(abs(x-1566+.21*(y-143)),abs(x-1302-.34*(y-227)))));
 a.x+=smoothstep(14,29,trunks)*smoothstep(1100,1200,x)*smoothstep(328,260,y)*smoothstep(154,203,y)*2.6*wind(u.x*5,T);
 return a/V(1664,936);
}
C life(V u,V p,C c){
 V q=u*V(1664,936);
 int h=cell(q);
 [loop]for(int j=BLADE_GO[h];j<BLADE_GO[h+1];j++){
    int i=BLADE_IN[j];
    float4 a=BLADE_AT[i],b=BLADE_ON[i];
    V d=q-b.zw;
    float w=b.w<300?wind(b.z*.002,T):sin(.8*T+b.z*.006+d.y*.004);
    float ang=(.029*w+.008*sin(i*3.4+T*1.36))*saturate(length(d)/112);
    float4 l=part(turn(d,ang)+b.zw-b.xy,a.xy,a.zw,DOWN);
    c=lerp(c,l.rgb,l.a);
 }
 float t=60*frac(T/60);
 float stroke=1.66*T+.64*sin(.57*T);
 V center=V(-246+36*t+4*sin(stroke),657+24*sin(t*.23)+6*sin(stroke-.9));
 V d=q-center;
 float deep=smoothstep(409,469,q.y);
 c=lerp(c,C(.13,.65,.77),smoothstep(358,381,q.y)*smoothstep(424,402,q.y)*smoothstep(.73,.975,light(c))*(.38+.36*sin(q.x*.045+T*2.42)));
 c+=C(1,1,.91)*.56*glints(u,.35)*smoothstep(424,396,q.y)*cool(c);
 float ray=u.x-.35*(u.y-.44)*(u.x-.38);
 c+=C(.65,1,.95)*.21*deep*exp(-3.2*(u.y-.44))*smoothstep(.35,.85,.6*N(V(ray*22+T*.16,2))+.4*N(V(ray*47-T*.21,7)));
 // Refracted sunlight crosses the fixed reef.
 [branch]if(q.y>525){
   V uv=q*V(.033,.059)+V(.46,-.31)*T;
   V wave=uv+.77*sin(uv.yx+V(.74,-.63)*T);
   float net=abs(sin(wave.x)+.83*sin(wave.y)+.5*cos(wave.x-wave.y));
   c+=C(.8,1,.83)*(.04+.12*zone(q,V(809,862),V(395,316)))*smoothstep(525,706,q.y)*smoothstep(.43,.01,net);
 }
 c*=1-.21*glow((d-V(12,145))*V(.32,1),38);
 [branch]if(q.y>430&&q.y<920){
   [loop]for(int k=0;k<6;k++){
     float x=frac(T/60+.31-.065*k-.13*step(3,k))*2240-245;
     V at=V(x+10*sin(T*.48+k),520+24*sin(T*.53+k*2.1)+10*(k%3));
     float4 f=fish(turn(q-at,-.17*cos(T*.53+k*2.1)),.56+.14*(k%3),1,k*1.74);
     c=lerp(c,lerp(f.rgb,C(.06,.64,.76),.16),f.a);
   }
   float duck=smoothstep(31,35,t)-smoothstep(46,50,t);
   V at=V(1120+21*sin(.67*T)+80*duck,660+8*sin(T)+193*duck);
   float4 reef=fish(turn(q-at,.12*cos(T)+.31*(sin(3.14159*smoothstep(31,35,t))-sin(3.14159*smoothstep(46,50,t)))),.89,-1,1);
   c=lerp(c,reef.rgb,reef.a);
   [branch]if(abs(d.x)<164&&abs(d.y)<147){
      V z=turn(d,-.14*cos(t*.23)-.04*cos(stroke));
      float flap=sin(stroke);
      V farArm=turn(z-V(64,12),1.01+.55*flap);
      float4 farF=part(farArm+V(64,12),FAR125);
      c=lerp(c,farF.rgb*C(.77,.83,.94),farF.a);
      V body=z+V(131,51);
      body.y+=4*sin(stroke+.6)*smoothstep(61,9,body.x);
      float4 shell=part(body,SHELL125);
      c=lerp(c,shell.rgb*C(.91,.99,1)+C(0,.044,.078),shell.a);
      V arm=turn(z-V(42,8),.24+.67*flap);
      arm.y/= .82+.18*cos(stroke);
      float4 fin=part(arm+V(76,13),NEAR125);
      c=lerp(c,fin.rgb*C(.86,.94,.98)+C(.01,.05,.084),fin.a);
   }
 }
 V b=V(p.x*13+.1*sin(T*1.3+p.y*9),p.y*7+T*.42);
 float r=rnd(floor(b));V f=frac(b)-.5+.22*sin(V(r*60,r*90));f.x*=.54;
 float l=length(f),s=.018+.022*frac(r*31);
 c+=C(.85,1,1)*step(.86,r)*deep*(.38*smoothstep(.016,0,abs(l-s))+.5*glow(f+.3*s,.007));
 return c;
}
