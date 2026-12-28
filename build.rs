//! Compiles the shaders at build time, so the running program never loads the HLSL compiler.
use std::{env, fs, path::Path};
use windows::core::PCSTR;
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCompile, D3DCOMPILE_OPTIMIZATION_LEVEL3};

/// konoha.hlsl first: it declares the painting that the later ones use.
const EXTRAS: [&str; 5] =
    ["src/quest.hlsl", "src/konoha.hlsl", "src/journey.hlsl", "src/sunny.hlsl", "src/crowfall.hlsl"];

fn main() {
    println!("cargo:rerun-if-changed=src/scenes.hlsl");
    println!("cargo:rerun-if-changed=src/interface.hlsl");
    println!("cargo:rerun-if-changed=src/widgets.hlsl");
    println!("cargo:rerun-if-changed=app.manifest");
    let manifest = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("app.manifest");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", manifest.display());

    println!("cargo:rerun-if-changed=app.ico");
    winresource::WindowsResource::new()
        .set_icon("app.ico")
        .set("ProductName", "SAGE")
        .set("FileDescription", "SAGE - Sagnik Advanced Graphics Engine")
        .compile()
        .unwrap();

    let mut src = fs::read("src/scenes.hlsl").unwrap();
    // Private scenes: only built where their files are, which is not in the public code.
    println!("cargo:rustc-check-cfg=cfg(extras)");
    let extras = env::var_os("CARGO_FEATURE_SHARE").is_none() && EXTRAS.iter().all(|f| Path::new(f).exists());
    if extras {
        println!("cargo:rustc-cfg=extras");
        for file in EXTRAS {
            println!("cargo:rerun-if-changed={file}");
            src.extend_from_slice(b"\n");
            src.extend(fs::read(file).unwrap());
        }
    }
    let out = env::var("OUT_DIR").unwrap();
    let mut shaders = vec![
        ("vs_main", "vs_4_0"),
        ("aurora", "ps_4_0"),
        ("silk", "ps_4_0"),
        ("sunset", "ps_4_0"),
        ("rain", "ps_4_0"),
        ("galaxy", "ps_4_0"),
        ("moonsea", "ps_4_0"),
        ("snowfall", "ps_4_0"),
        ("fireflies", "ps_4_0"),
        ("neon", "ps_4_0"),
        ("sakura", "ps_4_0"),
        ("cosmos", "ps_4_0"),
        ("sheepwar", "ps_4_0"),
        ("reef", "ps_4_0"),
        ("train", "ps_4_0"),
        ("wander", "ps_4_0"),
        ("sentinel", "ps_4_0"),
        ("skyisles", "ps_4_0"),
        ("blockbound", "ps_4_0"),
        ("pursuit", "ps_4_0"),
    ];
    if extras {
        shaders.extend(["quest", "artwork", "sunny", "journey", "crowfall"].map(|name| (name, "ps_4_0")));
    }
    // The app's window has a file of its own.
    println!("cargo:rerun-if-changed=src/petal.hlsl");
    let petal = fs::read("src/petal.hlsl").unwrap();
    for i in 0..26 {
        compile(&petal, &out, &format!("petal{i}"), "ps_4_0");
    }
    let away = away(&out);
    more(&out, &away);
    let interface = fs::read("src/interface.hlsl").unwrap();
    for entry in ["panel", "soften", "mist", "ambient", "emblem"] {
        compile(&interface, &out, entry, "ps_4_0");
    }
    compile(&fs::read("src/widgets.hlsl").unwrap(), &out, "sprite", "ps_4_0");
    // One thread each: faster, and the compiler needs far more stack than the main thread has.
    std::thread::scope(|scope| {
        for (entry, target) in shaders {
            let (src, out) = (&src, &out);
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn_scoped(scope, move || compile(src, out, entry, target))
                .unwrap();
        }
    });
}

/// The public program does not hold every painting: `src/paintings.txt` lists the others, and `src/small` has a small copy
/// of each. See src/paintings.rs. Returns their places, such as "more/102".
fn away(out: &str) -> Vec<String> {
    println!("cargo:rerun-if-changed=src/paintings.txt");
    println!("cargo:rerun-if-changed=src/small");
    let (mut places, mut list, mut commit) = (Vec::new(), String::new(), String::new());
    if env::var_os("CARGO_FEATURE_SHARE").is_some() {
        let text = fs::read_to_string("src/paintings.txt").unwrap();
        let mut lines = text.lines();
        commit = lines.next().unwrap().trim().into();
        for line in lines {
            let [name, place, size, hash] = line.split('|').map(str::trim).collect::<Vec<_>>()[..] else { panic!("{line}") };
            let hash: Vec<_> = (0..32).map(|i| format!("0x{}", &hash[i * 2..i * 2 + 2])).collect();
            list += &format!("({name:?}, {place:?}, {size}, [{}]),\n", hash.join(", "));
            places.push(place.to_string());
        }
    }
    fs::write(Path::new(out).join("away.rs"), format!("const COMMIT: &str = {commit:?};\npub const AWAY: &[(&str, &str, usize, [u8; 32])] = &[\n{list}];\n")).unwrap();
    // The paintings of the first set are named in main.rs
    println!("cargo:rerun-if-changed=src/petal");
    for n in [3, 5, 7, 10, 11, 12, 13, 15] {
        fs::copy(painting(&places, &format!("petal/{n}")), Path::new(out).join(format!("painting{n}.jpg"))).unwrap();
    }
    places
}

/// The file with a painting, or with the small copy of one that is downloaded.
fn painting(away: &[String], place: &str) -> String {
    if away.iter().any(|a| a == place) { format!("src/small/{}.jpg", place.replace('/', "-")) } else { format!("src/{place}.jpg") }
}

/// The wallpapers in `src/more`: one file each, `NNN.hlsl`, which begins with what the app has to know about it, and
/// beside it the painting, if it has one. In the order of their numbers; new ones only at the end, as settings hold the place.
fn more(out: &str, away: &[String]) {
    println!("cargo:rerun-if-changed=src/more");
    let kit = fs::read_to_string("src/more/kit.hlsl").unwrap();
    let mut files: Vec<_> = fs::read_dir("src/more").unwrap().map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "hlsl") && p.file_stem().unwrap() != "kit").collect();
    files.sort();
    let (mut all, mut art, mut dials, mut instead) = (String::new(), String::new(), String::new(), String::new());
    std::thread::scope(|scope| {
        for (i, file) in files.iter().enumerate() {
            let text = fs::read_to_string(file).unwrap();
            let stem = file.file_stem().unwrap().to_str().unwrap();
            let get = |key: &str| text.lines().find_map(|l| l.strip_prefix("// ")?.strip_prefix(key)?.strip_prefix(':'))
                .unwrap_or_else(|| panic!("{stem}.hlsl has no line \"// {key}: ...\"")).trim();
            let list = |key: &str| get(key).split(',').map(|s| format!("{:?}", s.trim())).collect::<Vec<_>>().join(", ");
            let absolute = |p: &Path| fs::canonicalize(p).unwrap().to_str().unwrap().trim_start_matches(r"\\?\").replace('\\', "/");
            let entry = format!("more{stem}");
            let source = kit.replace("//SCENE_HERE", &format!("#line 1 \"{stem}.hlsl\"\n{text}\n#line 1000 \"kit.hlsl\"\n"));
            let code = {
                let entry = entry.clone();
                move || compile(source.replace("SAGE_MAIN", &entry).as_bytes(), out, &entry, "ps_4_0")
            };
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(scope, code).unwrap();
            let painting = painting(away, &format!("more/{stem}"));
            let painting = Path::new(&painting);
            // From 300 on: a new painting for the older wallpaper of the same name, which keeps its place and its widgets.
            if stem.parse::<u32>().unwrap() >= 300 {
                instead += &format!("({:?}, include_bytes!({:?}), include_bytes!({:?})),\n", get("name"), format!("{out}/{entry}.cso").replace('\\', "/"), absolute(painting));
                continue;
            }
            let colour = get("colours").split_whitespace().map(|c| format!("0x{c}")).collect::<Vec<_>>().join(", ");
            let spot = get("clock").split_whitespace().map(|n| format!("{:?}", n.parse::<f32>().unwrap())).collect::<Vec<_>>().join(", ");
            all += &format!(
                "More {{ name: {:?}, shader: include_bytes!({:?}), shelves: &[{}], day: &[{}], effort: {}, print: ({colour}, {}), dial: {}, spot: ({spot}), calm: {:?}, stamp: {} }},\n",
                get("name"), format!("{out}/more{stem}.cso").replace('\\', "/"), list("shelves"), list("day"), get("effort"), get("night") == "yes",
                get("dial"), get("widgets").parse::<f32>().unwrap(), get("stamp"),
            );
            if painting.exists() {
                art += &format!("({i}, include_bytes!({:?})),\n", absolute(painting));
            }
            dials += &format!("{},", 26 + i);
        }
    });
    let first = (0..26).map(|i| format!("{i},")).collect::<String>();
    fs::write(Path::new(out).join("more.rs"), format!("pub const MORE: &[More] = &[\n{all}];\npub const MORE_ART: &[(usize, &[u8])] = &[\n{art}];\n/// Name, shader and painting of older wallpapers that were painted anew.\npub const INSTEAD: &[(&str, &[u8], &[u8])] = &[\n{instead}];\n")).unwrap();
    fs::write(Path::new(out).join("sets.rs"), format!("catalogue!({});\n", (first + &dials).trim_end_matches(','))).unwrap();
}

fn compile(src: &[u8], out: &str, entry: &str, target: &str) {
    let (e, t) = (format!("{entry}\0"), format!("{target}\0"));
    let (mut code, mut errors) = (None, None);
    let r = unsafe {
        D3DCompile(
            src.as_ptr().cast(), src.len(), None, None, None,
            PCSTR(e.as_ptr()), PCSTR(t.as_ptr()),
            D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut code, Some(&mut errors),
        )
    };
    let bytes = |b: &windows::Win32::Graphics::Direct3D::ID3DBlob| unsafe {
        std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec()
    };
    if r.is_err() {
        let msg = errors.as_ref().map(|b| String::from_utf8_lossy(&bytes(b)).into_owned());
        panic!("shader {entry}: {}", msg.unwrap_or_else(|| format!("{r:?}")));
    }
    fs::write(Path::new(out).join(format!("{entry}.cso")), bytes(&code.unwrap())).unwrap();
}
