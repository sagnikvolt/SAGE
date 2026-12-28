// What the wallpapers in this folder share. build.rs puts a wallpaper's own file in place of the line with SCENE_HERE.
// u: 0 to 1 across the painting, y down. p: the same in heights of the painting, x from the middle.
cbuffer Frame : register(b0) { float2 res; float T; float pad; };
Texture2D<float4> plate : register(t1);
#define V float2
#define C float3
#define PAINT(col,alpha) c=lerp(c,(col),saturate(alpha))
static const float TAU=6.2831853;

C ink(uint n){return C(n>>16,(n>>8)&255,n&255)/255.;}
float rnd(V p){float3 q=frac(p.xyx*.1031);q+=dot(q,q.yzx+33.33);return frac((q.x+q.y)*q.z);}
float N(V p){
 V i=floor(p),f=frac(p);f=f*f*(3-2*f);
 return lerp(lerp(rnd(i),rnd(i+V(1,0)),f.x),lerp(rnd(i+V(0,1)),rnd(i+1),f.x),f.y);
}
float mist(V p){return .57*N(p)+.28*N(p*2.07+9)+.15*N(p*4.4);}
V turn(V p,float a){float s=sin(a),k=cos(a);return V(p.x*k-p.y*s,p.y*k+p.x*s);}
/// Hard shapes with soft edges, one pixel wide.
float aa(float d){return saturate(.5-d*res.y*.8);}
float disc(V p,float r){return aa(length(p)-r);}
float oval(V p,V r){return aa((length(p/r)-1)*min(r.x,r.y));}
float bar(V p,V a,V b,float r){V d=b-a;return disc(p-a-d*saturate(dot(p-a,d)/dot(d,d)),r);}
float glow(V p,float r){return exp2(-dot(p,p)/(r*r));}
/// 1 inside a soft ellipse, 0 from its edge on.
float zone(V u,V at,V size){V d=(u-at)/size;return smoothstep(1,.25,dot(d,d));}
/// 1 where the picture is cool and blue, as rain, glass, sky and water mostly are; 0 on warm things in front of them.
float cool(C c){return smoothstep(.0,.16,c.b-max(c.r*.96,c.g));}
float light(C c){return dot(c,C(.3,.59,.11));}

/// The painting, smoothly between its points. A sheet with layers (team/layers/cut.py) has the empty scene, 16 to 9, at its top.
C art(V u){
 uint w,h;plate.GetDimensions(w,h);
 h=min(h,w*9/16);
 V size=V(w,h),xy=clamp(u*size-.5,0,size-1.001);
 int2 a=int2(xy);V f=frac(xy);
 return lerp(lerp(plate.Load(int3(a,0)).rgb,plate.Load(int3(a+int2(1,0),0)).rgb,f.x),
             lerp(plate.Load(int3(a+int2(0,1),0)).rgb,plate.Load(int3(a+1,0)).rgb,f.x),f.y);
}

/// A cut-out part of the sheet: `q` in its own pixels, `at` its corner in the sheet, `size` its size, `down` how far below its colour lies
/// how much it covers. Gives colour and cover; 0 outside.
float4 part(V q,V at,V size,float down){
 float4 o=0;
 [branch]if(q.x>1&&q.y>1&&q.x<size.x-2&&q.y<size.y-2){
  // The cards in the app draw from a copy at half the size; a sheet is 1664 wide
  uint w,h;plate.GetDimensions(w,h);float small=w/1664.;
  V s=(at+q)*small-.5;int2 a=int2(s);V f=s-a;float4 k=float4((1-f.x)*(1-f.y),f.x*(1-f.y),(1-f.x)*f.y,f.x*f.y);int d=down*small+.5;
  // How much it covers first: where that is nothing, its colour is not looked up
  a.y+=d;
  o.a=plate.Load(int3(a,0)).g*k.x+plate.Load(int3(a+int2(1,0),0)).g*k.y+plate.Load(int3(a+int2(0,1),0)).g*k.z+plate.Load(int3(a+1,0)).g*k.w;
  [branch]if(o.a>.004){a.y-=d;o.rgb=plate.Load(int3(a,0)).rgb*k.x+plate.Load(int3(a+int2(1,0),0)).rgb*k.y+plate.Load(int3(a+int2(0,1),0)).rgb*k.z+plate.Load(int3(a+1,0)).rgb*k.w;}
 }
 return o;
}

// ---- Movement. Each says how far to look aside: add them all to u, then take art(u).
/// Wind that comes in gusts and passes from left to right.
float wind(float x,float t){return (.62*sin(t*1.1+x*7)+.25*sin(t*1.93+x*13)+.13*sin(t*.61-x*5))*(.72+.28*sin(t*.23-x*2));}
/// One cut-out leaf or flower on its stem: `d` from where it is held, `held` that place in its own part. It swings, turns its face to
/// us and away, and trembles when it blows.
float4 leafy(V d,int i,float amp,float blow,float4 at,V held,float down){
 float k=i*2.399,swing=amp*(wind(k,T*1.4)+.4*sin(T*(2.2+.5*frac(k))+k)+blow*sin(T*(4.3+frac(k*1.7))+k)),face=.5+.5*sin(T*(.8+.35*frac(k*.7))+k*1.9);
 d=turn(d,swing);d.x/=1-.14*face;
 float4 f=part(d+held,at.xy,at.zw,down);f.rgb*=1.05-.14*face;return f;
}
/// All leaves of a list that team/layers/puppet.py wrote, each on its own; `shift` is how far their plant has moved, in points.
#define LEAVES(K,q,amp,blow,shift) {[loop]for(int i_=0;i_<K##S;i_++){float4 at_=K##_AT[i_],on_=K##_ON[i_];V m_=q-on_.xy;[branch]if(m_.x>-14&&m_.y>-14&&m_.x<at_.z+14&&m_.y<at_.w+14){float4 f_=leafy(q-on_.zw-(shift),i_,amp,blow,at_,on_.zw-on_.xy,DOWN);c=lerp(c,f_.rgb,f_.a);}}}
/// Which square of 104 points a place lies in; the lists NAME_GO and NAME_IN of a sheet say which parts are there.
int cell(V q){return clamp((int)(q.x/104),0,15)+16*clamp((int)(q.y/104),0,8);}
/// As LEAVES, for many parts: looks only at those that lie near.
#define LEAVESG(K,q,amp,blow,shift) {int e_=cell(q);[loop]for(int n_=K##_GO[e_];n_<K##_GO[e_+1];n_++){int i_=K##_IN[n_];float4 at_=K##_AT[i_],on_=K##_ON[i_];V m_=q-on_.xy;[branch]if(m_.x>-14&&m_.y>-14&&m_.x<at_.z+14&&m_.y<at_.w+14){float4 f_=leafy(q-on_.zw-(shift),i_,amp,blow,at_,on_.zw-on_.xy,DOWN);c=lerp(c,f_.rgb,f_.a);}}}
/// Something that hangs: `from` is where it is fixed, `size` half its width and its whole length.
V hang(V u,V from,V size,float by,float phase){
 V d=(u-from)/size,a=0;
 [branch]if(abs(d.x)<1&&d.y>0&&d.y<1.28){
  float w=by*smoothstep(1,.10,abs(d.x))*smoothstep(0,1,d.y)*smoothstep(1.28,.9,d.y)*wind(phase,T-.5*d.y);
  a=V(w,-.12*w);
 }
 return a;
}
/// Something that grows: `root` is where it stands, `size` half its width and its whole height.
V grow(V u,V root,V size,float by,float phase){
 V d=(u-root)/size,a=0;d.y=-d.y;
 [branch]if(abs(d.x)<1&&d.y>0&&d.y<1.28)a.x=by*smoothstep(1,.20,abs(d.x))*smoothstep(0,1,d.y)*smoothstep(1.28,1.0,d.y)*wind(phase+u.x*2,T-.4*d.y);
 return a;
}
/// A chest that rises while asleep.
V breath(V u,V at,V size,float by,float seconds){
 float k=zone(u,at,size),b=.5-.5*cos(T*TAU/seconds+.35*sin(T*TAU/seconds));
 return V(0,by*b*k);
}
/// Painted flames that lick upwards, and hot air above them.
V blaze(V u,V at,V size,float by){
 float k=zone(u,at,size);V a=0;
 [branch]if(k>0){V q=u*V(34,17);a=by*k*V(N(q+V(0,T*2.6))+.5*N(q*2+V(3,T*4.1))-.75,1.6*(N(q+V(9,T*2.9))-.5));}
 return a;
}
/// The surface of water; `far` is where it begins at the top.
V ripple(V u,float far,float by){
 // Waves are closer together far away: y counts them
 float d=saturate((u.y-far)/(1-far+.001)),y=(u.y-far)*(5-2*d);
 float w=.55*sin(y*90+T*1.4+3*sin(u.x*11+T*.4))+.3*sin(y*151-T*1.9+u.x*21)+.15*sin(y*270+T*2.7);
 return V(by*w,by*.35*w)*smoothstep(0,.05,u.y-far);
}

// ---- Light and weather.
/// A lamp that breathes a little, or a flame if `lively` is 1.
float flame(float phase,float lively){return 1+lerp(.10*sin(T*.8+phase*9),.16*sin(T*4.3+phase*7)+.10*sin(T*7.1+phase*3)+.08*sin(T*2.2+phase),lively);}
/// A small bulb in a chain of lights.
C bulb(V u,V at,float phase){
 V d=(u-at)*V(1.777,1);float t=.62+.38*sin(T*(.7+.5*frac(phase*.37))+phase*2.4);
 return C(1,.72,.36)*t*(.50*glow(d,.011)+.17*glow(d,.045));
}
/// Steam above a cup: `q` is measured from its rim.
float steam(V q,float phase){
 float y=-q.y,x=q.x+.013*sin(y*44-T*1.7+phase)*smoothstep(0,.105,y)+.043*y,w=.004+.038*max(0,y);
 return exp(-x*x/(w*w))*smoothstep(0,.038,y)*smoothstep(.24,.082,y)*(.6+.4*sin(43*y-T*2.1+phase));
}
/// Falling rain, in three depths. Use it with a mask such as cool(c).
float rain(V p){
 float a=0;
 [unroll]for(int k=0;k<3;k++){
  V q=p*V(38+26*k,3.2+1.5*k);q.x+=q.y*.09;
  float s=rnd(V(floor(q.x),k+3));
  q.y-=T*(2.9+1.6*s+k*.5)+s*17;
  float on=step(.62,rnd(floor(q)+k*7));V f=frac(q)-.5;
  a+=on*smoothstep(.09,0,abs(f.x))*smoothstep(-.42,.32,f.y)*smoothstep(.44,.36,f.y)*(.55-.13*k);
 }
 return a;
}
/// Drops that run down a window.
float beads(V p){
 float a=0;
 [unroll]for(int k=0;k<2;k++){
  V q=p*V(25+17*k,2.2+k);float s=rnd(V(floor(q.x),8+k));
  q.y-=T*(.07+.16*s)+.05*sin(T*1.9+s*70)+s*9;
  V f=frac(q)-.5;f.x+=.17*sin(s*73+p.y*13);
  a+=step(.5,s)*(oval(f,V(.075,.011))+.28*smoothstep(.05,0,abs(f.x))*smoothstep(-.4,0,f.y)*step(f.y,0));
 }
 return a;
}
/// Snowflakes, in four depths.
float snow(V p){
 float a=0;
 [unroll]for(int k=0;k<4;k++){
  float s=9-1.9*k;V q=p*s;q+=V(.35*sin(T*.31+k*2+p.y*2),-T*(.21+.10*k)*1.4);
  float r=rnd(floor(q)+k*13);V f=frac(q)-.5+.33*sin(V(r*63,r*91)+V(T*.5,0));
  a+=step(.45,r)*smoothstep(.07-.004*k,.012,length(f))*(.40+.13*k);
 }
 return a;
}
/// Petals or leaves that turn as they fall.
float petals(V p,float size){
 float a=0;
 [unroll]for(int k=0;k<2;k++){
  V q=p*V(4,3)*(1+.6*k)+k*6;float id=floor(q.x);
  q.y-=T*(.10+.10*rnd(V(id,7+k)));
  float r=rnd(floor(q));V f=frac(q)-.5+.29*sin(V(T*.6,T*.15)+r*73);
  f=turn(f,T*.9+r*37);
  a+=step(.3,r)*oval(f,V(.03+.016*sin(T+r*62),.017)*size)*(.9-.35*k);
 }
 return a;
}
/// Points of light that wander: fireflies, dust in the sun, magic.
float sparks(V p,float many){
 float a=0;
 [unroll]for(int k=0;k<2;k++){
  V q=p*many*(1+.7*k)+k*5+V(0,T*.05);float r=rnd(floor(q));
  V g=frac(q)-.5,f=g+.32*sin(r*74+V(T*.31,T*.43+4));
  a+=smoothstep(.45,1,r)*(.5+.5*sin(r*190+T*1.1))*(glow(f,.03)+.24*glow(f,.13))*smoothstep(.5,.34,max(abs(g.x),abs(g.y)));
 }
 return a;
}
/// Points that flash up one after the other: dew, crystal, snow in the light. `many` fit into the height.
float gleam(V p,float many){
 V q=p*many;float r=rnd(floor(q));
 return smoothstep(.93,1,r)*glow(frac(q)-.5,.20)*pow(saturate(.5+.5*sin(T*(.8+.6*frac(r*37))+r*900)),6);
}
/// Stars that twinkle, for a dark sky.
float stars(V p){
 V q=p*26;float r=rnd(floor(q));V f=frac(q)-.5+.3*sin(V(r*63,r*91));
 return smoothstep(.72,1,r)*glow(f,.055)*(.55+.45*sin(T*(.6+r)+r*80));
}
/// Glints on water; `far` as in ripple.
float glints(V u,float far){
 float d=saturate((u.y-far)/(1-far+.001));
 float n=N(V(u.x*52+T*.2,(u.y-far)*(560-190*d)+T*1.3));
 return smoothstep(.66,.92,n)*smoothstep(0,.03,u.y-far);
}
/// Shafts of light from a point, that shift slowly.
float beams(V p,V from,float phase){
 V d=p-from;float a=atan2(d.x,d.y+.0001);
 return (.5*N(V(a*9+T*.05,phase))+.5*N(V(a*21-T*.07,phase+5)))*exp(-1.5*length(d));
}
/// Five birds that pass now and then.
float birds(V p,float seconds){
 float a=0;
 [unroll]for(int i=0;i<5;i++){
  V q=p-V(frac(T/seconds+i*.022)*2.9-1.45,.24+.021*abs(i-2)+.014*sin(i+T*.63));
  q.x=abs(q.x);a+=bar(q,V(0,0),V(.014,-.004+.007*sin(T*4.3+i)),.0015);
 }
 return a;
}

//SCENE_HERE

#ifndef FOCUS
#define FOCUS .5
#endif
float4 SAGE_MAIN(float4 pos:SV_Position):SV_Target{
#ifdef DRAWN
 // Made of code alone: p is in heights of the screen, whatever its shape.
 V u=pos.xy/res,p=V((pos.x-.5*res.x)/res.y,u.y);
 C c=draw(u,p);
#else
 // The painting fills the screen; what is cut off depends on where its focus is.
 float shape=res.x/res.y,own=1.7777;
 V extent=V(min(1,shape/own),min(1,own/shape));
 V u=pos.xy/res*extent+(1-extent)*V(FOCUS,.5);
 V p=V((u.x-.5)*own,u.y);
 C c=life(u,p,art(u+move(u)));
#endif
 c+=.016*(rnd(floor(pos.xy))-.5);
 return float4(saturate(c),1);
}
