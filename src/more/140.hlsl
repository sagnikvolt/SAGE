// name: Kitten Cafe
// shelves: Calm
// day: Morning, Afternoon
// effort: 125
// colours: fffaf0 45432f a8483f 8fa283
// night: no
// dial: 1
// clock: 0.185 0.150
// widgets: 0.15
// stamp: 11
#define FOCUS .62
/// An eye closes for a moment: what is around it comes together.
V blink(V u,V at,V size,float t){return V(0,(u.y-at.y)*2.8*zone(u,at,size)*t);}
float lids(float every,float phase){float t=frac(T/every+phase)*every;return smoothstep(0,.09,t)*smoothstep(.30,.16,t);}
V move(V u){
 V a=u*0;
 float one=lids(5.3,.1),two=lids(6.7,.6);
 a+=blink(u,V(.4700,.4820),V(.019,.034),one)+blink(u,V(.5060,.4580),V(.017,.032),one);
 a+=blink(u,V(.5905,.5290),V(.018,.036),two)+blink(u,V(.6405,.5250),V(.018,.034),two);
 // All three breathe, the white one deeply; ears listen
 a+=breath(u,V(.415,.630),V(.060,.080),.0034,3.1)+breath(u,V(.627,.622),V(.040,.038),.0030,2.8)+breath(u,V(.842,.540),V(.050,.050),.0056,4.4);
 a.x+=.0050*zone(u,V(.493,.375),V(.026,.050))*sin(T*18)*pow(saturate(sin(T*.43+2)),50);
 a.x-=.0050*zone(u,V(.573,.420),V(.022,.048))*sin(T*17)*pow(saturate(sin(T*.37+5)),50);
 // Ivy on the shelf and at the window, daisies
 a+=hang(u,V(.570,.06),V(.095,.24),.0036,.4)+hang(u,V(.850,-.02),V(.058,.33),.0040,1.6);
 a+=zone(u,V(.258,.395),V(.080,.110))*smoothstep(.52,.46,u.y)*V(.0020*wind(2.6,T),.0012*wind(3,T));
 a+=zone(u,V(.905,.400),V(.055,.120))*V(.0012*wind(4,T),.0008*wind(4.5,T));
 return a;
}
C life(V u,V p,C c){
 V k=V(1.777,1),q=(u-V(.158,.612))*k;
 c+=.30*C(1,.99,.93)*(steam(q,0)+.7*steam(q+V(.016,0),2.1));
 // Leaves outside play with the sun on wall and table
 float sun=smoothstep(.50,.72,light(c))*smoothstep(.55,.75,u.x+.25*(u.y-.6));
 float dance=N(V(p.x*7+.25*sin(T*.5),p.y*9+.22*sin(T*.37+1)))-.5;
 c*=1+.22*sun*dance*(1-zone(u,V(.62,.58),V(.30,.22)));
 c+=C(1,.93,.72)*.15*beams(p,V(.95,.05),2)*smoothstep(.45,.75,u.x);
 c+=C(1,.98,.90)*.70*sparks(p+4,6.5)*smoothstep(.40,.62,u.x)*smoothstep(.95,.7,u.y);
 c+=C(1,1,1)*.55*gleam(p,75)*zone(u,V(.722,.33),V(.055,.11));
 return c;
}
