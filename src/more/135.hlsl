// name: Study Rain
// shelves: Calm, City lights
// day: Night, Evening
// effort: 165
// colours: 241a30 fdeee0 f0a08c 6f9ad0
// night: yes
// dial: 3
// clock: 0.180 0.170
// widgets: 0.16
// stamp: 11
#define FOCUS .66
static const float DOWN=4;
#define BLANK V(0,936),V(4,4),DOWN
#define BLANK_ 0,936,4,4

// Gentle uneven lo-fi sway + living lamp flicker + soft draft for plants & book
float lampFlicker(){
 float f=.94+.05*sin(T*2.7)+.03*sin(T*6.1+1.4)+.025*sin(T*11.3+.7);
 return f;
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

 // 5. Gentle draft ripples the right open page of the notebook twice a minute
 float pgTurn=smoothstep(16.,18.5,frac(T/32.)*32.)*smoothstep(22.5,20.,frac(T/32.)*32.);
 a+=zone(u,V(.508,.755),V(.042,.042))*V(.0018*pgTurn*sin(T*3.6),-.0026*pgTurn);

 // 6. Subtle wet ripple shimmer on lower outside city window reflection
 float winLow=smoothstep(.455,.468,u.x)*smoothstep(.632,.560,u.y)*smoothstep(.46,.53,u.y)*smoothstep(.10,.18,u.x);
 a+=winLow*smoothstep(.50,.56,u.x)*V(.0009*sin(T*2.2+u.y*65.),0);
 return a;
}

C life(V u,V p,C c){
 V k=V(1.777,1);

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
