// name: Swan Lake
// shelves: Nature, Calm
// day: Morning, Evening
// effort: 195
// colours: f8eef2 40324a a05774 d9a063
// night: no
// dial: 1
// clock: 0.170 0.105
// widgets: 0.13
// stamp: 8
#define FOCUS .45
static const float DOWN=228;
#define SWANS 2
static const float4 SWAN_AT[2]={float4(0,936,485,226),float4(487,936,351,176)};
static const float4 SWAN_ON[2]={float4(400,445,485,645),float4(1013,417,1085,570)};

// Uneven gentle morning breeze travelling left-to-right across the willow curtain
float gustAt(float x){
 return .32+.48*pow(saturate(sin(T*.27-x*1.15)),3)+.35*pow(saturate(sin(T*.43+2.0-x*.85)),5);
}

// Smooth water ripples + individual weeping willow strand sway + buoyant lily pads (zero double-image!)
V move(V u){
 V a=u*0;
 // 1. Entire open lake surface shimmers gently (calms at far mist & right trunk)
 float lakeMask=smoothstep(.48,.56,u.y)*lerp(1.,.12,smoothstep(.88,.97,u.x));
 float lilyMask=saturate(
  zone(u,V(.505,.895),V(.110,.075))+
  zone(u,V(.720,.875),V(.135,.095))+
  zone(u,V(.865,.805),V(.115,.085))
 );
 [branch]if(lakeMask>0)a+=ripple(u,.49,.0034)*lakeMask*(1.-.55*lilyMask);

 // 2. Lily pads and pink blooming water lilies bob buoyantly on the morning swell
 [branch]if(lilyMask>0){
  float ph=u.x*9.+u.y*5.;
  a+=lilyMask*V(.0024*sin(T*.58+ph),.0038*sin(T*.82+ph*.7+1.1));
 }

 // 3. Golden backlit weeping willow curtain: broad layered breeze + out-of-phase strand wave!
 // Strictly fades to 0 before the solid dark diagonal willow trunk on the right!
 float trunkKeep=smoothstep(.91,.81,u.x+u.y*.06);
 float willow=
  hang(u,V(.385,-.03),V(.065,.42),.0115,.3)+
  hang(u,V(.475,-.03),V(.075,.48),.0125,1.1)+
  hang(u,V(.595,.00),V(.095,.56),.0130,1.9)+
  hang(u,V(.725,.06),V(.090,.54),.0115,2.7)+
  hang(u,V(.835,.14),V(.070,.44),.0085,3.5);
 [branch]if(willow!=0||u.y<.62){
  float b=gustAt(u.x);
  // Extra fine out-of-phase swaying per strand across the curtain (never tears the top branch!)
  float cur=zone(u,V(.610,.260),V(.285,.280))*smoothstep(.02,.28,u.y)*trunkKeep;
  float strand=(sin(T*1.05+u.x*34.)*.55+sin(T*.72-u.x*19.+1.4)*.45)*(.45+.75*b);
  a+=V(willow*(.70+.75*b)+cur*strand*.0048,0)*trunkKeep;
 }
 return a;
}

// Sample cut-out swan n (0=foreground, 1=midground) in pixels relative to its top-left sheet placement.
// Neck bends gracefully from its root; wing plumes breathe subtly in sync with paddling thrust.
float4 swanSample(V q,int n,float t){
 float4 at=SWAN_AT[n],on=SWAN_ON[n];
 // Neck pivot right at lower neck base inside each swan's crop coordinates
 V root=n==0?V(486,616)-on.xy:V(1088,548)-on.xy;
 V d=q-root;
 // Gentle proud breathing nod + deeper graceful bow drink around T=9..16.5s over open golden sunrise lake
 float drink=n==0?smoothstep(9.,12.5,t)*smoothstep(17.5,14.,t):0.;
 float bow=.058*sin(t*.42)+.028*sin(t*1.28)+.24*drink;
 // Isolate neck+head cleanly above & ahead of the wing shoulder
 float neck=smoothstep(6.,-115.,d.y)*smoothstep(42.,-12.,d.x);
 V e=turn(d,-bow*neck);
 // Subtle wing plume lift synchronized with paddling foot push
 float wing=smoothstep(55.,175.,d.x)*smoothstep(8.,-110.,d.y);
 float lift=n==0?(4.2*sin(t*1.28+1.0)+3.5*smoothstep(.65,1.,sin(t*.24))):(3.0*sin(t*1.12+2.3));
 e.y+=wing*lift;
 return part(root+e,at.xy,at.zw,DOWN);
}

// Continuous travelling swan path (100% offscreen entry & exit -> ZERO popping!)
float swanX(int n){
 if(n==0){
  // Hero swan: at T=0 sits around x=760 framing sunrise; glides smoothly left across full lake (74s loop)
  return 1720.-frac(T/74.+.43)*2240.-3.2*sin(T*1.28);
 }
 // Companion swan: follows gracefully behind at midground speed (96s loop)
 return 1700.-frac(T/96.+.29)*2120.-2.4*sin(T*1.12+.8);
}

C life(V u,V p,C c){
 V q0=u*V(1664,936);
 C lake=c;
 float bird=0;
 V k=V(1.777,1);

 // 1. Soft breathing sunrise glow & shimmering golden sun-path reflection (below clock!)
 V s=(u-V(.235,.265))*k;
 c+=C(1,.66,.40)*(.13*glow(s,.07)+.085*glow(s,.25))*(1.+.09*sin(T*.42));
 float path=exp(-pow(abs((u.x-.220)/(.032+.080*saturate(u.y-.49))),2));
 c+=C(1,.82,.58)*(.62*path+.12)*glints(u,.49);

 // 2. Identify foreground lily pads/flowers & overhanging willow leaf tips so reflections/far swan tuck behind naturally
 float shade=smoothstep(.90,.935,u.x); // the dark water under the willow is no lily pad
 float pads=smoothstep(.66+.08*shade,.74+.045*shade,u.y)*smoothstep(.40,.46,u.x)*max(
  smoothstep(.005,.055,lake.g-lake.b),
  smoothstep(.16,.28,lake.r-lake.g)*smoothstep(.58,.64,u.x)
 );
 float willowTip=smoothstep(.35,.48,u.x)*smoothstep(.58,.46,u.y)*smoothstep(.02,.085,lake.g-lake.b);

 // 3. Draw midground swan (n=1) first, then foreground hero swan (n=0) on top -> clean occlusion, zero collisions!
 [unroll]for(int n=1;n>=0;n--){
  float4 on=SWAN_ON[n],at=SWAN_AT[n];
  float line_=n==0?664.:586.;
  float x=swanX(n);
  // Subtle paddling heave synced with stroke speed
  float bob=(n==0?1.7:1.2)*sin(T*(n==0?1.28:1.12)+n*1.3);
  V corner=V(x,on.y+(line_-(n==0?666.:588.))+bob);
  float t=n==0?frac(T/60.)*60.:(T+31.);
  float below=q0.y-line_;
  float drink=n==0?smoothstep(9.,12.5,t)*smoothstep(17.5,14.,t):0.;

  // A. Crisp undulating mirror reflection TOUCHING the breast/belly waterline (zero gap!)
  float refAmp=smoothstep(0.,65.,max(below,0.));
  V m=V(
   q0.x+(1.8+below*.070)*sin(below*.27-T*2.2)+(1.2+below*.038)*sin(below*.12+T*1.35)*refAmp,
   line_-below*1.03
  );
  [branch]if(below>-2.&&below<at.w*1.12&&q0.x>x-18.&&q0.x<x+at.z+18.){
   float4 r=swanSample(m-corner,n,t);
   float fadeRef=smoothstep(-1.,2.0,below)*smoothstep(at.w*1.12,at.w*.20,below);
   float waveBreak=.76+.24*sin(below*.38-T*2.4+q0.x*.04);
   // Preserve crisp bright feathers & vivid orange beak reflection against the dawn lake!
   C refCol=lerp(r.rgb*C(1.04,.94,.88),lake,.14);
   c=lerp(c,refCol,r.a*.86*fadeRef*waveBreak*(1.-pads));
  }

  // B. Organic golden V-shaped wake arms + broken sunlit ripples (no ruler-straight lines!)
  V w=V(q0.x-x-48.,below*(n==0?3.4:4.0));
  float back=max(w.x,0.);
  float spread=n==0?.34:.30;
  float wn=N(V(back*.022-T*.45,abs(w.y)*.08+n*3.1));
  float arm=abs(abs(w.y)-8.-back*spread+5.5*(wn-.5));
  float near=smoothstep(n==0?880.:640.,45.,back)*smoothstep(-28.,24.,w.x)*smoothstep(.49,.54,u.y);
  float wave=sin((back*spread-abs(w.y))*.17+T*2.5+wn*2.2);
  float armBreak=.55+.45*smoothstep(.25,.75,N(V(back*.04-T*.9,w.y*.12)));
  c+=C(1,.88,.76)*near*armBreak*(.21*smoothstep(10.+back*.042,0.,arm)+.075*wave*smoothstep(back*spread+26.,back*.20,abs(w.y)))*(1.-pads)*(1.-willowTip);

  // Subtle trailing ripples where hero swan dips its beak (T=9..17s, open lake)
  [branch]if(n==0&&drink>.01){
   V bk=V(x+14.,line_+4.);
   float bd=length((q0-bk)*V(1.,3.6));
   float ring=sin(bd*.19-T*4.2+wn*1.8)*smoothstep(125.,14.,bd)*smoothstep(6.,24.,bd)*smoothstep(.25,.7,wn);
   c+=C(1,.92,.82)*ring*.13*drink*(1.-pads);
  }

  // C. Swan body itself, crisply meeting rippling waterline with broken sunlit rim foam
  [branch]if(q0.x>x-20.&&q0.x<x+at.z+20.&&q0.y>corner.y-40.&&q0.y<line_+5.){
   float4 sw=swanSample(q0-corner,n,t);
   float waterCut=smoothstep(line_+2.5,line_-2.2,q0.y+1.4*sin(q0.x*.085+T*2.0));
   float occ=n==1?(1.-willowTip*.88):1.;
   C tint=sw.rgb*C(1.01,.99,.97);
   bird=max(bird,sw.a*waterCut);
   c=lerp(c,tint,sw.a*waterCut*occ);
   // Delicate broken sunlit highlight along waterline (never a solid chalk bar!)
   [branch]if(abs(below)<5.0){
    float foam=swanSample(V(q0.x,line_-10.)-corner,n,t).a;
    float fBreak=smoothstep(.30,.72,N(V(q0.x*.045+T*.9,n*2.3)))*smoothstep(at.z*.92,at.z*.45,q0.x-x);
    c+=C(1,.94,.86)*.28*fBreak*smoothstep(2.4,0.,abs(below-1.5*sin(q0.x*.06+T*1.8)))*foam*occ;
   }
  }
 }

 // 4. Two slow counter-drifting rose-lavender dawn mist ribbons along far tree line (below clock!)
 float low=smoothstep(.26,.42,u.y)*smoothstep(.70,.44,u.y);
 [branch]if(low>0){
  PAINT(ink(0xe8d0df),.42*low*smoothstep(.38,.72,(.62*N(p*V(1.9,7)+V(T*.034,0))+.38*N(p*V(4.1,15)+V(T*.050,3))))*(1.-.78*bird));
  PAINT(ink(0xf4dcd8),.26*low*smoothstep(.38,.80,N(p*V(3.6,11)-V(T*.028,4)))*(1.-.78*bird));
 }

 // 5. Quiet distant morning birds drifting above the distant trees (well away from clock!)
 [branch]if(u.x>.28&&u.x<.55&&u.y<.36)
  PAINT(ink(0x6b5670),.62*birds(V(p.x+.10,p.y+.01),69)*smoothstep(.28,.33,u.x)*smoothstep(.55,.46,u.x));

 // 6. Floating sunlit golden willow seeds / drifting pollen motes over the willow & lake
 [branch]if(u.x>.34&&u.y>.08)
  PAINT(ink(0xe6d496),.75*petals(p*1.25+3.,.60)*smoothstep(.34,.48,u.x));
 [branch]if(u.y>.22&&u.x>.24)
  c+=C(1,.90,.66)*.18*sparks(p+4.,8)*smoothstep(.22,.46,u.y)*smoothstep(.24,.38,u.x);

 return c;
}
