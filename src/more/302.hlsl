// name: Daisy Chain
// effort: 169
// A new painting for the older wallpaper of this name.
#define FOCUS .56
V move(V u){
 V a=u*0;
 // Two tall daisies lean together, and the chain between them swings a little later
 float high=smoothstep(1.05,.15,u.y);
 a.x+=.0100*high*wind(.4,T*.55);
 a.y+=.0018*high*sin(T*.55+u.x*5);
 float chain=zone(u,V(.590,.600),V(.235,.230));
 a+=chain*V(.0065*sin(T*.83+.8),.0042*sin(T*1.1));
 // Heads nod, petals quiver
 a+=zone(u,V(.385,.290),V(.125,.150))*V(.0018*sin(u.y*20-T*1.1),.0040*sin(T*.74+u.x*6))+zone(u,V(.838,.185),V(.140,.170))*V(.0018*sin(u.y*19-T*1.0+2),.0040*sin(T*.66+2+u.x*6));
 a+=grow(u,V(.080,1.02),V(.100,.46),.0060,1.2)+grow(u,V(.225,.98),V(.060,.36),.0050,2.3)+grow(u,V(.920,1.02),V(.085,.62),.0060,3.4);
 a.x+=.0022*smoothstep(.78,.90,u.y)*wind(u.x*8,T*1.1);
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1);
 // Morning mist lets the light in and takes it back
 float air=mist(p*V(1.4,2.6)+V(-T*.028,T*.006)),mint=smoothstep(.02,.10,c.g-c.r);
 PAINT(ink(0xeafaf0),.40*smoothstep(.45,.78,air)*mint*smoothstep(.15,.6,u.y));
 c+=C(1,1,.86)*.10*beams(p,V(-.45,-.35),3)*smoothstep(1,.2,u.y);
 // Dew: it sparkles, and now and then a drop lets go
 float white=smoothstep(.70,.88,light(c));
 c+=C(1,1,.96)*.70*gleam(p,80)*(.35+.65*white)*smoothstep(.15,.3,u.y+.3*u.x);
 for(int i=0;i<3;i++){
  V at=i==0?V(.4485,.400):i==1?V(.7495,.302):V(.5995,.765);
  float t=frac(T/7.7+i*.37),f=max(0,t-.80);V q=(u-at-V(0,9*f*f*2.2))*k;
  float r=length(q),size=.0062*smoothstep(0,.5,t);
  c+=C(.9,1,.95)*(.45*smoothstep(size,size*.5,r)*smoothstep(0,size*.9,r)+.7*glow(q+V(.0014,.0022),.0024))*smoothstep(1,.95,t)*step(.04,t);
 }
 c+=C(1,1,.82)*.42*sparks(p+2,6.5)*smoothstep(.35,.7,u.y);
 PAINT(C(1,1,1),.80*petals(p*1.2+8,.85)*smoothstep(.45,.65,u.x));
 return c;
}
