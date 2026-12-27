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
