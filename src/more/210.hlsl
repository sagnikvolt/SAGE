// name: Blush Bokeh
// shelves: Calm, City lights
// day: Evening, Morning
// effort: 122
// colours: fff1ef 5a2f47 bd4371 eab07f
// night: no
// dial: 1
// clock: 0.25 0.25
// widgets: 0.18
// stamp: 23
#define DRAWN
// Lights far out of focus: a lens turns each into a disc with a brighter rim. `k` layers from far to near.
C draw(V u,V p){
 C c=lerp(ink(0xf6c3c4),ink(0x9c5b86),smoothstep(-.2,1.15,u.y+.35*(u.x-.4)));
 c=lerp(c,ink(0xffdcc0),.75*glow(p-V(-.45+.05*sin(T*.07),.16),.50));
 c=lerp(c,ink(0xd98ab0),.45*N(p*1.6+V(T*.015,0)));
 [unroll]for(int k=0;k<3;k++){
  float s=6.2-1.9*k;V q=p*s+V(T*(.020+.016*k)*(k%2?-1:1),T*(.030+.014*k))+k*7.3;
  V cell=floor(q);
  [unroll]for(int j=0;j<=1;j++)[unroll]for(int i=0;i<=1;i++){
   V g=cell+V(i,j)-step(frac(q),.5);
   float a=rnd(g+k*3),b=rnd(g+31+k);
   if(a>.40){
    V d=q-g-.5-.30*sin(V(a*61,b*77)+V(T*.21,T*.17));
    float R=.24+.26*b,r=dot(d,d);
    [branch]if(r<R*R){r=sqrt(r);float soft=.020+.055*(k==2)+.020*(k==0);
    float disc_=smoothstep(R,R-soft*2,r),rim=disc_*smoothstep(R-.10,R-soft,r);
    float on=.55+.45*sin(T*(.22+.3*b)+a*40);
    C t=b<.34?C(1,.82,.62):b<.62?C(1,.66,.74):b<.84?C(1,.93,.88):C(.86,.72,1);
    c+=t*on*(.105*disc_+.11*rim)*(1-.14*k)*(1.15-.75*smoothstep(.62,1,light(c)));}
   }
  }
 }
 // Fine gold dust in focus in front
 c+=C(1,.90,.72)*.42*sparks(p,7);
 return c*(1.03-.30*dot(u-.5,u-.5));
}
