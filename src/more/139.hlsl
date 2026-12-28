// name: Carousel Night
// shelves: City lights, Adventure
// day: Night, Evening
// effort: 105
// colours: 1c1433 fff0dc ffb347 d9485c
// night: yes
// dial: 4
// clock: 0.180 0.160
// widgets: 0.165
// stamp: 10
#define FOCUS .68
static const float DOWN=240;
/// A horse of the carousel, `d` from its saddle, `face` 1 to the right, -1 to the left, between them seen from the front or the back
float4 horse(V d,float face,float up,int i){
 float side=face<0?-1.:1.,wide=max(abs(face),.40);
 V q=V(d.x*side/wide,d.y);q=turn(q,.05*up);
 // The mane and the tail blow
 float tail=smoothstep(-70,-125,q.x);q.y+=tail*4*sin(T*2.4+i);q.x+=tail*3*sin(T*1.9+i*2);
 float4 f=part(q+V(126,112),V(0,936),V(256,238),DOWN);
 // Each has a saddle of its own colour
 C k=f.rgb;float blue=smoothstep(.0,.10,k.b-k.r*.92);
 C other=i%4==1?k.bgr*C(1.5,.7,.8):i%4==2?k.rbg*C(1,1.15,.8):i%4==3?C(k.b*1.05,k.r*.8,k.b*1.1):k;
 f.rgb=lerp(k,other,blue)*lerp(.72,1,smoothstep(.1,.7,abs(face)));
 return f;
}
V move(V u){
 V a=u*0;
 // Balloons pull at their strings
 float up=saturate((.640-u.y)/.40);
 a+=smoothstep(.080,.035,abs(u.x-.443))*smoothstep(.0,.05,.690-u.y)*smoothstep(.20,.27,u.y)*up*V(.0150*wind(.4,T*.8),.0050*sin(T*.9+u.x*30));
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 // Eight horses go round; those at the back first
 [branch]if(q0.x>850&&q0.y>370&&q0.y<745){
  float column=smoothstep(1208,1214,q0.x)*smoothstep(1446,1440,q0.x);
  float go=T*.30;
  [loop]for(int j=0;j<8;j++){
   // From the back (cos -1) to the front, the two sides in turn
   float base=frac(go/TAU*8)*TAU/8;int n=(j+1)/2;float a=3.14159-base*0+((j&1)?1.:-1.)*n*TAU/8;a+=(base-TAU/16);
   int i=((int)round((a-go)/(TAU/8))%8+8)%8;
   float deep=cos(a),z=.76+.24*deep;V at=V(1332+392*sin(a),578+20*deep);
   float up=sin(T*1.7+i*2.4);V d=q0-at;
   [branch]if(abs(d.x)<150*z){
    float hide=deep<-.05?1-column:1,foot=696+30*deep;
    float shade=lerp(.50,1.06,smoothstep(-1,.8,deep));
    // Its shadow on the platform, its pole, then the horse
    c*=1-.45*hide*glow(V(d.x,(q0.y-foot+4)*6),80*z*max(abs(deep),.3))*step(655,q0.y);
    float pole=smoothstep(5*z,3.4*z,abs(d.x-4*z))*step(395+26*deep,q0.y)*step(q0.y,foot);
    C brass=lerp(ink(0x8a4f16),ink(0xffd27a),pow(saturate(1-abs(d.x-4*z+1.5)/(4.5*z)),1.5)*(.55+.45*sin((q0.y-26*up+d.x*1.4)*.42)));
    PAINT(brass*shade,pole*hide);
    float4 h=horse((d-V(0,17*up*z))/z,deep>0?min(1,deep*1.6):max(-1,deep*1.6),up,i);
    PAINT(h.rgb*shade+C(.10,.05,.01)*h.a*(.5+.5*sin(T*3.4+a*3)),h.a*hide);
   }
  }
 }
 V k=V(1.777,1);
 // Bulbs: light runs round the roof, the platform and the tents
 float lamp=smoothstep(.62,.88,c.r)*smoothstep(.16,.40,c.r-c.b)*smoothstep(.45,.65,light(c));
 float run=.5+.5*sin(u.x*95-T*3.4+u.y*12);
 float ride=smoothstep(.52,.54,u.x);
 c*=1+lamp*lerp(.22*sin(T*1.4+floor(u.x*60)*2.3),.62*run*run-.24,ride*smoothstep(.29,.31,u.y));
 C gold=C(1,.62,.22);
 c+=gold*(.10*glow((u-V(.77,.50))*V(1.3,1.6),.22)*(1+.10*sin(T*1.7))+.05*glow((u-V(.18,.64))*V(1,2.6),.16)*(1+.1*sin(T*.9)));
 // Its image on the wet stones
 float wet=smoothstep(.76,.84,u.y+.18*smoothstep(.54,.40,u.x));
 float warm=smoothstep(.10,.35,c.r-c.b);
 c*=1+wet*warm*.55*(N(V(p.x*26,p.y*24+T*1.1))-.5);
 c+=gold*.34*glints(u,.60)*wet*warm;
 c+=C(.88,.88,1)*.75*stars(p*1.05+2)*smoothstep(.45,.25,u.y)*smoothstep(.62,.50,u.x+.4*u.y)*(1-zone(u,V(.443,.38),V(.08,.16)));
 c+=C(1,.80,.45)*.75*sparks(p+6,6)*smoothstep(.25,.5,u.x);
 return c;
}
