// name: Blue Roofs
// effort: 173
// A new painting for the older wallpaper of this name.
#define FOCUS .66
float sea(V u){return smoothstep(.488,.500,u.y)*smoothstep(.0,-.05,u.x-lerp(.375,.185,saturate((u.y-.5)/.45)));}
V move(V u){
 V a=u*0;
 float boat=zone(u,V(.182,.630),V(.036,.095));
 a+=ripple(u,.488,.0026)*sea(u)*(1-boat);
 a+=boat*V((u.y-.67)*.10*sin(T*.9),.0045*sin(T*1.1+1));
 // Flowers in the sea wind
 a+=zone(u,V(.930,.330),V(.135,.270))*V(.0042*wind(.5+u.y*.5,T),.0036*wind(1,T*1.1))+zone(u,V(.925,.665),V(.055,.110))*V(.0045*wind(2,T),.0022*wind(2.4,T));
 a+=zone(u,V(.970,.035),V(.050,.080))*V(.0026*wind(3,T),.0020*wind(3.2,T));
 a+=grow(u,V(.465,.925),V(.085,.19),.0050,1.3)+grow(u,V(.480,.700),V(.034,.10),.0036,2.2)+grow(u,V(.535,.680),V(.040,.10),.0040,3)+grow(u,V(.771,.800),V(.050,.13),.0045,4.1)+grow(u,V(.502,.500),V(.014,.10),.0024,5);
 // The bells swing a little
 a+=hang(u,V(.744,.145),V(.0080,.040),.0022,.5)+hang(u,V(.768,.145),V(.0080,.040),.0022,1.9)+hang(u,V(.744,.210),V(.0080,.040),.0022,3)+hang(u,V(.768,.210),V(.0080,.040),.0022,4.2);
 return a;
}
C life(V u,V p,C c){
 float w=sea(u);
 c+=C(1,1,.96)*w*glints(u,.488)*(.22+.55*glow((u-V(.075,.53))*V(1,1.2),.13));
 c+=C(.9,1,1)*.35*gleam(p,70)*w;
 // Foam breathes along the rocks
 float foam=smoothstep(.62,.85,light(c))*w*smoothstep(.62,.70,u.y);
 c+=.16*foam*sin(T*.9+u.x*30);
 // Sunlight on the white walls, as if thin clouds went by
 float wall=smoothstep(.72,.92,min(c.r,c.b))*smoothstep(.28,.36,u.x);
 c*=1+wall*.075*(mist(p*1.2+V(-T*.05,0))-.62);
 float sky=smoothstep(.10,.30,c.b-c.r)*smoothstep(.46,.36,u.y)*smoothstep(.70,.60,u.x);
 PAINT(C(1,1,1),.26*sky*smoothstep(.50,.82,mist(p*V(1.1,3.4)+V(-T*.022,3))));
 [branch]if(u.y<.40&&u.x<.60)PAINT(C(1,1,1),.85*birds(p+V(.2,.06),47));
 [branch]if(u.x>.42)PAINT(ink(0xe0218a),.92*petals(p*1.05+6,.95)*smoothstep(.42,.62,u.x));
 return c;
}
