// name: Catnap
// effort: 107
// shelves: Calm, Animals
// day: Evening, Night
// colours: 232749 ffb652 713838 fff0ca
// night: yes
// dial: 3
// clock: 0.35 0.16
// widgets: 0.18
// stamp: 1
#define FOCUS .81
static const float DOWN=592;
#define VINES 5
static const float4 VINE_AT[5]={float4(770,1363,86,101),float4(1532,936,94,109),float4(671,1363,97,102),float4(567,1363,102,103),float4(904,936,154,183)};
static const float4 VINE_ON[5]={float4(900,464,957,475),float4(1023,327,1094,350),float4(1189,271,1244,290),float4(1318,146,1415,195),float4(1428,10,1519,40)};
#define STEMS 4
static const float4 STEM_AT[4]={float4(858,1363,103,90),float4(1011,1363,123,62),float4(705,936,197,204),float4(300,1363,167,107)};
static const float4 STEM_ON[4]={float4(946,400,0,0),float4(1100,308,0,0),float4(1269,102,0,0),float4(1503,-2,0,0)};
#define PEEKS 1
static const float4 PEEK_AT[1]={float4(1136,1363,105,55)};
static const float4 PEEK_ON[1]={float4(1063,706,1115,733)};
#define WICKS 1
static const float4 WICK_AT[1]={float4(963,1363,46,78)};
static const float4 WICK_ON[1]={float4(1165,400,1187,463)};
#define TAILS 1
static const float4 TAIL_AT[1]={float4(1060,936,470,168)};
static const float4 TAIL_ON[1]={float4(1188,682,1500,800)};
#define EARS 1
static const float4 EAR_AT[1]={float4(141,1363,157,148)};
static const float4 EAR_ON[1]={float4(931,591,997,660)};
#define TIPS 1
static const float4 TIP_AT[1]={float4(0,1363,139,163)};
static const float4 TIP_ON[1]={float4(1123,477,1192,551)};
#define FURS 1
static const float4 FUR_AT[1]={float4(0,936,703,425)};
static const float4 FUR_ON[1]={float4(967,444,1360,810)};
#define SILK V(469,1363),V(96,104),DOWN
#define SILK_ 469,1363,96,104
V move(V u){return 0;}
float beat311(float t,float at,float width){float d=(t-at)/width;return exp2(-d*d);}
#define LAYER311(K,pos) {float4 a_=K##_AT[0];float4 f_=part((pos)-K##_ON[0].xy,a_.xy,a_.zw,DOWN);c=lerp(c,f_.rgb,f_.a);}
C life(V u,V p,C c){
 V q=u*V(1664,936);
 float t=frac(T/60)*60,rest=smoothstep(17,19,t)*smoothstep(26,24,t);
 float touch=beat311(t,34,.52),flick=beat311(t,34.25,.17)+.78*beat311(t,35.1,.21)
   +.88*beat311(t,22.9,.18)+.62*beat311(t,23.6,.14)+.75*beat311(t,37,.18);
 float flutter=sin(T*3.1)+.51*sin(T*7.7)+.28*sin(T*11.3);
 float draft=.35+.65*beat311(t,26,3)+.45*beat311(t,11,4);
 float pane=smoothstep(1140,1136,q.x)*smoothstep(650,645,q.y);
 float books=max(smoothstep(877,889,q.x)*smoothstep(485,498,q.y),
                 smoothstep(793,805,q.x)*smoothstep(550,564,q.y));
 pane*=1-max(books,smoothstep(756,771,q.x)*smoothstep(636,647,q.y));
 pane*=1-smoothstep(.07,.22,c.r-c.b)*smoothstep(878,910,q.x);
 // The two narrow panes share the rain field behind the crossing vine.
 float side=smoothstep(1224,1230,q.x)*smoothstep(1311,1305,q.x);
 side*=smoothstep(178,169,q.y)+smoothstep(216,224,q.y)*smoothstep(362,350,q.y);
 pane=max(pane,side*smoothstep(.015,.09,c.b-c.r));
 [branch]if(pane>0){
   V fast=(q+V(.11*q.y+6*sin(T*.93),-431*T))/V(42,134);
   float lane=rnd(V(floor(fast.x),91));
   fast.y+=lane-T*(lane-.5)*.73;
   float h=rnd(floor(fast));
   V streak=(frac(fast)-V(.08+.84*frac(h*47),.5))*V(42,134);
   c+=C(.58,.69,1)*.16*pane*step(.45,h)*glow(streak/V(1,14),1.23);
   V cell=(q+V(8*sin(.012*q.y),0))/V(48,215);
   float seed=rnd(V(floor(cell.x),4));
   float run=T*(.15+.18*seed)+seed*13;
   float pause=run*(9+5*frac(seed*29));
   cell.y+=rnd(V(floor(cell.x),73))-run-.067*sin(pause);
   float r=rnd(floor(cell));
   V d=(frac(cell)-V(.1+.8*frac(31*r),.24+.64*r))*V(48,215);
   d.x+=.55*sin(q.y*.052+r*45);
   c+=pane*step(.39,r)*C(.54,.68,1)*(.34*glow(d/V(1,1.55),1.65)+.082*glow((d+V(0,15))/V(1,13),1.1));
   float gather=smoothstep(-.8,.8,-cos(pause));
   c+=pane*step(.39,r)*C(.42,.58,1)*.22*glow(d/V(1,1.45),1.5+gather);
   float dark=zone(q,V(536,617),V(26,34))*smoothstep(9,9.6,t)*smoothstep(45,44,t)
             +zone(q,V(755,530),V(23,32))*smoothstep(32,33,t)*smoothstep(55,54,t);
   c=lerp(c,C(.19,.16,.22),dark*smoothstep(.39,.82,c.r));
   V win=q-V(671,531);
   float lit=smoothstep(14,15,t)*smoothstep(49,48,t);
   c+=C(1,.52,.08)*lit*(.18*glow(win,19)+.65*zone(abs(win),V(3,6),V(3,7)));
   // Smoke from four chimneys: puff after puff climbs, swells, leans with the wind and thins out
   static const C FLUE[4]={C(675,448,1),C(843,408,1.15),C(561,512,.8),C(431,580,.72)};
   [loop]for(int h=0;h<4;h++){
     V e=(q-FLUE[h].xy)/FLUE[h].z;
     [branch]if(e.x>-40&&e.x<125&&e.y<6&&e.y>-190){
       float clear=1,lean=1+.35*sin(T*.21+h);
       [loop]for(int n=0;n<8;n++){
         float life=T*.092+n/8.+h*.37,a=frac(life),o=rnd(V(floor(life),n+9*h));
         V at=V(58*a*a*lean+(9*a+2)*sin(T*.7+n*2.1+5*a)+8*(o-.5)*a,-165*a);
         V d=turn(e-at,o*6+a*2);
         clear*=1-.85*smoothstep(0,.07,a)*pow(1-a,1.25)*glow(d*V(1,1.25),5+25*a);
       }
       float body=(1-clear)*(.75+.60*mist(e*V(.055,.05)+V(-T*.12,T*.62)));
       c=lerp(c,lerp(C(.80,.58,.56),C(.64,.60,.82),smoothstep(0,-60,e.y)),saturate(body)*.92*pane*smoothstep(4,-2,e.y));
     }
   }
 }
 float settle=.09*rest+.057*beat311(t,19,.32)-.052*beat311(t,25,.37);
 V sway=V(5.8*sin(T*.96)+2.1*sin(T*1.79),3.2*sin(T*1.21)+rest*3);
 [branch]if(q.x>875&&q.y<590){
   V vine=q-sway*smoothstep(1664,930,q.x);
   [loop]for(int j=0;j<STEMS;j++){
     float4 at=STEM_AT[j];
     float4 stem=part(vine-STEM_ON[j].xy,at.xy,at.zw,DOWN);
     c=lerp(c,stem.rgb,stem.a);
   }
   [loop]for(int i=0;i<VINES;i++){
     float4 a=VINE_AT[i],b=VINE_ON[i];
     V d=vine-b.zw;
     float angle=.062*draft*sin(T*1.85+i*2.4)+.014*sin(T*.93+i)+(i==0?settle:0);
     V s=turn(d,angle*smoothstep(4,66,length(d)));
     float4 leaf=part(s+b.zw-b.xy,a.xy,a.zw,DOWN);
     c=lerp(c,leaf.rgb*(1+.35*angle),leaf.a);
   }
 }
 V wick=q-V(1187,463);
 float height=saturate(-wick.y/50);
 wick.x+=height*height*(2.9*flutter+draft*4);
 wick.y*=1+height*.08*flutter;
 LAYER311(WICK,wick+V(1187,463))
 [branch]if(q.x>922&&q.y>435){
   // Asleep: a deep breath in, a slower one out, all the time. Back and flank swell from the sill up, the head is carried a little
   float ph=T*1.42,inhale=.5-.5*cos(ph+.45*sin(ph)),later=.5-.5*cos(ph-.5+.45*sin(ph-.5));
   float flank=smoothstep(1225,1345,q.x),head=(1-flank)*smoothstep(800,700,q.y);
   V b=q;
   b.y=822-(822-q.y)/(1+.040*inhale*flank);b.x=1400+(q.x-1400)/(1+.014*inhale*flank);
   b.y+=3.4*later*head;b.x-=1.2*later*head;
   LAYER311(FUR,b)
   V ear=b-V(1044,701);
   LAYER311(EAR,V(1044,701)+turn(ear,(.266*flick+.09*beat311(t,46,.31))*zone(q,V(978,648),V(87,72))))
   V tip=b-V(1198,600);
   LAYER311(TIP,V(1198,600)+turn(tip,-.105*flick*zone(q,V(1186,528),V(50,63))))
   // The tail: its end rises, hangs a moment, strokes the paws and lies down again; in between the tip just stirs
   float curl=smoothstep(3,5,t)*smoothstep(9.5,7,t)+.75*smoothstep(15,16.6,t)*smoothstep(21,18.6,t)+smoothstep(27,29,t)*smoothstep(33.5,31,t)+.85*smoothstep(40,41.8,t)*smoothstep(47,44.6,t)+.7*smoothstep(52,53.6,t)*smoothstep(58,55.6,t);
   float along=saturate((1500-q.x)/300),bow=along*along;
   float lift=bow*(3+3*sin(T*.9)+curl*(40+9*sin(T*2.3-2.4*along)))+4*along*(1-along)*curl*5*sin(T*2.3+1);
   c*=1-.30*curl*glow((q-V(1270,834))*V(.12,1),9);
   LAYER311(TAIL,b+V(-.16*lift*along,lift))
   float awake=smoothstep(23,23.45,t)*smoothstep(25.6,25,t)+smoothstep(34.3,34.7,t)*smoothstep(39,38,t);
   if(awake>.001){
     V eye=b;
     eye.y=733+(b.y-733)/(.3+.7*awake);
     // Keep the iris on the moth, up and left, as it flies away.
     float gaze=4+3*smoothstep(35,38,t)+1.2*beat311(t,23.6,.55);
     eye.x+=gaze*zone(eye,V(1114,731),V(27,12));
     float4 a=PEEK_AT[0],f=part(eye-PEEK_ON[0].xy,a.xy,a.zw,DOWN);
     c=lerp(c,f.rgb,f.a*awake);
   }
 }
 c+=C(1,.48,.12)*(.07+.035*flutter)*glow(q-V(1187,442),79);
 c*=1+C(.083,.063,.04)*flutter*(glow(q-V(1187,465),222)+glow((q-V(1001,820))*V(.5,2),95));
 // Drift in, fold on the leaf, brush the ear, spiral out.
 float enter=smoothstep(0,19,t),lift=smoothstep(24,34,t),leave=smoothstep(34,57,t);
 V m=lerp(V(-85,394),V(929,490),enter);
 m+=V(37*sin(T*1.18),112*sin(T*.64)+26*sin(T*2.1))*sin(enter*3.14159);
 m=lerp(m,V(973,637),lift)+V(-121,-89)*sin(3.14159*lift);
 m=lerp(m,V(-95,256),leave)+V(51*sin(T*.94),109*sin(T*.73))*sin(leave*3.14159);
 m+=V(7*sin(T*3),9*cos(T*2.7))*(1-rest)*(1-touch);
 // Invert the leaf bend at the moth's feet, including the release.
 V landing=V(929,490)-V(957,475);
 float bend=.062*draft*sin(T*1.85)+.014*sin(T*.93)+settle;
 m+=rest*(sway+turn(landing,-bend*smoothstep(4,66,length(landing)))-landing);
 V z=q-m;
 c*=1-.36*rest*glow((z-V(-3,5))*V(.76,1.4),10);
 [branch]if(dot(z,z)<6400){
   V d=turn(z,-1.03*(1-lift)+1.08*smoothstep(34,38,t)+.36*sin(T*1.9)*(1-rest));
   float wing=lerp(.63+.36*sin(T*18+2*sin(T*2)),.46+.09*sin(T*2),rest);
   V w=V(abs(d.x)/wing,d.y)/.29+V(3,56);
   float4 f=part(w,SILK);
   c+=C(1,.57,.18)*.105*glow(z,20);
   c=lerp(c,f.rgb*(.82+.18*wing),f.a);
   c=lerp(c,C(.64,.32,.105),smoothstep(2.6,1.1,length(d*V(1,.23))));
   c+=C(1,.74,.37)*.57*glow(d+V(.6,4),1.8);
 }
 return c;
}
