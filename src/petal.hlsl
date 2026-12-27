// Petal | original moving prints. Height units, centred crop, y down.
// All motion uses the engine clock so Pause also freezes fine detail.
cbuffer Frame : register(b0) { float2 res; float time; float pad; };
#define V float2
#define C float3
#define T time
C ink(uint n){return C(n>>16,(n>>8)&255,n&255)/255.;}
float rnd(V p){float3 q=frac(p.xyx*.1031);q+=dot(q,q.yzx+33.33);return frac((q.x+q.y)*q.z);}
float N(V p){
 V i=floor(p),f=frac(p);f=f*f*(3-2*f);
 return lerp(lerp(rnd(i),rnd(i+V(1,0)),f.x),lerp(rnd(i+V(0,1)),rnd(i+1),f.x),f.y);
}
float mist(V p){return .55*N(p)+.27*N(p*2.07+9)+.13*N(p*4.2)+.05*N(p*9);}
V turn(V p,float a){return V(p.x*cos(a)-p.y*sin(a),p.y*cos(a)+p.x*sin(a));}
float aa(float d){return saturate(.5-d*res.y*.78);}
float circle(V p,float r){return aa(length(p)-r);}
float oval(V p,float w,float h){return aa((length(p/V(w,h))-1)*min(w,h));}
float box(V p,float w,float h){p=abs(p)-V(w,h);return aa(max(p.x,p.y));}
float stroke(V p,V a,V b,float r){V d=b-a;return circle(p-a-d*saturate(dot(p-a,d)/dot(d,d)),r);}
float glow(V p,float r){return exp2(-dot(p,p)/(r*r));}
#define PAINT(col,alpha) c=lerp(c,(col),saturate(alpha))
#define IV ink(0xfff6db)
#define SUN ink(0xffc483)
#define DARK ink(0x222036)
float flecks(V p,float s,float t){
 V a=p*s;float k=rnd(floor(a));V q=frac(a)-.5+.32*sin(k*74+V(t*.31,t*.43+4));
 return (.5+.5*sin(k*190+t))*smoothstep(.35,1,k)*(glow(q,.021)+.2*glow(q,.10));
}
float birds(V p){
 float a=0;
 [unroll] for(int i=0;i<5;i++){
  V q=p-V((frac(T*.029+i*.028+.49)*2.74-1.37),.32+.023*abs(i-2)+.018*sin(i+T*.63));
  q.x=abs(q.x);
  a+=stroke(q,V(0,0),V(.016,-.004+.008*sin(T*4.3+i)),.0016);
 }return a;
}
C printSky(V p,C high,C low,V sun,float r){
 float fog=mist(p*V(3,8)-V(T*.022,0));
 C c=lerp(high,low,smoothstep(-.16,.77,p.y+.19*(fog-.5)));
 c+=glow(p-sun,r*2.4)*C(.19,.105,.049);
 PAINT(IV,circle(p-sun,r));
 PAINT(IV,.41*smoothstep(.51,.78,fog));
 return c;
}
float ridge(V p,float i){return mist(V(p.x*(1.8+i*.5),i*7+.23));}
C hills(V p,int id){
 bool lake=id==0, dune=id==1, sea=id==2, air=id==4;
 C sky=ink(lake?0x568cb1:dune?0xad5962:sea?0x609eaf:air?0xac9dcc:0x74a9ab);
 C light=ink(lake?0xffdecc:dune?0xffcc8b:sea?0xffebcd:air?0xffcab7:0xffdc99);
 C front=ink(lake?0x133750:dune?0x592139:sea?0x143651:air?0x533d73:0x354338);
 V sun=V(sea?-.24:.30,.32);
 C c=printSky(p,sky,light,sun,dune?.154:.083);
 float shore=sea?.57:.675;
 float y=p.y;
 if((lake||sea)&&y>shore){
  float w=N(p*V(48,430)+T*.6);
  p.y=2*shore-y+(w-.5)*(.02+.12*(y-shore));
  c=lerp(sky,light,saturate(p.y)); 
 }
 [unroll]for(int i=0;i<6;i++){
  float x=p.x+1.7*i;
  float v=ridge(p,i);
  float h=.34+.09*i+.12*sin(x*5+i)-.045*cos(x*8)+.036*(v-.5);
  if(lake)h+=.40*(v-.45)-.055;
  if(sea)h=.49+.04*i+.14*cos(p.x*4+i*.3)+v*.08;
  C a=lerp(light,front,.24+.139*i);
  float z=p.y-h;
  a+=.084*exp(-max(0,z)*10)+.048*(v-.5);
  if(lake) a=lerp(a,IV,.77*aa(z-.115*(ridge(p*3,i+7)-.33))*(i<3));
  if(dune)a+=C(.17,.075,.028)*exp(-abs(z)*23);
  PAINT(a,aa(-z));

 }
 if(lake||sea){
  if(y>shore){
   float w=N(V(p.x*24,y*490+T*1.3));
   c=lerp(c,sea?ink(0x26788b):ink(0x32778a),.38+1.2*(y-shore))+.09*(w-.5);
   c+=SUN*smoothstep(.53,.86,w)*glow(V(p.x-sun.x,0),.073+.26*(y-shore));
  }
  if(sea){
   V q=V(p.x-.42,y-.625);
   PAINT(front,aa(.68-y-.11*exp(-abs(q.x)*6)+.07*(ridge(p,7)-.5)));
   PAINT(IV,box(q+V(0,.137),.046+q.y*.085,.124));
   PAINT(ink(0xc24d42),box(q+V(0,.163),.046+q.y*.085,.031));
   PAINT(front,box(q+V(0,.269),.047,.008)+box(q+V(0,.298),.032,.027)+aa(abs(q.x)+abs(q.y+.317)-.045)*step(q.y,-.317));
   PAINT(SUN,box(q+V(0,.298),.022,.018));
   c+=SUN*glow(q+V(0,.298),.04)*(.5+.48*sin(T*.9));
  }
 }
 if(air){
  [unroll]for(int j=0;j<3;j++){
   V q=(p-V(.17+.235*j+.04*sin(T*.11+j),.25+.13*j+.027*cos(T*.33+j)))/(1-.27*j);
   float r=max(.026,.099-.5*max(q.y,0));
   PAINT(DARK,box(q-V(0,.173),.016,.012)+stroke(V(abs(q.x),q.y),V(.033,.1),V(.011,.17),.0015));
   C silk=lerp(ink(0xb04463),IV,step(0,cos(10*asin(clamp(q.x/r,-1,1)))));
   PAINT(silk*(.87-q.x*1.55),oval(q,r,q.y>0?.132:.1));
  }
 }
 if(!air) PAINT(front,birds(V(p.x,y))*.82);
 if(dune){
  float sand=mist(V(p.x*5-T*.5,y*77+T*.18));
  c+=SUN*.18*smoothstep(.42,.9,sand)*smoothstep(.45,.8,y);
  c+=SUN*.62*flecks(V(p.x-T*.135,y*4),14,T)*smoothstep(.49,.89,y);
 }
 if(sea){
  V lightRay=V(p.x-.42,y-.327);
  float scan=.54+.42*sin(T*.68);
  float width=.003+.064*abs(lightRay.x);
  c+=SUN*.22*exp(-pow(abs(lightRay.y+.09*lightRay.x)/width,2))*smoothstep(0,.11,-lightRay.x)*smoothstep(scan+.06,scan-.06,-lightRay.x);
 }
 if(air)c+=SUN*flecks(p,9,T)*.5;
 return c;
}


// Botanical studies. Each plant bends around its root.
C bloom(C c,V q,float petals,C base,float seed){
 float a=atan2(q.y,q.x+.00001)+seed;
 float r=length(q),l=.87+.12*cos(petals*a)+.018*sin(29*a);
 float veins=pow(abs(sin(21*a+r*2)),10);
 C petal=lerp(base*.55,base,smoothstep(.13,.86,r))+.09*cos(a*petals)-.045*veins+.08*q.y;
 PAINT(petal,smoothstep(.03,0,r-l));
 PAINT(ink(0x572e37),smoothstep(.285,.25,r));
 PAINT(SUN,smoothstep(.202,.173,r)+.86*smoothstep(.03,0,abs(r-.245)) *step(.18,sin(17*a)));
 return c;
}
C garden(V p,int id){
 bool water=id==8;
 C top=ink(id==6?0xffdfc2:water?0x0d2741:0x8dc5bc);
 C bot=ink(id==6?0xb8c494:water?0x1a6266:0xfff0c5);
 C c=lerp(top,bot,p.y)+.085*(mist(p*5+.05*T)-.5);
 c+=glow(p-V(.25,.42),.35)*C(.17,.13,.09);
 if(water){
  c+=.065*(N(p*V(28,190)+V(0,T*.55))-.5);
  [unroll]for(int j=0;j<8;j++){
   V q=p-V(.32+.51*sin(3.5*j),.63+.22*sin(j*7.1)+.009*sin(T*.56+j));q.y*=3;
   float r=.19-j*.014;
   PAINT(SUN,.31*aa(abs(length(q)-r*(1.25+.06*sin(T+j)))-.002));
   PAINT(lerp(ink(0x154345),ink(0x63ab8f),.5+.5*sin(j*13))+.028*cos(23*atan2(q.y,q.x+.0001)),circle(q,r)*step(.23,abs(atan2(q.y,q.x+.0001)-2)));
  }
  [unroll]for(int k=0;k<3;k++){
   V u=(p-V(.32-.42*k,.61+.105*k+.009*sin(T*.56+k)))/(1-.26*k);
   c+=glow(u,.15)*C(.25,.11,.09);
   [unroll]for(int a=0;a<11;a++){
    V q=turn(u,(a-5)*.29+.025*sin(T*.5));
    PAINT(lerp(ink(0xd54f85),IV,saturate(-q.y*5.9))+.055*sin(a*8),aa(abs(q.x)+1.85*q.y*(q.y+.185-.012*abs(a-5))));
   }
  }
 }else{
  [unroll]for(int layer=0;layer<4;layer++){
   float spacing=.244+layer*.043;
   float x=p.x/spacing+layer*1.72;
   float seed=rnd(V(floor(x),layer+21));
   float h=.15+.44*seed+.08*layer;
   if(id==9)h=.34+.36*seed+.18*sin(floor(x)*1.4);
   V q=V((frac(x)-.5)*spacing,p.y-h);
   float bend=(.024*sin(T*.65+seed*6+layer)+.052*(seed-.5))*saturate((1-h-q.y)/(1-h));
   q.x+=bend+.014*sin(q.y*8+seed*23);
   C green=lerp(ink(0x255c4d),bot,.13+.14*(3-layer));
   C old=c;
   PAINT(green,aa(abs(q.x)-.002)*step(0,q.y));
   {
    PAINT(green,oval(turn(V(abs(q.x)-.035,q.y-.17-.09*seed),-.74),.021,.062));
    float size=(id==9?.036+.011*layer:.041+.009*layer)*(.67+.62*seed);
    c=bloom(c,q/size,id==6?5:12,id==6?lerp(ink(0xe34546),ink(0xff9675),seed):IV,seed*9);
   }
   c=lerp(old,c,.28+.24*layer);
  }
 }
 c+=IV*flecks(p-V(.012*T,.02*T),6,T)*.63;
 return c;
}

C night(V p,int id){
 bool orbit=id==16,cradle=id==17,whale=id==18,eclipse=id==19;
 C a=ink(orbit?0x241640:cradle?0x4f447e:whale?0x061933:eclipse?0x141219:0x0a103d);
 C b=ink(orbit?0xc07396:cradle?0xffbda9:whale?0x24778c:eclipse?0x5b363b:0x9c70b7);
 float f=mist(turn(p,-.63)*V(2,7)+V(T*.018,0));
 C c=lerp(a,b,saturate(.68*p.y+f*.57-.21));
 c+=C(.27,.19,.29)*smoothstep(.5,.94,f)*glow(V(0,p.y+.5*p.x-.47),.26);
 c+=IV*(flecks(p,17,T*.65)+.73*flecks(p,36,T*.38)+.46*flecks(p,71,T*.22));
 if(orbit){
  V q=turn(p-V(.19,.47+.011*sin(T*.24)),.34);
  float d=length(q),r=length(q*V(1,4.8));
  float z=sqrt(saturate(1-dot(q,q)/.061));
  C gas=lerp(ink(0x472756),ink(0xffdaad),.5-.41*q.x/.247-.36*q.y/.247+.16*z);
  gas+=.16*(mist(V(q.x*5+T*.07,q.y*49+z*1.3))-.44);
  c+=ink(0xce7791)*glow(q,.28)*.49;
  PAINT(gas,aa(d-.247));
  PAINT(IV,.45*aa(abs(d-.247)-.001));
  float bands=aa(abs(r-.426)-.066)+aa(abs(r-.525)-.005)+aa(abs(r-.343)-.003);
  PAINT(lerp(ink(0xe6809c),IV,.6+.31*sin(r*305)),bands*(q.y>0||d>.247)*(.64+.15*sin(92*r)));
  V m=q-V(.435,.095*sin(T*.21));
  PAINT(IV,circle(m,.034));
 }
 if(cradle){
  V q=p-V(.23,.32);
  c+=SUN*.48*glow(q,.23);
  PAINT(IV,circle(q,.163)*(1-circle(q-V(.073,-.043),.151)));
  [unroll]for(int i=0;i<4;i++){
   float x=p.x+.021*T*(.45+i*.19)+i*27;
   float y=p.y-.59-.112*i-.09*sin(4*x)-.052*sin(x*10);
   float cap=sqrt(saturate(1-pow(abs(frac(x*5)-.5)*2,2)));
   float v=y+.05*cap+.1*(mist(V(x*6,p.y*9))-.5);
   PAINT(lerp(ink(0x8e71ad),ink(0xffdbd3),saturate(.89-v*2.5-.14*i))+.12*exp(-abs(v)*80),aa(-v));
  }
 }
 if(whale){
  V q=turn(p-V(.095,.495+.035*sin(T*.41)),-.21);
  float x=saturate((q.x+.43)/.84);
  q.y-=.075*sin(x*5+T*.56)*(1-x);
  float w=.016+.178*sqrt(saturate(1-pow(abs(x-.66)/.34,2)))+.074*x*(1-x);
  w=max(w,.17*smoothstep(0,.63,x)*(1-smoothstep(.7,1,x)));
  float body=aa(abs(q.y)-w)*step(-.42,q.x)*step(q.x,.41);
  V fin=V(q.x+.418,abs(q.y));
  float tail=aa(abs(fin.x+.43*fin.y)-.028-.013*sin(fin.y*31)+.025*smoothstep(.09,.15,fin.y))*step(fin.y,.15);
  C skin=lerp(ink(0x122448),ink(0x60ccce),saturate(.45-q.y*3.7))+.08*f;
  if(q.y>.46*w)skin=lerp(ink(0xb8e4d7),IV,.28+.19*cos(130*q.x+28*q.y));
  PAINT(skin,max(body,tail));
  PAINT(ink(0x0c293e),stroke(q,V(.27,.064),V(.397,.05),.002)*body);
  PAINT(ink(0x1c4361),oval(turn(q-V(.028,.144),-.65),.137,.042));
  PAINT(DARK,circle(q-V(.275,.012),.009));
  c+=IV*flecks(p,10,T);
  c+=IV*glow(q-V(.271,.009),.003);
  [unroll]for(int j=0;j<6;j++){
   V u=p-V(.34+.041*sin(j*34+T*.68),.31-.33*frac(j*.17+T*.067));
   c+=.42*aa(abs(length(u)-.004-.002*j)-.0009);
  }
 }
 if(eclipse){
  V q=p-V(0,.47);
  float r=length(q),theta=atan2(q.y,q.x+.00001);
  float halo=.021+.064*mist(V(cos(theta),sin(theta))*5+T*.065);
  c+=SUN*(exp(-abs(r-.233)/halo)+.22*glow(q,.38));
  PAINT(a+.047*glow(q-V(-.12,-.21),.19),circle(q,.231));
  PAINT(SUN,aa(abs(r-.31)-.0009)+aa(abs(r-.37)-.0007));
  V m=q-.31*V(cos(T*.11),sin(T*.11));
  c+=SUN*glow(m,.025);PAINT(IV,circle(m,.012));
 }
 if(id==20){
  [unroll]for(int k=0;k<3;k++){
   float h=frac(T*.124+.34*k);
   V q=turn(p-V(.75-.51*k-.84*h,.11+.42*h),.46365);
   c+=IV*exp(-abs(q.y)*750)*saturate(1-q.x*3)*step(0,q.x)*sin(h*3.14159);
   c+=IV*glow(q,.009)*sin(h*3.14159);
   float height=.63+.12*k+.13*sin(p.x*4+k*7)+.19*(ridge(p,k)-.5);
   PAINT(lerp(ink(0x594b81),a,.48*k),step(height,p.y));
  }
 }
 return c;
}

C studio(V p,int id){
 V q=p-V(.14,.5);
 float t=T*.17;
 float g=mist(q*3+V(.17*t,0));
 C c=lerp(ink(0xf3d9d3),ink(0xfdf4df),g);
 if(id==21){
  q=turn(p-V(.27,.51),t*.17);
  float r=length(q),theta=atan2(q.y,q.x+.00001);
  c=lerp(ink(0xc3d7dc),IV,.66+.34*cos(r*6));
  [unroll]for(int i=0;i<5;i++){
   float n=6+6*i;
   float a=theta*n+i*2;
   float d=r-.107*i-.039-.034*cos(a);
   PAINT(lerp(ink(0x133e81),ink(0x6f9fb5),g),aa(abs(d)-.004)+aa(abs(d+.014)-.0017));
   V z=V(d-.038,sin(a)*.068);
   PAINT(ink(0x27558a),oval(z,.019,.01));
   PAINT(ink(0xbd8544),aa(abs(r-.104*i-.009)-.0015));
  }
 }
 if(id==22||id==24){
  bool jade=id==24;
  V a=turn(q,jade?.76:-.54);
  float v=a.y+.17*sin(a.x*4+t*.46)+.093*sin(a.x*7-a.y*3+t*.38);
  if(jade)v+=.33*g+.06*mist(q*9+t*.08);
  float r=sin(v*9+.43*sin(v*16));
  c=lerp(ink(jade?0x052b32:0x993f62),ink(jade?0x439683:0xf9c3b5),.48+.47*r);
  c=lerp(c,ink(jade?0x103b37:0xfbe0d3),.44+.35*cos(v*15+g*3));
  c+=(jade?.068:.034)*cos(v*204)+.027*sin(v*419);
  c+=pow(saturate(cos(v*22+g)),11)*C(.145,.11,.084);
  PAINT(jade?SUN:IV,aa(abs(frac(v*2.8)-.5)-.004)*.84);
 }
 if(id==23){
  c=lerp(ink(0x82b6c7),ink(0xfce8dc),saturate(.5*g+p.y*.67));
  [unroll]for(int i=0;i<10;i++){
   float size=.043+.013*i;
   V a=(p-V(.71*sin(4.1*i),.5+.345*cos(i*7.58)+.04*sin(t+i)))/size;
   float l=length(a);
   float z=sqrt(saturate(1-dot(a,a)));
   C glass=lerp(ink(0x807eae),ink(0xffefd9),.55-.44*a.y);
   glass+=.15*cos(7*z+C(1,2,1)+C(1,4,6)+t+a.x);
   glass+=.49*glow(a+V(.32,.52),.21)+.29*pow(saturate(l),8);
   c-=.18*glow(a-V(.23,.46),.87);
   PAINT(glass,aa((l-1)*size));
  }
 }
 if(id==25){
  c=lerp(ink(0xf6baa1),ink(0xfff2d9),saturate(g+.36*p.y));
  [unroll]for(int i=0;i<7;i++){
   float j=i;
   V a=p-V(.49*sin(3.69*j)+.067*cos(t+j),.49+.33*sin(7.05*j)+.048*sin(t*2+j));
   a=turn(a,.61*sin(t+j*5)-.28)/(.55+.083*j);
   float flap=.79+.2*sin(T*1.23+j);
   V u=V(abs(a.x)/flap,a.y);
   V upper=turn(u-V(.084,-.058),.68),lower=turn(u-V(.061,.049),-.87);
   float r=min(length(upper/V(.112,.051)),length(lower/V(.069,.042)));
   C wing=lerp(ink(0x7f3556),ink(0xf99265),saturate(1.26-r*.75+u.y));
   wing+=.061*sin(37*atan2(u.y,u.x+.001));
   PAINT(wing,aa((r-1)*.05));
   PAINT(IV,aa(abs(r-.81)*.046-.0014)+circle(upper-V(.056,0),.013));
   PAINT(DARK,oval(a,.008,.063)+stroke(u,V(0,-.05),V(.025,-.093),.0013));
  }
  c+=SUN*flecks(p,8,T);
 }
 return c;
}

// Blue Roofs, layered island architecture.
C blueRoofs(V p){
 C c=printSky(p,ink(0x4594c9),ink(0xfff6dc),V(-.3,.27),.082);
 [unroll]for(int i=0;i<3;i++){
  float x=p.x/(.092+.045*i)+.28*i;
  float k=rnd(V(floor(x),i+5));
  float w=frac(x)-.5;
  float y=p.y-(.34+.16*i+.19*k)+.1*sin(floor(x)*.57);
  C house=lerp(ink(0x73adce),IV,.28+.32*i-.27*k);
  float roof=sqrt(saturate(.25-w*w))*.16;
  PAINT(ink(0x245ca4),step(-roof,y));
  PAINT(house*(1-.13*step(.31,w)),step(0,y));
  V a=V(frac((w+.5)*3)-.5,frac(y*14)-.5);
  PAINT(ink(0x235580),box(a,.209,.26)*step(0,y));
  PAINT(house,.65*box(a,.02,.26)*step(0,y));
 }
 // A passing flock and its trailing pair move at different depths.
 PAINT(DARK,birds(p)+.54*birds(V(-p.x*1.6+.7,p.y*1.6+.15)));

 return c;
}

// Moving foreground and light effects over the eight painted plates.
// Positions are in original artwork coordinates, independent of desktop crop.
Texture2D<float4> plate : register(t1);
C samplePlate(V uv,V size){
 V xy=clamp(uv*size-.5,0,size-1.001);
 int2 a=int2(xy); V f=frac(xy);
 return lerp(lerp(plate.Load(int3(a,0)).rgb,plate.Load(int3(a+int2(1,0),0)).rgb,f.x),
             lerp(plate.Load(int3(a+int2(0,1),0)).rgb,plate.Load(int3(a+1,0)).rgb,f.x),f.y);
}
float petals(V p,float t){
 V grid=p*V(4,3);float id=floor(grid.x);
 grid.y-=t*(.15+.13*rnd(V(id,7)));
 float k=rnd(floor(grid));
 V q=frac(grid)-.5+.29*sin(V(t*.6,t*.15)+k*73);
 q=turn(q,t*1.14+k*37);
 return oval(q,.028+.017*sin(t+k*62),.017)*(.6+.39*cos(k*52+t));
}

// Wind varies along the branch. Weight is zero at each attachment point.
float breeze(float x,float t){
 return .62*sin(t*1.42+x*7)+.25*sin(t*2.17+x*13)+.13*sin(.71*t-x*5);
}
float pendulum(V uv,V tip,float span,float len){
 V d=(uv-tip)/V(span,len);
 return smoothstep(1,0,abs(d.x))*smoothstep(-1,-.03,d.y)*smoothstep(.18,.025,d.y);
}
float wave(V uv){
 return .55*sin(uv.y*191+T*1.64+3*sin(uv.x*12+T*.43))
       +.29*sin(uv.y*310-T*2.15+uv.x*24)+.16*sin(uv.y*565+T*3.41);
}
V articulated(V u,int i){
 V a=u;
 float wind=breeze(u.x,T);
 if(i==3){
  // Spring-loaded branch ends, anchored at the trunk. The roof and ridge remain still.
  float limb=smoothstep(.85,.45,u.x)*smoothstep(.304,.21,u.y)*smoothstep(.44,.51,u.x);
  a.y+=.009*limb*wind;
  a.x+=.005*limb*breeze(u.y,T*.89);
  float field=smoothstep(.84,1,u.y)*smoothstep(.83,.67,u.x);
  a.x+=.0035*field*breeze(u.x*3,T);
 }
 if(i==5){
  float limb=smoothstep(.40,.22,u.y)*smoothstep(.99,.64,u.x)*smoothstep(0,.18,u.x);
  a.y+=.013*limb*wind;
  a.x+=.007*limb*breeze(u.x*2,T);
  float blades=smoothstep(.735,.91,u.y)*smoothstep(.80,.61,u.x);
  a.x+=.012*blades*breeze(u.x*1.6,T)*(1.25-.9*smoothstep(.88,1,u.y));
 }
 if(i==7){
  // Follow individual racemes down from the arbor, with a delayed swing on the long ones.
  float sway=pendulum(u,V(.295,.203),.047,.215)+pendulum(u,V(.407,.449),.054,.216)
    +pendulum(u,V(.545,.531),.076,.413)+pendulum(u,V(.624,.455),.045,.32)
    +pendulum(u,V(.734,.494),.041,.175)+pendulum(u,V(.797,.351),.052,.38)
    +pendulum(u,V(.835,.543),.032,.183)+pendulum(u,V(.667,.312),.041,.34);
  a.x+=.017*sway*breeze(u.x,T-.48*u.y);
  a.y+=.0018*sway*wind;
  float pool=smoothstep(.80,.85,u.y)*smoothstep(.77,.65,u.x);
  a.y+=.003*pool*wave(u);
 }
 if(i==10){
  // Seed heads trail the lower stem. Protect the outer rim of the sun.
  float tip=smoothstep(.99,.14,u.y)*smoothstep(.28,.49,u.x);
  float rim=abs(length((u-V(.777,.252))*V(1.777,1))-.244);
  float weight=lerp(.29,1.,smoothstep(.0,.115,rim));
  a.x+=.026*tip*weight*breeze(.35,T-u.y*.6);
  a.y-=.009*tip*weight*breeze(.35,T-u.y*.6);
  a.x+=.011*glow((u-V(.6,.605))*V(1,1.2),.174)*breeze(.73,T);
 }
 if(i==11){
  // Rib cage and ear have separate rhythms. The paw, muzzle and sill stay fixed.
  float breath=.5-.5*cos(1.93*T+.12*sin(T*1.93));
  float ribs=glow((u-V(.904,.642))*V(1.28,1),.094)*smoothstep(.787,.867,u.x)*smoothstep(.52,.59,u.y)*smoothstep(.786,.711,u.y);
  a.y+=.010*breath*ribs;
  a.x-=.003*breath*ribs;
  float twitch=exp(-pow(abs(frac(T*.121)-.5)*28,2))*sin(T*24);
  a.x+=.004*twitch*glow(u-V(.825,.612),.022);
  a.x+=.0026*glow(u-V(.823,.484),.022)*sin(7*T+sin(3*T));
 }
 if(i==12){
  float bouquet=glow((u-V(.64,.51))*V(1.36,1),.082)*smoothstep(.61,.54,u.y);
  a.x+=.009*bouquet*wind;
  a.y+=.004*smoothstep(.24,.08,u.y)*wind;
 }
 if(i==13||i==15){
  float shore=i==13?.745+.05*smoothstep(.56,.69,u.x):.819+.093*smoothstep(.6,.66,u.x);
  float water=smoothstep(shore,shore+.047,u.y);
  if(i==15)water*=smoothstep(.89,.72,u.x);
  a.x+=water*(.004*wave(u)+.002*sin(89*u.y+T));
  a.y+=water*.004*wave(u+V(.02,.09));
  if(i==13){
   float hull=smoothstep(.63,.69,u.x)*smoothstep(.916,.88,u.x)*smoothstep(.55,.62,u.y)*smoothstep(.804,.76,u.y);
   a.y+=hull*(.004*sin(T*1.39)+.026*(u.x-.78)*sin(T*1.93));
  }
 }
 return a;
}
// A shallow elliptical wave dissipates after a petal reaches the pond.
float rings(V p,float t){
 float r=length(p*V(1,3.6));
 float crest=aa(abs(r-.108*t)-.0015)+.53*aa(abs(r-.078*t)-.001);
 return crest*sin(t*3.14159);
}
float curl(V q,float phase){
 float y=-q.y;
 float x=q.x+.013*sin(y*44-T*2+phase)*smoothstep(0,.105,y)+.043*y;
 float w=.004+.038*max(0,y);
 return exp(-x*x/(w*w))*smoothstep(.0,.038,y)*smoothstep(.24,.082,y)*(.6+.4*sin(43*y-T*2.1+phase));
}

C illuminated(V px,int i){
 uint w,h;plate.GetDimensions(w,h);
 V size=V(w,h);
 V extent=res/size;extent/=max(extent.x,extent.y);
 V uv=(px/res-.5)*extent+V(.5,.5);
 // Keep the focus on the right on narrower monitors.
 uv.x+=.26*(1-extent.x);
 V p=(uv-.5)*V(size.x/size.y,1)+V(0,.5);
 C c=samplePlate(articulated(uv,i),size);
 if(i==3||i==7){
  float haze=mist(p*V(3,13)+V(T*.115,0));
  if(i==7){
   c+=IV*.31*(rings(p-V(-.33,.879),frac(.348*T)) + rings(p-V(.047,.948),frac(.324*T+.52)));
  }
  if(i==3) PAINT(ink(0x4a6659),birds(p)*.81);
  PAINT(IV,.24*haze*glow(V(0,p.y-.49),.17));
  PAINT(i==3?IV:ink(0xedceff),petals(p,T)+.58*petals(p*1.61+6,T*1.23));
  c+=.085*SUN*glow(uv-V(.87,.49),.056)*(.5+.5*sin(T*.92))*(i==3);
 }
 if(i==5||i==10){
  float shimmer=mist(p*V(4,8)-V(.08*T,.014*T));
  c*=.93+.14*shimmer;
  c+=IV*(.71*flecks(p-V(.018*T,-.028*T),7,T)+.33*flecks(p*1.3,9,T*.7));
  if(i==5)PAINT(ink(0x344951),.67*birds(p));
  else c+=SUN*.083*glow(uv-V(.72,.3),.26)*(.5+.5*sin(.53*T));
 }
 if(i==11){
  float glass=1-smoothstep(.665,.695,uv.y);
  glass*=1-smoothstep(.665,.68,uv.x);
  glass*=1-smoothstep(.52,.67,uv.x)*smoothstep(.37,.57,uv.y);
  [unroll]for(int k=0;k<2;k++){
   V a=uv*V(110+57*k,5+3*k);
   float t=rnd(V(floor(a.x),9+k));
   a.y-=T*(.25+.94*t)+.17*sin(T*2+20*t);
   V q=frac(a)-.5;
   c+=glass*step(.55,rnd(floor(a)))*(.21*oval(q,.078,.037)+.064*oval(q+V(0,.127),.051,.149));
  }
  // Longer rivulets gather speed below the rain trails.
  V cell=uv*V(39,2.1);
  float salt=rnd(V(floor(cell.x),8));
  cell.y-=T*(.13+salt*.22)+.046*sin(T*3+salt*70);
  V bead=frac(cell)-.5;
  bead.x+=.17*sin(salt*73+uv.y*7);
  float drop=oval(bead,.066,.0055);
  float trail=oval(bead+V(0,.065),.031,.068);
  c+=glass*(.09*trail+.31*drop)*step(.45,salt);
  float flame=.5+.32*sin(T*4.1)+.18*sin(T*7.8);
  V q=(uv-V(.823,.493))*V(1.78,1);
  c+=SUN*flame*(.24*glow(q,.106)+.46*glow(q,.026));
 }
 if(i==12){
  V q=uv-V(.775,.62);
  [unroll]for(int j=0;j<3;j++){
   float t=frac(.35*T+.333*j);
   V drift=V(q.x+.012*sin(T*1.4+t*7+j)+.019*t,q.y+.176*t);
   c+=IV*.26*sin(t*3.14159)*glow(drift*V(1.85,1),.021+.021*t);
  }
  c+=.3*IV*(curl(q,0)+.67*curl(q+V(.017,0),1.95));
  PAINT(ink(0xffd9c8),petals(p,T)*smoothstep(.75,.4,uv.x));
 }
 if(i==13||i==15){
  float shore=i==13?.741+.06*smoothstep(.56,.7,uv.x):.819+.093*smoothstep(.6,.66,uv.x);
  float water=smoothstep(shore,shore+.048,uv.y);
  float glint=N(p*V(38,440)+V(.09*T,1.6*T));
  c+=water*(glint-.5)*(.11+.4*c.r)*SUN;
  c+=water*SUN*.23*smoothstep(.71,.89,glint)*c.r;
  if(i==13){
   c+=SUN*(.1+.045*sin(T*1.77))*(glow(uv-V(.335,.4),.035)+glow(uv-V(.933,.414),.05));
  }else{
   c+=IV*.54*flecks(p,16,T*.53)*smoothstep(.6,.38,uv.y);
   [unroll]for(int j=0;j<8;j++){
    float t=frac((.035+.002*j)*T+j*.127);
    V pos=V(.12+.31*rnd(V(7,j))+.21*t+.044*sin(T*.45+j),.68-.80*t);
    V z=turn((uv-pos)*V(1.777,1),.095*sin(j+T*.73))/(.51+.57*t);
    float fade=smoothstep(0,.16,t);
    c+=fade*C(.58,.19,.02)*glow(z,.033);
    PAINT(lerp(ink(0xa3350a),IV,saturate(.43+z.y*34)),fade*box(z,.011-z.y*.12,.015));
    PAINT(ink(0x692617),fade*oval(z-V(0,.014),.009,.0025));
    c+=IV*glow(z-V(0,.011),.004)*fade*(.81+.19*sin(T*7+j));
   }
  }
 }
 return c;
}

// Entrypoints
float4 art(V px,int i){
 V p=(px-.5*res)/res.y+V(0,.5);
 C c=hills(p,i);
 if(i>=6)c=garden(p,i);
 if(i==14)c=blueRoofs(p);
 if(i>=16)c=night(p,i);
 if(i>=21)c=studio(p,i);
 float grain=rnd(floor(px))-.5;
 c+=.031*grain+.018*(N(p*170)-.5)-.07*dot(p-V(0,.5),p-V(0,.5));
 return float4(saturate(c),1);
}
float4 petal0(float4 pos:SV_Position):SV_Target {return art(pos.xy,0);}
float4 petal1(float4 pos:SV_Position):SV_Target {return art(pos.xy,1);}
float4 petal2(float4 pos:SV_Position):SV_Target {return art(pos.xy,2);}
float4 petal3(float4 pos:SV_Position):SV_Target {return float4(illuminated(pos.xy,3),1);}
float4 petal4(float4 pos:SV_Position):SV_Target {return art(pos.xy,4);}
float4 petal5(float4 pos:SV_Position):SV_Target {return float4(illuminated(pos.xy,5),1);}
float4 petal6(float4 pos:SV_Position):SV_Target {return art(pos.xy,6);}
float4 petal7(float4 pos:SV_Position):SV_Target {return float4(illuminated(pos.xy,7),1);}
float4 petal8(float4 pos:SV_Position):SV_Target {return art(pos.xy,8);}
float4 petal9(float4 pos:SV_Position):SV_Target {return art(pos.xy,9);}
float4 petal10(float4 pos:SV_Position):SV_Target {return float4(illuminated(pos.xy,10),1);}
float4 petal11(float4 pos:SV_Position):SV_Target {return float4(illuminated(pos.xy,11),1);}
float4 petal12(float4 pos:SV_Position):SV_Target {return float4(illuminated(pos.xy,12),1);}
float4 petal13(float4 pos:SV_Position):SV_Target {return float4(illuminated(pos.xy,13),1);}
float4 petal14(float4 pos:SV_Position):SV_Target {return art(pos.xy,14);}
float4 petal15(float4 pos:SV_Position):SV_Target {return float4(illuminated(pos.xy,15),1);}
float4 petal16(float4 pos:SV_Position):SV_Target {return art(pos.xy,16);}
float4 petal17(float4 pos:SV_Position):SV_Target {return art(pos.xy,17);}
float4 petal18(float4 pos:SV_Position):SV_Target {return art(pos.xy,18);}
float4 petal19(float4 pos:SV_Position):SV_Target {return art(pos.xy,19);}
float4 petal20(float4 pos:SV_Position):SV_Target {return art(pos.xy,20);}
float4 petal21(float4 pos:SV_Position):SV_Target {return art(pos.xy,21);}
float4 petal22(float4 pos:SV_Position):SV_Target {return art(pos.xy,22);}
float4 petal23(float4 pos:SV_Position):SV_Target {return art(pos.xy,23);}
float4 petal24(float4 pos:SV_Position):SV_Target {return art(pos.xy,24);}
float4 petal25(float4 pos:SV_Position):SV_Target {return art(pos.xy,25);}
