// name: Liquid Pearl
// shelves: Calm
// day: Morning, Afternoon, Evening
// effort: 76
// colours: fff6f4 4a3a55 ae5380 e6bfa6
// night: no
// dial: 1
// clock: 0.23 0.25
// widgets: 0.18
// stamp: 17
#define DRAWN
// Silk folded into itself: each fold bends the next.
float silk(V q){
 float h=0,a=.5;
 [unroll]for(int i=0;i<6;i++){
  q=turn(q,.95)+V(sin(q.y*1.35+T*.13+i),cos(q.x*1.2-T*.11+i*2));
  h+=a*sin(q.x*1.3+q.y*.6);a*=.60;q*=1.22;
 }
 return h;
}
C draw(V u,V p){
 V q=p*1.25+V(T*.012,3),e=V(.012,0);
 float h=silk(q),x=silk(q+e.xy)-h,y=silk(q+e.yx)-h;
 float3 n=normalize(float3(-x,-y,.030));
 // The colours of the inside of a shell change with the angle
 float a=n.x*.34+n.y*.30+h*.30;
 C c=C(.86,.77,.81)+C(.060,.070,.075)*cos(TAU*(a*C(1,1.05,1.12)+C(.02,.36,.60)));
 c=lerp(c,C(.96,.76,.76),.40*smoothstep(-.1,.8,h));
 c=lerp(c,C(.70,.68,.87),.46*smoothstep(.1,-.8,h));
 // Soft light from upper left, a narrow gleam on the crest of each fold
 float lit=dot(n,normalize(float3(-.45,-.65,.62)));
 c*=.74+.32*lit;
 float shine=saturate(dot(n,normalize(float3(-.30,-.55,1.25))));
 c+=C(1,.96,.92)*(.17*(1-.65*glow(u-V(.23,.25),.20))*pow(shine,60)+.06*pow(shine,10));
 c+=C(1,.88,.70)*.40*gleam(p,60)*pow(shine,8);
 return c*(1.02-.20*dot(u-.5,u-.5));
}
