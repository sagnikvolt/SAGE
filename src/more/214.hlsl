// name: Zodiac Sky
// shelves: Space, Adventure
// day: Night
// effort: 145
// colours: 0d1838 f8efdb d8ac62 5f7fc0
// night: yes
// dial: 0
// clock: 0.170 0.190
// widgets: 0.145
// stamp: 23
#define FOCUS .66
static const float DOWN=612;
/// Stars of the signs, in the painting: the lion's five, the ram's two, the five of the fishes
static const V STAR[12]={V(1328,293),V(1399,396),V(1280,431),V(1141,492),V(1045,538),V(948,202),V(834,234),V(789,480),V(705,486),V(658,514),V(808,694),V(907,723)};
/// Light of the stars from `from` to `to`; they breathe one after the other
float shine(V q,int from,int to){
 float s=0;
 for(int i=from;i<to;i++){V d=(q-STAR[i])/936;[branch]if(dot(d,d)<.012){float b=.5+.5*sin(T*.95-i*.75);s+=(.35+.65*b*b)*(glow(d,.0105)+.22*glow(d,.040)+.8*b*(glow(d*V(1,9),.024)+glow(d*V(9,1),.024)));}}
 return s;
}
static const C STARLIGHT=C(1,.80,.42)*.55;
/// Gold lines catch a passing light
C gild(C f,V p){float g=smoothstep(.02,.22,f.r-f.b*.82);return f*(1+g*(.55*smoothstep(.35,.80,N(V((p.x*.7+p.y*.6)*4.2-T*.28,2)))-.10));}
/// The ram walks over the sky from edge to edge and does not hurry. Each hoof wakes a little star dust.
void ram(V q,V p,inout C c){
 float way=frac(T/64.+.42),walk=way*64*TAU*.62;V at=V(lerp(-330,1230,way),64+22*sin(way*11)+2.2*sin(walk*2)),d=q-at;
 [branch]if(d.x<-10||d.y<-10||d.x>330||d.y>310)return;
 // The legs: each swings from the hip, the lower part bends as it comes forward
 float low=smoothstep(172,292,d.y),leg=d.x<62?0.:d.x<150?3.3:d.x<232?1.7:5.0,s=sin(walk+leg),k=max(cos(walk+leg),0);
 V m=d;m.x-=low*24*s;m.y+=low*13*k*smoothstep(172,250,d.y);
 float head=smoothstep(150,60,length(d-V(250,55)));m+=head*V(1.5*sin(walk*2+1),3*sin(walk*2+.6));
 m.y+=3*sin(d.x*.03-walk*2)*smoothstep(172,60,d.y)*(1-head);
 float4 f=part(m,V(716,936),V(314,300),DOWN);
 // It goes behind the mane, not through it
 float edge=1062+max(0,265-q.y)*.85,free=smoothstep(edge+34,edge-14,q.x);
 c=lerp(c,gild(f.rgb,p),f.a*free);
 c+=STARLIGHT*free*shine(q-at+V(722,78),5,7);
 V h=d-V(d.x<150?60+20*s:245+20*s,293);c+=C(1,.84,.5)*.5*free*pow(saturate(-cos(walk+leg)),6)*glow(h/936*V(.7,2),.012);
}
/// The lion: wind goes through the mane, it breathes and looks ahead
void lion(V q,V p,inout C c){
 V d=q-V(884,64);[branch]if(d.x<-20||d.y<-20||d.x>730||d.y>630)return;
 d.y+=4*sin(T*.62);V m=d;
 float face=smoothstep(180,90,length((d-V(610,150))*V(1,.9))),back=smoothstep(560,200,d.x+.35*(d.y-300)),mane=(1-face)*smoothstep(150,260,d.x)*smoothstep(620,520,d.y);
 float w=d.x*.026+d.y*.010+T*1.9;
 m+=mane*(.45+.9*back)*V(4*sin(d.y*.024-T*1.5+d.x*.01),10*sin(w)+4*sin(w*1.9+1.3));
 m.x+=mane*back*6*sin(T*.8+d.y*.012);
 m.y+=(1-mane)*(1-face)*2.5*sin(T*1.1+d.x*.01);
 m+=face*V(1.5*sin(T*.5),2.5*sin(T*.62+.8));
 float4 f=part(m,V(0,936),V(712,612),DOWN);c=lerp(c,gild(f.rgb,p),f.a);
 c+=STARLIGHT*shine(d+V(884,64),0,5);
}
/// The two fishes swim round each other without end
void fishes(V q,V p,inout C c){
 V mid=V(752,606),d=q-mid;[branch]if(dot(d,d)>97000)return;
 d=turn(d,T*.17);float r=length(d),turn_=atan2(d.y,d.x);
 // A wave runs from head to tail along the ring they swim in
 float s=sin(turn_*2+T*2.1),s2=sin(turn_*5+T*3.4);V o=d/max(r,1);
 V m=d+o*(9*s+3.5*s2)*smoothstep(40,150,r)+V(-o.y,o.x)*4*sin(turn_*3+T*2.6)*smoothstep(90,200,r);
 float4 f=part(m+mid-V(462,396),V(1034,936),V(586,440),DOWN);c=lerp(c,gild(f.rgb,p),f.a);
 c+=STARLIGHT*shine(m+mid,7,12);
}
V move(V u){
 V a=u*0;
 // Clouds roll slowly
 float cloud=smoothstep(.66,.84,u.y+.16*abs(u.x-.5)*step(u.x,.5));
 a+=cloud*.0200*V(N(u*V(5,7)+V(T*.055,0))-.5,.7*(N(u*V(5,7)+V(T*.055,9))-.5));
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 float dark=smoothstep(.20,.10,light(c))*smoothstep(.80,.55,u.y);
 c+=C(.86,.91,1)*.80*(stars(p*1.0+2)+.6*stars(p*1.9+8))*dark;
 // Rings of the sky turn: sparks run along them
 V o=(q0-V(1010,470))/936;float ring=exp(-abs(length(o*V(.98,1.0))-.545)*300)*smoothstep(.05,.0,abs(frac(atan2(o.y,o.x)/TAU*3+T*.03)-.5)-.0);c+=C(1,.82,.48)*.5*ring*smoothstep(.78,.6,u.y);
 fishes(q0,p,c);ram(q0,p,c);lion(q0,p,c);
 PAINT(ink(0x31518f),.30*smoothstep(.50,.80,mist(p*V(1.7,2.6)+V(T*.025,T*.008)))*smoothstep(.45,.95,u.y));
 c+=C(1,.82,.46)*.70*sparks(p+6,6.5)*smoothstep(.25,.45,u.x);
 return c;
}
