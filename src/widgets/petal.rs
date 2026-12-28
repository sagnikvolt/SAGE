//! Petal stationery. The picture, display type, dial and quiet areas are paired with the print.
use super::{prelude::*, skin};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
struct Print {
    paper: u32, ink: u32, accent: u32, trim: u32, night: bool,
    dial: usize, pos: (f32,f32), calm: (f32,f32),
}
const fn print(paper:u32,ink:u32,accent:u32,trim:u32,night:bool,dial:usize,x:f32,y:f32,side:f32)->Print {
    Print { paper,ink,accent,trim,night,dial,pos:(x,y),calm:(side,0.54) }
}
// The order follows the Petal shaders, in both editions.
pub(super) const FIRST:usize=26;
const COUNT:usize=FIRST+crate::MORE.len();
const PRINTS:[Print;COUNT]={
    let mut all=[FIRST_PRINTS[0];COUNT];
    let mut i=0;
    while i<COUNT {
        all[i]=if i<FIRST {FIRST_PRINTS[i]} else {
            let m=&crate::MORE[i-FIRST];
            print(m.print.0,m.print.1,m.print.2,m.print.3,m.print.4,m.dial,m.spot.0,m.spot.1,m.calm)
        };
        i+=1;
    }
    all
};
/// The seal and the small ornaments: a newer wallpaper takes those of an earlier one that suits it.
fn seal(n:usize)->usize { if n<FIRST {n} else {crate::MORE[n-FIRST].stamp} }
const FIRST_PRINTS:[Print;FIRST]=[
    print(0xe8f4f6,0x173654,0x285d81,0x79b4cd,false,0,0.24,0.21,0.83), // Glacier Milk
    print(0x471f32,0xffefdb,0xffce88,0xea8568,true,3,0.24,0.22,0.82),
    print(0x143647,0xfff7dd,0x91ebdc,0xff977b,true,2,0.170,0.190,0.24),
    print(0xf7f2d9,0x193e31,0x35644c,0xb25c36,false,1,0.255,0.235,0.25),
    print(0xfff0e8,0x502944,0x99355f,0xe6997b,false,4,0.23,0.235,0.25),
    print(0xfff4d0,0x354528,0x89521b,0x91a151,false,3,0.245,0.24,0.245),
    print(0xfff3df,0x412438,0xa5373b,0xec7756,false,4,0.20,0.19,0.17),
    print(0xf8f2ff,0x372750,0x6b438f,0xc295db,false,1,0.23,0.255,0.24),
    print(0x103743,0xf5ffeb,0xffbfd0,0x65ccbb,true,2,0.235,0.235,0.82),
    print(0xfffae5,0x204738,0x376349,0xf8b946,false,5,0.145,0.19,0.145),
    print(0xfff4dd,0x483229,0x854628,0xe2a151,false,0,0.24,0.226,0.23),
    print(0x251e36,0xffebdf,0xffbf77,0xcc89ac,true,3,0.235,0.27,0.24),
    print(0xfff2df,0x563126,0x953c26,0xf6a364,false,5,0.24,0.235,0.22),
    print(0x302444,0xfff0e5,0xffbb8b,0xd68db4,true,0,0.226,0.212,0.23),
    print(0xf1f9ff,0x14345c,0x22558b,0x63b6e1,false,1,0.170,0.190,0.21),
    print(0x151f3a,0xfff2de,0xffbd74,0xff774c,true,4,0.21,0.235,0.23),
    print(0x271931,0xffedf7,0xffbfdc,0xf3a171,true,2,0.219,0.25,0.225),
    print(0x3b3059,0xfff6eb,0xffdfa1,0xbb9cd9,true,4,0.23,0.245,0.23),
    print(0x102a43,0xe3fffc,0x80e9da,0x70a3dc,true,0,0.125,0.180,0.82),
    print(0x201925,0xffefd7,0xffce86,0xd88849,true,2,0.20,0.235,0.825),
    print(0x1e1d47,0xf6f3ff,0xc8bdff,0x9fbffa,true,5,0.24,0.242,0.81),
    print(0xfffbef,0x1a3763,0x254e8d,0xcb9548,false,2,0.215,0.275,0.22),
    print(0xfff0ea,0x512038,0x963f58,0xd68393,false,5,0.49,0.235,0.22),
    print(0xf5f7ff,0x35344b,0x595383,0x89bdc4,false,3,0.22,0.20,0.22),
    print(0x082f31,0xf4f6db,0xf4d59e,0x52bda6,true,0,0.49,0.24,0.82),
    print(0xfff3e2,0x552939,0x962f4c,0xf19f6e,false,4,0.170,0.190,0.81),
];

const fn display(n:usize)->Font {
    match n {
        0|2=>font(w!("Bahnschrift"),64.0,500),
        1|4=>font(w!("Georgia"),62.0,400),
        3=>font(w!("Constantia"),65.0,700),
        _=>font(w!("Segoe UI Light"),66.0,300),
    }
}
const fn face<const N:usize>()->Face {
    let p=PRINTS[N];
    let x=if N>=FIRST {crate::MORE[N-FIRST].calm} else if p.pos.0>0.35 {0.22} else {p.pos.0};
    Face { clock: |s,i| clock(s,i,N,PRINTS[N].dial), usage: |s,i| usage(s,i,N),
        battery: |s,i| battery(s,i,N), places: match N {
            // Pictures with something in the way at the side: Gull Point, Blue Roofs, Papillon; Starwhale
            2|14|25=>[p.pos,(0.44,0.15),(0.15,0.44)],
            18=>[p.pos,(0.145,0.80),(0.33,0.875)],
            _=>[p.pos,(x,0.575),(x,0.788)],
        } }
}
const fn stationery<const N:usize>()->Skin {
    let p=PRINTS[N];
    Skin {ink:p.ink,soft:mix_const(p.ink,p.paper),accent:p.accent,on_accent:p.paper,
        edge:(p.paper,0.0), title:if p.dial==1||p.dial==4 {font(w!("Georgia"),20.0,700)} else {font(w!("Segoe UI Semibold"),20.0,600)},
        body:font(w!("Segoe UI"),20.0,400),number:display(p.dial),calm:p.calm,
        ground:|c,r,_|ground(c,r,N),life:|s,w,h|life(s,w,h,N),
        mark:|c,at,r,full,k|mark(c,at,r,full,k,N) }
}
const fn mix_const(a:u32,b:u32)->u32 {
    ((a&0xfcfcfc)>>2)*3+((b&0xfcfcfc)>>2)
}
macro_rules! catalogue {
    ($($i:literal),*)=>{
        pub(super) const FACES:[Face;COUNT]=[$(face::<$i>()),*];
        pub(super) const SKINS:[Skin;COUNT]=[$(stationery::<$i>()),*];
    }
}
include!(concat!(env!("OUT_DIR"), "/sets.rs"));

fn star(c:&mut Canvas,x:f32,y:f32,r:f32,col:u32){
    for (u,v) in [(r,0.0),(0.0,r)] {
        c.line((x-u,y-v),(x+u,y+v),r*0.19,solid(col));
    }
    c.disc((x,y),r*0.254,solid(col));
}
fn rosette(c:&mut Canvas,x:f32,y:f32,r:f32,count:usize,col:u32,core:u32){
    for j in 0..count {
        let (u,v)=(j as f32*TAU/count as f32).sin_cos();
        c.line((x+u*r*0.2,y+v*r*0.2),(x+u*r*0.72,y+v*r*0.72),r*(3.3/count as f32).min(0.66),solid(col));
    }
    c.disc((x,y),r*0.29,solid(core));
}

// Small vector engravings. Coordinates are relative to a radius of one.
fn stamp(c:&mut Canvas,n:usize,x:f32,y:f32,r:f32){
    let p=PRINTS[n];
    let n=seal(n);
    let (a,b,d,z)=(p.accent,p.trim,p.ink,p.paper);
    let pt=|u:f32,v:f32|(x+u*r,y+v*r);
    let mut line=|u,v,s,t,w:f32,col|c.line(pt(u,v),pt(s,t),r*w,solid(col));
    match n {
        0=>{line(-0.92,0.54,-0.22,-0.63,0.15,a);line(-0.22,-0.63,0.55,0.54,0.15,a);
            line(0.14,-0.09,0.46,-0.48,0.13,b);line(0.46,-0.48,0.96,0.54,0.13,b);
            line(-0.42,-0.2,0.0,-0.2,0.12,a);c.disc(pt(0.63,-0.69),r*0.18,solid(b));}
        1|13|24=>{
            c.disc(pt(0.13,-0.32),r*0.45,solid(a));
            for j in 0..3 {for l in 0..14 {
                let dot=|k:f32|pt(k/7.0-1.0,0.11+j as f32*0.25+0.11*(k*0.38+j as f32).sin());
                c.line(dot(l as f32),dot(l as f32+1.0),0.115*r,solid(if j==1{a}else{b}));
            }}
            if n==13 {c.arc_only(pt(0.0,0.0),0.91*r,0.08*r,solid(d));}
        }
        2=>{line(0.0,-0.4,0.0,0.78,0.54,a);line(0.0,0.04,0.0,0.31,0.54,b);
            line(-0.42,-0.38,0.42,-0.38,0.12,d);line(-0.34,-0.74,0.34,-0.74,0.1,b);
            line(-0.63,0.8,0.63,0.8,0.14,d);}
        3|5|10=>{
            line(-0.55,0.84,0.45,-0.85,0.085,d);
            for j in 0..5{
                let f=j as f32;let u=-0.39+f*0.18;let v=0.55-f*0.30;
                let (dx,dy)=if j%2==0 {(0.49,-0.04)} else {(-0.18,-0.45)};
                line(u,v,u+dx,v+dy,if n==10{0.145}else{0.245},if j%2==0 {a}else{b});
            }
            if n==5 {c.disc(pt(-0.58,0.15),0.21*r,solid(a));}
        }
        4=>{line(-0.36,0.09,-0.14,0.66,0.08,d);line(0.36,0.09,0.14,0.66,0.08,d);
            c.disc(pt(0.0,-0.31),r*0.59,solid(a)); c.line(pt(0.0,-0.75),pt(0.0,0.15),r*0.31,solid(b));
            c.plate(x-0.2*r,y+0.58*r,0.4*r,0.33*r,0.06*r,solid(d));}
        6|9|21=>rosette(c,x,y,r,if n==6{5}else if n==9{11}else{8},if n==9{0xffcb50}else{a},if n==6{d}else{b}),
        7=>{line(-0.78,-0.74,0.78,-0.74,0.095,d);
            for j in -1i32..=1{for t in 0..(5-j.abs()*2){
                c.disc(pt(j as f32*0.52+0.06*(t as f32*3.0).cos(),-0.48+t as f32*0.31),r*(0.235-t as f32*0.022),solid(if t<2{a}else{b}));
            }}}
        8=>{for j in -2..=2 {let (u,v)=(j as f32*0.58).sin_cos();line(0.0,0.44,u*0.81,0.44-v*0.99,0.34,if j%2==0{a}else{b});}
            line(-0.76,0.84,0.76,0.84,0.09,b);}
        11=>{for side in [-1.0,1.0] {line(0.55*side,-0.75,0.45*side,-0.12,0.24,a);line(0.55*side,-0.75,0.18*side,-0.37,0.21,a);}
            c.disc(pt(0.0,0.05),r*0.75,solid(a));
            // Asleep: two closed eyes
            for side in [-1.0,1.0] {
                c.line(pt(0.49*side,-0.02),pt(0.40*side,0.075),r*0.085,solid(z));
                c.line(pt(0.40*side,0.075),pt(0.27*side,0.075),r*0.085,solid(z));
                c.line(pt(0.27*side,0.075),pt(0.18*side,-0.02),r*0.085,solid(z));
            }
            c.disc(pt(0.0,0.24),r*0.082,solid(z));
            for k in [-1.0,1.0]{for l in 0..2{
                c.line(pt(0.48*k,0.21+l as f32*0.10),pt(0.95*k,0.15+l as f32*0.23),r*0.048,solid(d));
            }}}
        12=>{line(-0.81,0.69,0.81,0.69,0.12,d);
            for j in [-0.29,0.0,0.29]{line(j,-0.39,j+0.1,-0.72,0.09,b);}
            c.arc_only(pt(0.59,0.09),r*0.26,r*0.13,solid(a));c.plate(x-0.67*r,y-0.2*r,1.26*r,0.76*r,0.24*r,solid(a));}
        14=>{c.disc(pt(0.0,-0.11),r*0.65,solid(a));c.block(x-r*0.65,y,1.3*r,0.79*r,solid(b));
            c.line(pt(0.0,0.75),pt(0.0,0.35),0.28*r,solid(a));c.disc(pt(0.0,-0.9),0.1*r,solid(b));}
        15=>{line(0.0,0.45,0.0,0.92,0.08,a);line(-0.32,-0.79,0.32,-0.79,0.11,a);
            c.plate(x-0.62*r,y-0.67*r,1.24*r,1.27*r,0.45*r,solid(b));
            c.line(pt(0.0,-0.47),pt(0.0,0.41),r*0.49,solid(a));}
        16|19|23=>{c.disc(pt(0.0,0.0),r*0.66,solid(a));
            if n==16 {c.line(pt(-0.98,0.34),pt(0.98,-0.34),r*0.16,solid(b));}
            if n==19 {c.disc(pt(0.0,0.0),r*0.52,solid(z));c.arc_only(pt(0.0,0.0),r*0.89,r*0.05,solid(b));}
            if n==23 {c.disc(pt(-0.22,-0.28),r*0.17,solid(z));c.disc(pt(0.68,-0.6),r*0.29,solid(b));}}
        17=>{c.disc(pt(-0.1,0.0),r*0.8,solid(a));c.disc(pt(0.22,-0.26),r*0.72,solid(z));star(c,x+0.55*r,y-0.25*r,r*0.38,b);}
        18=>{line(-0.72,0.05,0.33,0.32,0.37,a);line(-0.58,0.12,-0.93,-0.46,0.23,a);line(-0.62,0.12,-0.42,-0.5,0.23,a);
            c.disc(pt(0.31,0.04),r*0.6,solid(a));c.disc(pt(0.57,0.0),r*0.09,solid(z));star(c,x+0.2*r,y-0.81*r,r*0.2,b);}
        20=>{line(-0.2,0.12,0.79,-0.64,0.09,b);line(0.2,0.11,0.85,-0.32,0.07,a);star(c,x-0.31*r,y+0.23*r,r*0.56,a);}
        22=>{for s in [-1.0,1.0]{c.line(pt(0.0,0.09),pt(s*0.44,0.77),r*0.17,solid(a));c.arc_only(pt(s*0.42,-0.24),r*0.39,r*0.16,solid(a));}}
        _=>{for s in [-1.0,1.0] {c.disc(pt(s*0.49,-0.32),r*0.46,solid(b));c.disc(pt(s*0.37,0.36),r*0.33,solid(a));}
            c.line(pt(0.0,-0.45),pt(0.0,0.49),r*0.15,solid(d));}
    }
}

fn mark(c:&mut Canvas, at:(f32,f32),r:f32,full:bool,k:&Skin,n:usize){
    let own=n;
    let n=seal(n);
    if !full || r>7.0 {
        if PRINTS[own].dial==3 {skin::square_mark(c,at,r,full,k)} else {skin::round_mark(c,at,r,full,k)}
    } else if matches!(n,3..=10|21|25) {
        rosette(c,at.0,at.1,r,5,k.accent,k.on_accent);
    } else if PRINTS[own].night {star(c,at.0,at.1,r,k.accent)} else {c.disc(at,r,solid(k.accent))}
}
fn paper(p:Print)->Paint{
    Paint { top:mix(p.paper,p.trim,0.065),bottom:p.paper,alpha:if p.night{0.94}else{0.958} }
}
fn ground(c:&mut Canvas,[x,y,w,h]:[f32;4],n:usize){
    let p=PRINTS[n];
    let r=[16.0,7.0,26.0,11.0,24.0,19.0][p.dial];
    c.plate(x,y,w,h,r,paper(p));
    c.frame(x+0.9,y+0.9,w-1.8,h-1.8,r,1.7,faded(p.trim,0.72));
    match p.dial {
        0=>{for j in 0..3{
            let v=y+h-5.0-j as f32*2.6;
            c.line((x+18.0,v),(x+w*(0.31-j as f32*0.06),v),1.4,faded(p.accent,0.65));
        }}
        1=>{c.block(x+6.0,y+8.0,2.4,h-16.0,faded(p.accent,0.6));
            c.block(x+10.0,y+8.0,1.0,h-16.0,faded(p.trim,0.85));}
        2=>{c.frame(x+6.0,y+6.0,w-12.0,h-12.0,r-5.0,1.0,faded(p.accent,0.36));
            star(c,x+10.0,y+h-16.0,6.0,p.accent);}
        3=>{for j in 0..9 {c.disc((x+w*(0.33+j as f32*0.043),y+h-6.0),1.45,faded(p.accent,0.66));}}
        4=>{c.line((x+20.0,y+h-6.0),(x+54.0,y+h-6.0),2.0,solid(p.trim));
            c.disc((x+61.0,y+h-6.0),2.0,solid(p.accent));}
        _=>c.plate(x+0.31*w,y+2.0,w*0.38,3.0,1.5,solid(p.trim)),
    }
    c.halo(0x151325,12.0,0.37);
}
fn life(s:&mut Stage,w:f32,h:f32,n:usize){
    // Leave short panels and writing surfaces free of floating badges.
    if h<190.0 || (w==324.0 && h==204.0) {
        let p=PRINTS[n];
        s.layer("edge glint",(),[w-64.0,h-10.0,42.0,7.0],&[Breathe{low:0.33,seconds:5.0+n as f32%3.0,phase:n as f32*0.13}],|c|{
            for j in 0..3 { c.disc((11.0+j as f32*9.0,3.0),2.4-j as f32*0.46,solid(p.accent)); }
        });
        return;
    }
    let p=PRINTS[n];
    let sec=5.8+(n%5) as f32*0.68;
    let phase=n as f32*0.137%1.0;
    // Keep decoration off the editing and tap areas.
    let motion=match seal(n) {
        6|9|19|21=>super::Motion::Spin{pivot:(19.0,19.0),seconds:46.0},
        4|8|15|18|23=>Bob{by:(1.0,3.0),seconds:sec,phase},
        0|1|2|13|14|17|20|24=>Breathe{low:0.74,seconds:sec,phase},
        _=>Sway{pivot:(19.0,19.0),degrees:7.0,seconds:sec,phase},
    };
    s.layer("seal",(),[w-34.0,-14.0,38.0,38.0],&[motion],|c|{
        c.disc((19.0,19.0),18.0,solid(p.paper));
        c.arc_only((19.0,19.0),17.2,1.4,solid(p.trim));
        stamp(c,n,19.0,19.0,12.0);
    });
}

fn mount(s:&mut Stage,w:f32,h:f32,n:usize){
    s.size(w,h);
    s.layer("mount",(),[-18.0,-18.0,w+36.0,h+36.0],&[],|c|ground(c,[18.0,18.0,w,h],n));
}
fn usage(s:&mut Stage,i:&Info,n:usize){
    let p=PRINTS[n];
    let used=i.used();
    let tall=matches!(p.dial,0|2|4);
    let (w,h)=if tall {(346.0,165.0)}else{(360.0,144.0)};
    mount(s,w,h,n);
    for (j,by) in [Level::Graphics,Level::Processor,Level::Memory].into_iter().enumerate(){
        let y=22.0+j as f32*42.0;
        let x=24.0+j as f32*104.0;
        let (bx,by0,len)=if tall {(x,112.0,88.0)}else{(116.0,y+6.0,116.0)};
        let a=if tall {[x,26.0,88.0,77.0]} else {[19.0,y-5.0,w-38.0,34.0]};
        let label=["Graphics","Processor","Memory"][j];
        s.layer(label,&used[j],a,&[],|c|{
            let text=if used[j].is_empty() {"--"}else{used[j].as_str()};
            let small=fit(label,font(w!("Segoe UI Semibold"),17.0,600),86.0);
            if tall {
                c.text(label,&small,44.0,22.0,solid(p.accent));
                c.text(text,&fit(text,display(p.dial).at(26.0),87.0),44.0,63.0,solid(p.ink));
            }else{
                c.text_at(label,&small,6.0,24.0,solid(p.accent),0.0);
                c.text_at(text,&fit(text,font(w!("Segoe UI Semibold"),21.0,600),98.0),a[2]-3.0,24.0,solid(p.ink),1.0);
            }
        });
        let bar=|c:&mut Canvas,paint:Paint|{
            if p.dial==3||p.dial==2{
                for k in 0..10 {c.plate(k as f32*len/10.0,0.0,len/10.0-2.0,11.0,2.3,paint);}
            }else{c.plate(0.0,0.0,len,10.0,5.0,paint);}
        };
        let area=[bx,by0,len,12.0];
        s.layer(&format!("track{j}"),(),area,&[],|c|bar(c,faded(p.ink,0.145)));
        s.layer(&format!("meter{j}"),(),area,&[Fill{from:Side::Left,by}],|c|bar(c,solid(p.accent)));
        s.layer(&format!("pin{j}"),(),[bx-7.0,by0-2.0,15.0,15.0],&[Slide{to:(len,0.0),by}],|c|{
            c.disc((7.5,7.5),6.8,solid(p.accent));c.disc((7.5,7.5),3.4,solid(p.paper));
        });
    }
    life(s,w,h,n);
}
fn battery(s:&mut Stage,i:&Info,n:usize){
    let p=PRINTS[n];
    let (w,h)=(250.0,108.0);
    mount(s,w,h,n);
    let (text,label)=(i.charge(),i.power());
    let a=if i.low(){if p.night{0xff9186}else{0xb62a31}}else{p.accent};
    s.layer("power",(&text,label),[0.0,0.0,w,h],&[],|c|{
        c.arc((55.0,54.0),34.0,5.0,i.battery.percent as f32/100.0,solid(a),faded(p.ink,0.16));
        c.text_at(&text,&display(p.dial).at(39.0),105.0,53.0,solid(p.ink),0.0);
        c.text_at(label,&font(w!("Segoe UI Semibold"),18.0,600),106.0,80.0,solid(a),0.0);
    });
    let pulse=Breathe{low:if i.battery.charging{0.45}else{0.88},seconds:if i.battery.charging{2.5}else{6.0},phase:0.0};
    s.layer("charge seal",i.battery.charging,[31.0,30.0,48.0,48.0],&[pulse],|c|stamp(c,n,24.0,24.0,21.0));
}

// Fixed looks also work on the original wallpapers. Matching uses the print's native dial.
pub(super) fn selected(s:&mut Stage,i:&Info,scene:usize,style:usize){
    let first=crate::SCENES.len()-PRINTS.len();
    let n=scene.checked_sub(first).unwrap_or([0,7,16,11,6,22][style]);
    clock(s,i,n,style);
}
fn clock(s:&mut Stage,i:&Info,n:usize,dial:usize){
    let p=PRINTS[n];
    let (a,d)=(p.accent,p.ink);
    let text=i.time();
    let date=i.date(w!("ddd, d MMM")).to_uppercase();
    let sub=Font{tracking:2.2,..font(w!("Segoe UI Semibold"),20.0,600)};
    let face=display(dial);
    let (w,h)=match dial {0=>(388.0,176.0),1=>(222.0,296.0),2=>(268.0,268.0),
        3=>(370.0,158.0),4=>(302.0,262.0),_=>(368.0,190.0)};
    s.size(w,h);
    let mid=w/2.0;
    let draw_date=|c:&mut Canvas,x:f32,y:f32,m:f32|c.text(&date,&fit(&date,sub,m),x,y,solid(a));
    let digits=|c:&mut Canvas,x:f32,y:f32,max:f32,sz:f32|c.text(&text,&fit(&text,face.at(sz),max),x,y,solid(d));
    s.layer("clock base",(),[-18.0,-18.0,w+36.0,h+36.0],&[],|c|{
        if dial==2||dial==4 {
            let center=(mid+18.0,h/2.0+18.0);
            c.disc(center,h/2.0-2.0,paper(p));
            c.arc_only(center,h/2.0-6.0,1.7,solid(p.trim));
            c.halo(0x141227,14.0,0.46);
        } else {ground(c,[18.0,18.0,w,h],n);}
    });
    s.layer("etching",(),[0.0,0.0,w,h],&[],|c|detail(c,n,dial,w,h));
    s.layer("time",(&text,&date),[0.0,0.0,w,h],&[],|c|{
        match dial {
            0=>{
                digits(c,mid,if date.is_empty(){122.0}else{104.0},300.0,97.0);
                draw_date(c,mid,141.0,284.0);
                for x in [39.0,w-39.0]{c.line((x,57.0),(x,117.0),1.4,faded(a,0.45));}
            }
            1=>{
                c.text(&i.hour(),&face.at(100.0),mid,107.0,solid(d));
                c.text(&i.minute(),&face.at(100.0),mid,223.0,solid(a));
                for x in [38.0,mid+25.0] {c.block(x,130.0,mid-63.0,1.6,solid(p.trim));}
                draw_date(c,mid,270.0,173.0);
            }
            2=>{
                let ct=(mid,h/2.0);
                for j in 0..60{
                    let (u,v)=(j as f32*TAU/60.0).sin_cos();
                    let major=j%5==0;
                    let r=if major{103.0}else{111.0};
                    c.line((ct.0+u*r,ct.1-v*r),(ct.0+u*116.0,ct.1-v*116.0),if major{3.0}else{1.6},faded(a,if major{0.98}else{0.44}));
                }
                draw_date(c,mid,86.0,140.0);
                digits(c,mid,160.0,178.0,69.0);
                c.arc_only(ct,123.0,2.4,faded(p.trim,0.46));
            }
            3=>{
                c.line((111.0,24.0),(111.0,h-24.0),1.4,faded(a,0.48));
                digits(c,234.0,if date.is_empty(){102.0}else{82.0},204.0,76.0);
                draw_date(c,234.0,127.0,204.0);
            }
            4=>{
                for j in 1..24{
                    let (u,v)=(j as f32*TAU/24.0).sin_cos();
                    let pt=(mid+107.0*u,131.0-107.0*v);
                    if j%3==0 {star(c,pt.0,pt.1,6.8,a);}
                    else {c.disc(pt,2.7,solid(p.trim));}
                }
                digits(c,mid,143.0,191.0,74.0);
                draw_date(c,mid,185.0,146.0);
            }
            _=>{
                let h=i.hour();
                let m=i.minute();
                let f=face.at(92.0);
                c.text(&h,&f,mid-78.0,112.0,solid(d));
                c.text(&m,&f,mid+78.0,112.0,solid(a));
                draw_date(c,mid,154.0,290.0);
            }
        }
    });
    let (x,y,r)=match dial {0=>(mid,19.0,15.0),1=>(mid,130.0,13.0),2=>(mid,196.0,20.0),
        3=>(60.0,79.0,33.0),4=>(mid,32.0,22.0),_=>(mid,81.0,14.0)};
    let k=r+4.0;
    let motion=if matches!(n,6|9|19|21) {Spin{pivot:(k,k),seconds:63.0}} else {
        Sway{pivot:(k,k),degrees:if matches!(n,0|2|11|12|14){2.2}else{7.5},seconds:6.3+(n%5) as f32,phase:0.18}
    };
    s.layer("engraving",(),[x-k,y-k,k*2.0,k*2.0],&[motion],|c|stamp(c,n,k,k,r));
    if dial==2 {
        s.layer("minute jewel",(),[0.0,0.0,w,h],&[Turn{pivot:(mid,mid),from:0.0,to:360.0,by:Level::Minute}],|c|{
            c.disc((mid,11.0),6.2,solid(a));c.disc((mid,11.0),2.5,solid(p.paper));
        });
    } else if dial==0||dial==5 {
        s.layer("minute rail",(),[mid-94.0,h-16.0,188.0,3.0],&[],|c|c.block(0.0,0.0,188.0,2.0,faded(a,0.24)));
        s.layer("minute bead",(),[mid-99.0,h-20.0,10.0,10.0],&[Slide{to:(188.0,0.0),by:Level::Minute}],|c|c.disc((5.0,5.0),4.6,solid(a)));
    }
}


// Quiet decorative work behind the digits, drawn once even as the minute changes.
fn detail(c:&mut Canvas,n:usize,dial:usize,w:f32,h:f32){
    let p=PRINTS[n];
    let n=seal(n);
    let (a,b)=(p.accent,p.trim);
    let mid=w*0.5;
    match dial {
        0=>{
            // A panoramic miniature in the bottom margin.
            for j in 0..3 {
                let height=|x:f32|{
                    let t=x/w;
                    let s=t*TAU*(2.0+j as f32)+j as f32*1.7;
                    let y=match n{
                        0=>s.sin().abs()*20.0+6.0*(s*2.0).sin(),
                        10=>6.0*s.cos()+4.0*(s*4.0).sin(),
                        13=>if j==0{(s.sin().abs()*4.0).floor()*5.0}else{4.0*s.sin()},
                        18=>7.0*s.sin()+3.0*(s*3.0).sin(),
                        _=>8.0*(s+1.6*(s*0.7).cos()).sin()
                    };
                    h-23.0+7.0*j as f32+y*(t-0.5).abs()*1.4
                };
                for k in 0..78 {
                    let x=12.0+k as f32*(w-24.0)/78.0;
                    let t=height(x);
                    c.block(x,t,(w-24.0)/78.0+0.1,h-5.0-t,faded(if j==1{a}else{b},0.21));
                }
            }
            for u in [-1.0,1.0] {
                c.line((mid+u*29.0,19.0),(mid+u*103.0,19.0),1.2,faded(a,0.45));
                c.disc((mid+u*109.0,19.0),2.1,solid(b));
            }
        }
        1=>{
            // A bookplate with hanging blossoms, olive leaves or miniature domes.
            for dir in [-1.0,1.0] {
                for j in 0..3 {
                    let x=mid+dir*(62.0+13.0*j as f32);
                    let y=14.0+j as f32*8.0;
                    if n==7 {
                        for k in 0..j+3 {
                            c.disc((x+1.5*(k as f32*3.0).sin(),y-5.0*k as f32),3.7,faded(if k%2==1{a}else{b},0.64));
                        }
                    } else if n==14 {
                        c.disc((x,y),5.3,solid(a));
                        c.block(x-5.0,6.0,10.0,y-6.0,solid(b));
                    } else {
                        c.line((x-4.0*dir,y-5.0),(x+3.0*dir,y),5.7,faded(a,0.72));
                        c.disc((x-7.0*dir,y+3.0),2.7,solid(b));
                    }
                }
            }
        }
        2=>{
            for u in [-1.0,1.0] {
                for l in 0..3 {
                    let x=mid+u*(34.0+l as f32*12.0);
                    c.disc((x,193.0-4.0*l as f32),3.1-l as f32*0.62,solid(b));
                }
            }
            star(c,mid,49.0,7.0,a);
        }
        3=>{
            c.arc_only((60.0,79.0),43.0,1.4,faded(a,0.45));
            for j in 0..20 {
                let (u,v)=(j as f32*TAU/20.0).sin_cos();
                c.disc((60.0+47.0*u,79.0+47.0*v),1.3,solid(b));
            }
        }
        4=>{
            for j in 0..18 {
                let (u,v)=(j as f32*TAU/18.0).sin_cos();
                let (x,y)=(mid+117.0*u,131.0-117.0*v);
                if matches!(n,6|9|25) {
                    rosette(c,x,y,6.0,5,if j%2==0 {a}else{b},p.paper);
                } else if n==15 {
                    c.plate(x-3.2,y-4.5,6.4,9.0,2.7,solid(if j%2==0{a}else{b}));
                } else { c.disc((x,y),2.2,faded(a,0.72)); }
            }
        }
        _=>{
            for dir in [-1.0,1.0] {
                for j in 0..3{
                    let x=mid+dir*(98.0+21.0*j as f32);
                    let y=19.0+j as f32*5.0;
                    if n==9{rosette(c,x,y,6.0,7,b,a);}
                    else if n==20 {star(c,x,y,6.0,b);}
                    else {c.line((x-dir*8.0,y-4.0),(x+dir*7.0,y+3.0),2.2,solid(b));}
                }
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{clock,widgets::{self,Want},Settings,SCENES};
    use std::collections::HashMap;
    #[test]
    fn stationery_and_clock_choices(){
        let mut s=Settings::load();
        let first=SCENES.len()-PRINTS.len();
        assert_eq!(SCENES[first].0,"Glacier Milk");
        assert_eq!(SCENES[first+25].0,"Papillon");
        for scene in first..SCENES.len(){
            s.scene=scene;
            s.clock=1;
            let mut want=Want::new(&s,0.26,None);
            want.example();
            want.shown=[true;widgets::ALL];
            let pieces=want.paint(&HashMap::new());
            assert_eq!(pieces.len(),14);
            for piece in pieces{
                assert!(piece.layers.iter().any(|l|l.image.as_ref().is_some_and(|im|im.px.iter().any(|p|p[3]>0))));
            }
        }
        for date in [true,false] {
            for style in clock::PETAL..clock::STYLES.len(){
                s.clock=style+2;
                s.date=date;
                s.h24=!date;
                s.scene=if date{0}else{first+style-clock::PETAL};
                let mut want=Want::new(&s,0.40,None);
                want.shown=std::array::from_fn(|k|k==widgets::CLOCK);
                assert!(want.paint(&HashMap::new())[0].layers.len()>=3);
                assert!(widgets::card(s.scene,&s,widgets::CLOCK,style+1,(192.0,108.0)).is_some());
            }
        }
    }
}
