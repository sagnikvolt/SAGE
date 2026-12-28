// name: Stained Rose
// shelves: Nature, Calm
// day: Morning, Evening
// effort: 87
// colours: 123f45 fffbe6 f2a0a4 f0b93a
// night: yes
// dial: 2
// clock: 0.180 0.190
// widgets: 0.165
// stamp: 17
#define FOCUS .64
static const float DOWN=260;
/// The hummingbird drinks at three flowers. `perch` is where the end of its beak is; between them it darts.
V perch(float t){
 float s=frac(t/27.);
 V a=V(1214,452),b=V(1262,178),c=V(508,588);
 V p=lerp(a,b,smoothstep(.30,.335,s));p=lerp(p,c,smoothstep(.55,.61,s));return lerp(p,a,smoothstep(.90,.955,s));
}
float4 bird(V q){
 V at=perch(T),go=at-perch(T-.12);
 // It drinks: in, back, in. While it drinks its body hangs nearly still.
 at+=V(-26*smoothstep(-.2,.5,sin(T*.9))-8*sin(T*2.3),5*sin(T*1.9)+3*sin(T*3.1));
 V d=q-at;
 [branch]if(d.x<-560||d.x>40||abs(d.y)>330)return 0;
 d=turn(d+V(237,0),-clamp(go.x*.0035,-.32,.32)-.035*sin(T*1.9));                  // about the shoulder
 float4 o=0;
 // The beat is faster than the eye: three moments of it lie on each other
 [unroll]for(int i=2;i>=0;i--){
  float a=.10+.62*sin(T*27-i*.42);
  float4 w=part(turn(d,a)*V(1,1+.12*sin(T*27-i*.42))+V(250,195),V(413,936),V(265,252),DOWN);
  w.a*=i==0?.62:.40;o=float4(lerp(o.rgb,w.rgb,w.a/max(w.a+o.a*(1-w.a),.001)),w.a+o.a*(1-w.a));
 }
 // The tail steers
 V e=d;float tail=smoothstep(20,-150,e.x)*smoothstep(20,120,e.y);e=turn(e,tail*(.10*sin(T*1.9+1)+clamp(go.x*.004,-.2,.2)));
 float4 b=part(e+V(160,75),V(0,936),V(405,260),DOWN);
 b.rgb=lerp(b.rgb,b.gbr*C(.6,1.1,1.2),.22*(.5+.5*sin(T*1.3+e.y*.05))*smoothstep(.05,.2,max(b.g,b.b)-b.r));  // feathers change colour
 return float4(lerp(o.rgb,b.rgb,b.a),max(o.a,b.a));
}
V move(V u){return 0;}
C life(V u,V p,C c){
 float4 hb=bird(u*V(1664,936));C glass=c;
 V k=V(1.777,1);
 float lead=smoothstep(.16,.32,max(c.r,max(c.g,c.b)));
 // The sun walks behind the glass
 float band=p.x*.80+p.y*.55-T*.045;
 float sun=.6*N(V(band*3.2,2))+.4*N(V(band*8+N(p*3),5));
 float grain=N(V(p.x*20+3*N(p*4),p.y*46+T*.10));
 c*=1+lead*(.24*(smoothstep(.20,.80,sun)-.55)+.18*(grain-.5));
 // Its disc glows through everything near
 V s=(u-V(.625,.440))*k;
 c+=C(1,.80,.36)*(.06*glow(s,.20)+.05*glow(s,.42))*(1+.35*sin(T*.5));
 // Rubies: red glass lights up from inside
 float red=smoothstep(.18,.40,c.r-max(c.g,c.b));
 c+=C(.95,.16,.10)*red*.15*pow(.5+.5*sin(T*.63+p.x*4+p.y*3),2);
 c+=C(1,.98,.86)*.95*gleam(p,70)*lead;
 // The light of the window goes on behind it
 c=lerp(c,hb.rgb*(.92+.10*sun),hb.a);
 return c;
}
