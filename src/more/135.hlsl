// name: Study Rain
// shelves: Calm, City lights
// day: Night, Evening
// effort: 166
// colours: 241a30 fdeee0 f0a08c 6f9ad0
// night: yes
// dial: 3
// clock: 0.180 0.170
// widgets: 0.16
// stamp: 11
#define FOCUS .66
static const float DOWN=128;
#define HAND V(1032,936),V(267,80),DOWN
#define HAND_ 1032,936,267,80
#define PAGE0 V(0,936),V(256,128),DOWN
#define PAGE0_ 0,936,256,128
#define PAGE1 V(258,936),V(256,128),DOWN
#define PAGE1_ 258,936,256,128
#define PAGE2 V(516,936),V(256,128),DOWN
#define PAGE2_ 516,936,256,128
#define PAGE3 V(774,936),V(256,128),DOWN
#define PAGE3_ 774,936,256,128
static const float4 PAGES[4]={float4(0,936,256,128),float4(258,936,256,128),float4(516,936,256,128),float4(774,936,256,128)};
static const float2 TIP=float2(3.5,75.5);
static const float ENDS[24]={0.685,0.811,0.893,0.853,0.846,0.483,0.690,0.924,0.871,0.917,0.430,0.439,0.693,0.835,0.848,0.889,0.858,0.443,0.679,0.848,0.839,0.879,0.386,0.432};

// Gentle uneven lo-fi sway + living lamp flicker + soft draft for plants & book


float lampFlicker(){
 float f=.94+.05*sin(T*2.7)+.03*sin(T*6.1+1.4)+.025*sin(T*11.3+.7);
 return f;
}

// ---- The notebook and her hand. In points of the painting (1664 x 936).
static const float ROUND=46;
/// The strokes of a page in turn: the date, five lines, and on two of the pages a small drawing.
void stroke(int i,int k,out float y,out float s0,out float s1,out float dur){
 if(i==0){y=.12;s0=.47;s1=ENDS[k*6];dur=1.8;}
 else if(i<6){y=.25+.165*(i-1);s0=i==1?.12:.07;s1=ENDS[k*6+i];dur=max(1.4,6.2*(s1-s0));}
 else{y=.77;s0=.51;s1=.69;dur=3.2;}
}
struct Pen{float page,r,s,y,lift,turn_,away;};
/// Where her pencil is: which stroke, how far along it, how high above the paper.
Pen pen(){
 float t=fmod(T+5,ROUND*64),page=floor(t/ROUND);t-=page*ROUND;
 int k=(int)fmod(page,4),last=fmod(page,2)>.5?6:5;
 Pen o;o.page=page;o.r=0;o.s=.47;o.y=.12;o.lift=0;o.turn_=0;o.away=0;
 float y,s0,s1,dur,begin=2.2,py=.12,ps=.47,done=0;
 if(t<begin){o.lift=(1-smoothstep(1.4,2.2,t))*9;o.away=1-smoothstep(.2,2.0,t);return o;}
 [loop]for(int i=0;i<=last;i++){
  stroke(i,k,y,s0,s1,dur);
  if(t<begin+dur){
   float x=(t-begin)/dur;
   o.r=i;o.y=y;o.s=lerp(s0,s1,x+.010*sin(x*TAU*4));
   o.lift=1.6*pow(saturate(sin((t-begin)*5.3)),12);return o;
  }
  begin+=dur;done=begin;py=y;ps=s1;
  float ny,n0,n1,nd_;stroke(min(i+1,last),k,ny,n0,n1,nd_);
  if(i==3){                                       // she stops to think, and taps twice
   float z=t-begin;
   if(z<3.6){
    float u_=smoothstep(0,.6,z),n=smoothstep(2.9,3.6,z),tap=max(0,1-abs(z-1.7)/.16)+max(0,1-abs(z-2.15)/.16);
    o.r=i+.5;o.y=lerp(y,ny,n);o.s=lerp(lerp(s1,.45,u_),n0,n);o.lift=7*u_*(1-n)+5*n*sin(3.14159*n)-6*tap*u_;return o;
   }
   begin+=3.6;py=ny;ps=n0;
  }else if(i<last){
   if(t<begin+.7){float b=smoothstep(0,.7,t-begin);o.r=i+.5;o.y=lerp(y,ny,b);o.s=lerp(s1,n0,b);o.lift=sin(3.14159*b)*7;return o;}
   begin+=.7;
  }
 }
 // done: she lifts her hand, reads it over, turns the leaf
 float z=t-done;
 o.r=9;o.y=py;o.s=ps;o.lift=9*smoothstep(0,.9,z);
 o.turn_=smoothstep(ROUND-2.6,ROUND,t);o.away=smoothstep(ROUND-3.6,ROUND-2.4,t);
 return o;
}
/// Page coordinates to the painting: s from the gutter or the outer edge, t from the top.
V leafAt(float side,V st){
 V o=side>0?V(791,681):V(659,693),e1=side>0?V(125,-8):V(132,-12),e2=side>0?V(66,48):V(59,51);
 return o+e1*st.x+e2*st.y-V(0,(side>0?9:8)*sin(3.14159*pow(saturate(side>0?st.x:1-st.x),side>0?.8:.8)));
}
V onPage(float side,V q){
 V o=side>0?V(791,681):V(659,693),e1=side>0?V(125,-8):V(132,-12),e2=side>0?V(66,48):V(59,51);
 float det=e1.x*e2.y-e1.y*e2.x;V st=0;float up=0;
 [unroll]for(int i=0;i<3;i++){
  V d=q+V(0,up)-o;st=V(d.x*e2.y-d.y*e2.x,e1.x*d.y-e1.y*d.x)/det;
  up=(side>0?9:8)*sin(3.14159*pow(saturate(side>0?st.x:1-st.x),.8));
 }
 return st;
}
float inkAt(int k,V st){
 if(st.x<0||st.x>1||st.y<0||st.y>1)return 0;
 float4 pg=PAGES[k];V q=st*V(256,128);float a=0;
 [unroll]for(int i=0;i<4;i++)a+=part(q+V((i&1)?.55:-.55,(i>>1)?.7:-.7),pg.xy,pg.zw,DOWN).a;
 return a*.25;
}
C inked(C c,float a){return lerp(c,c*C(.27,.25,.40),saturate(a*1.15));}
/// Her body and the chair are in front of what lies right of this line.
float girl(V q){
 float y=q.y;
 float x=y<600?lerp(962,939,saturate((y-560)/40)):y<650?lerp(939,924,(y-600)/50):y<687?lerp(924,914,(y-650)/37):y<720?lerp(914,904,(y-687)/33):y<772?lerp(904,884,(y-720)/52):884;
 return saturate((q.x-x)*.8+.5);
}
C desk(C c,V u){
 V q=u*V(1664,936);
 [branch]if(q.x<640||q.x>1100||q.y<560||q.y>790)return c;
 Pen w=pen();
 int now_=(int)fmod(w.page,4),old=(int)fmod(w.page+2,4);
 float front=1-girl(q);
 // The right page: filled before
 V sr=onPage(1,q);c=inked(c,inkAt(old,sr)*front);
 // The left page, as far as she has written
 V sl=onPage(-1,q);
 [branch]if(sl.x>0&&sl.x<1&&sl.y>0&&sl.y<1){
  float row=sl.y<.17?0:min(5,1+floor((sl.y-.17)/.165));
  if(sl.x>.49&&sl.y>.53&&fmod(w.page,2)>.5)row=6;          // the drawing
  float passed=smoothstep(.012,-.006,sl.x-w.s);
  float shown=row<w.r-.6?1:(row<w.r-.1?1:(row>w.r+.1?0:passed));
  if(w.r<.5&&w.s<.475&&w.away>.01)shown=0;
  c=inked(c,inkAt(now_,sl)*shown*front);
 }
 // The leaf goes over
 [branch]if(w.turn_>.001){
  V su=onPage(1,q);
  if(su.x>0&&su.x<1&&su.y>0&&su.y<1&&front>0){
   C clean=C(.93,.70,.43)*(1.0-.14*smoothstep(.22,0,su.x));
   float cover=smoothstep(0,.02,su.x)*smoothstep(1,.98,su.x)*smoothstep(0,.04,su.y)*smoothstep(1,.96,su.y);
   c=lerp(c,inked(clean,inkAt((int)fmod(w.page+3,4),su)),cover*front*smoothstep(0,.12,w.turn_));
  }
  float g=w.turn_,k=.5-.5*cos(3.14159*g),lift=sin(3.14159*g);
  V g0=leafAt(1,V(0,0)),g1=leafAt(1,V(0,1));
  V r0=V(908,675),r1=V(914,716),l0=V(659,693),l1=V(718,744);
  V o0=lerp(r0,l0,k)-V(0,lift*82),o1=lerp(r1,l1,k)-V(0,lift*70);
  // a leaf between the gutter and its outer edge, bowed while it is up; seen edge-on it keeps its own thickness
  V e1=o0-g0,e2=g1-g0;
  {
   V n=V(e2.y,-e2.x)/length(e2);float wide=dot(e1,n),min_=3.0;
   if(abs(wide)<min_)e1+=n*((wide<0?-min_:min_)-wide);
  }
  float det=e1.x*e2.y-e1.y*e2.x,wide=abs(det)/length(e2),broad=smoothstep(6,28,wide);
  {
   V st=0;float up=0;
   [unroll]for(int i=0;i<3;i++){
    V d=q+V(0,up)-g0;st=V(d.x*e2.y-d.y*e2.x,e1.x*d.y-e1.y*d.x)/det;
    up=9*(1-lift)*sin(3.14159*pow(saturate(st.x),.8))*broad;
   }
   // how far inside, in points across each edge
   float edge=min(min(st.x,1-st.x)*wide,min(st.y,1-st.y)*abs(det)/length(e1));
   float a=saturate(edge+.5)*front;
   // its shadow on the pages below
   V sh=st+V(-.10*lift*sign(.5-g),-.12*lift);
   c*=1-.28*lift*front*smoothstep(0,.2,sh.x)*smoothstep(1.15,.95,sh.x)*smoothstep(-.05,.1,sh.y)*smoothstep(1.1,.9,sh.y)*(1-a);
   [branch]if(a>0){
    C paper=C(.93,.70,.43)*(1.03-.22*lift+.14*lift*st.x);
    paper*=1-.14*smoothstep(.22,0,st.x);
    // its writing on this side; from the back it shows through faintly
    if(det>0)paper=inked(paper,inkAt(old,st)*broad);
    else paper=inked(paper,inkAt(old,st)*.14*broad*(1-smoothstep(.82,1,g)));
    paper*=1-.13*sin(3.14159*saturate(st.x*1.4))*lift;
    paper=lerp(paper,C(.33,.17,.10),.7*smoothstep(2.2,.5,edge)*broad);
    c=lerp(c,paper,a);
   }
  }
 }
 // Her hand, its pencil tip on the letters
 float writing=(1-smoothstep(0,1.5,w.lift))*(1-w.away)*step(w.turn_,0);
 V tip=leafAt(-1,V(w.s,w.y));
 tip+=writing*V(1.3*sin(T*17.3)+.7*sin(T*31),2.1*sin(T*23.1)*(.7+.3*sin(T*7.7)));
 tip.y-=w.lift;
 tip+=w.away*V(150,-8);
 V d=turn(q-tip,-.07)+TIP;
 float high=w.lift+w.away*10;
 V off=V(6,4)+V(.55,.75)*high;
 float sh=0;
 [unroll]for(int i=0;i<4;i++)sh+=part(d-off+V((i&1)?2.5:-2.5,(i>>1)?2:-2),HAND).a;
 c*=1-.11*sh*front*smoothstep(656,668,q.y);
 float4 h=part(d,HAND);
 C hc=h.rgb*(.97+.05*(lampFlicker()-.9));
 // darker where the sleeve goes in behind her
 hc*=1-.45*smoothstep(-44,6,q.x-lerp(939,890,saturate((q.y-600)/165)));
 c=lerp(c,hc,h.a*front);
 return c;
}

V move(V u){
 V a=u*0;
 // 1. Girl listening to rain & lo-fi music: smooth head bob, shoulder breathing, gentle side sway
 float bar_=T*TAU/3.4;
 float nod=sin(bar_*.5);
 float beat=.5-.5*cos(bar_);
 float headMask=zone(u,V(.690,.360),V(.115,.165))*smoothstep(.54,.44,u.y);
 a+=headMask*V(.0022*nod+.0008*sin(T*.41),.0036*beat);
 // Soft curly hair tips sway a touch more than the headphones crown
 float curls=zone(u,V(.690,.420),V(.125,.085))*smoothstep(.35,.46,u.y);
 a+=curls*V(.0018*sin(bar_*.5-.5)+.0011*sin(T*1.9+u.x*24.),.0010*beat);
 // Sweater shoulders breathe slowly (wooden chair back stays 100% locked!)
 float chairKeep=smoothstep(.715,.600,u.y);
 float shoulders=zone(u,V(.690,.595),V(.155,.095))*chairKeep;
 a+=shoulders*V(.0011*nod,.0030*(.5-.5*cos(T*1.45)));

 // 2. Sleeping white cat: clear slow cozy ribcage breathing + occasional ear twitch (head & desk locked!)
 float catBreath=breath(u,V(.918,.652),V(.058,.044),.0105,4.2)*smoothstep(.705,.658,u.y)*smoothstep(.852,.890,u.x);
 a+=catBreath;
 float earCycle=pow(saturate(sin(T*.58)*sin(T*3.1)),5);
 a+=zone(u,V(.878,.632),V(.022,.024))*V(.0024*earCycle,-.0022*earCycle);

 // 3. Left trailing pothos plant: every hanging vine & leaf sways softly in warm draft (zero double image!)
 float draft=.55+.45*sin(T*.43+u.x*2.1);
 float potL_mask=smoothstep(.69,.65,u.y)*smoothstep(.10,.15,u.x);
 a+=hang(u,V(.195,.625),V(.055,.26),.0065,.4)*draft;
 a+=zone(u,V(.245,.585),V(.095,.080))*V(.0024*wind(1.3,T*.95)*draft,.0016*wind(2.1,T*.9));

 // 4. Right potted ficus plant: EVERY leaf nods gently in the draft (pot stays locked!)
 float potR_mask=smoothstep(.54,.44,u.y)*smoothstep(.83,.88,u.x);
 a+=potR_mask*V(.0030*wind(2.6,T*.9)*draft,.0020*wind(3.2,T*.85));

 // 5. Her head follows the pencil a little
 {Pen w_=pen(); a+=zone(u,V(.690,.360),V(.115,.165))*smoothstep(.54,.44,u.y)*V((w_.s-.5)*.0022,(w_.y-.5)*.0012);}

 // 6. Subtle wet ripple shimmer on lower outside city window reflection
 float winLow=smoothstep(.455,.468,u.x)*smoothstep(.632,.560,u.y)*smoothstep(.46,.53,u.y)*smoothstep(.10,.18,u.x);
 a+=winLow*smoothstep(.50,.56,u.x)*V(.0009*sin(T*2.2+u.y*65.),0);
 return a;
}

C life(V u,V p,C c){
 V k=V(1.777,1);
 c=desk(c,u);

 // 1. Window pane mask strictly BEHIND dark wood mullions, girl's head/headphones, and right potted plant!
 float mullionV=smoothstep(.008,.014,abs(u.x-.765))*smoothstep(.458,.466,u.x);
 float mullionH=smoothstep(.008,.014,abs(u.y-.454));
 float glass=smoothstep(.458,.466,u.x)*smoothstep(.634,.622,u.y)*mullionV*mullionH;
 float blueCity=smoothstep(.06,.16,c.b-c.r)*smoothstep(.10,.18,light(c));
 // Exclude girl's silhouette (head + headphones + shoulders) and right potted plant leaves
 float notGirl=smoothstep(.92,1.08,length((u-V(.688,.372))/V(.106,.162)))*smoothstep(.55,.46,u.y+max(0.,abs(u.x-.688)-.095)*.8);
 float notPlant=1.-.90*zone(u,V(.945,.385),V(.092,.165))*smoothstep(.01,.08,c.g-c.b);
 float pane=glass*blueCity*notGirl*notPlant;

 // 2. Live warm apartment window flickers in the distant rainy city skyline (gentle pulse, no harsh blink!)
 float farWin=smoothstep(.42,.64,c.r)*smoothstep(.04,.20,c.r-c.b)*glass*smoothstep(.44,.39,u.y)*notGirl*notPlant;
 c*=1.+farWin*(.24*sin(T*.55+floor(p.x*22.)*2.1+floor(p.y*14.))-.04);

 // 3. Distant rainy car taillights & headlights cruising gently across the blurred wet avenue
 [branch]if(u.x>.455&&u.y>.465&&u.y<.625){
  float road=glass*notGirl*smoothstep(.465,.485,u.y)*smoothstep(.625,.565,u.y);
  float cx1=frac(T*.065+.18)*.62+.42;
  float cx2=1.08-frac(T*.052+.62)*.68;
  c+=C(1,.42,.26)*.18*glow((u-V(cx1,.532))*V(1.1,5.2),.038)*road;
  c+=C(1,.88,.62)*.15*glow((u-V(cx2,.518))*V(1.1,5.2),.035)*road;
 }

 // 4. Continuous live rain streaks & crisp sliding window droplets across BOTH upper & lower panes!
 [branch]if(glass>.01){
  float rainArea=glass*notGirl*notPlant*smoothstep(.02,.12,c.b-c.r*.82);
  c+=C(.66,.82,1.)*rainArea*(.40*rain(p*1.12)+.72*beads(p*1.28)+.26*rain(p*1.85+V(.31,.17)));
  // Subtle wet shimmer on the glowing city reflections on the lower window sill glass
  float wetRef=smoothstep(.45,.55,u.y)*smoothstep(.63,.55,u.y)*smoothstep(.22,.55,c.r)*glass*notGirl*notPlant;
  c+=C(1,.78,.48)*wetRef*.22*sin(T*2.6+u.y*58.+u.x*14.);
 }

 // 5. Distant atmospheric sheet lightning behind the city clouds every 43 s
 float lt=frac(T/43.),flash=smoothstep(.0,.005,lt)*smoothstep(.032,.007,lt)*(.6+.4*sin(lt*2500.));
 c+=C(.46,.56,.88)*.20*flash*pane;

 // 6. Live uneven brass desk lamp flicker + warm bounce across open book, ceramic mug & sweater sleeve
 float lf=lampFlicker();
 C warm=C(1,.64,.28);
 c+=warm*(.24*glow((u-V(.426,.442))*k,.055)+.11*glow((u-V(.420,.565))*k,.25))*(lf-.82)*2.4;
 c+=warm*.10*glow((u-V(.465,.735))*V(1.2,2.2),.15)*(lf-.86)*2.4;
 // Subtle flicker reflection on girl's warm-lit left shoulder/sleeve
 c+=C(1,.66,.34)*.065*glow((u-V(.585,.615))*k,.13)*(lf-.88)*2.0;

 // 7. Live curling coffee steam rising cleanly from the mug rim (negative sq.y rises UP toward lamp shade!)
 V sq=(u-V(.411,.646))*k;
 float st1=steam(sq,0),st2=.74*steam(sq+V(-.009,.006),2.1),st3=.48*steam(sq+V(.010,.001),4.3);
 float stFade=smoothstep(.24,.12,-sq.y)*smoothstep(.001,.020,-sq.y)*smoothstep(.12,.045,abs(sq.x));
 PAINT(ink(0xf8ead2),.54*saturate(st1+st2+st3)*stFade*lf);

 // 8. Warm sunlit dust motes confined softly inside the conical lamp light beam ONLY (no square ring, clock serene!)
 [branch]if(u.x>.28&&u.x<.58&&u.y>.43&&u.y<.78){
  float cone=smoothstep(.435,.495,u.y)*smoothstep(.76,.62,u.y)*smoothstep(.16,.06,abs(u.x-(.426+.08*(u.y-.45))));
  c+=C(1,.82,.52)*.64*sparks(p+3.,8)*cone;
 }

 // 9. Soft breathing rose-peach indicator light on her headphones synced to her lo-fi beat
 c+=C(1,.64,.52)*.14*glow((u-V(.636,.400))*k,.022)*(.45+.55*sin(T*TAU/1.7));

 return c;
}
