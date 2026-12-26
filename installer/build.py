"""Builds the installer: py -3.10 installer/build.py   (Python 3.12 or older, which still has msilib)

The MSI installs for the current user only, so it needs no administrator, and the program can save its settings
beside itself. It holds the `share` build. Raise `version` in Cargo.toml for each release; UPGRADE must never change.
"""
import msilib, os, re, subprocess, sys, warnings
from msilib import schema, add_data

UPGRADE = "{B5B0B3C4-6B0E-4C52-9B7E-6C1B8F2E7A41}"
COMPONENT = "{0E6E3B0D-3C55-4D0B-8E0C-8B0C7C1D5F92}"
NAME = "SAGE"
FULL = "Sagnik Advanced Graphics Engine"
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
version = re.search(r'^version = "([\d.]+)"', open(os.path.join(ROOT, "Cargo.toml")).read(), re.M)[1]

# The C runtime goes into the program, and the folder names of this PC stay out of it
cargo = os.environ.get("CARGO_HOME") or os.path.expanduser(r"~\.cargo")
flags = ["-Ctarget-feature=+crt-static", f"--remap-path-prefix={cargo}=cargo", f"--remap-path-prefix={ROOT}=src"]
target = os.path.join(ROOT, "target", "share")
subprocess.run(["cargo", "build", "--release", "--features", "share", "--target-dir", target], cwd=ROOT, check=True,
               env={**os.environ, "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(flags)})
exe = os.path.join(target, "release", "sage.exe")
data = open(exe, "rb").read()
for text in (b"\\Users\\", "\\Users\\".encode("utf-16le"), b"VCRUNTIME140"):
    if text.lower() in data.lower():
        sys.exit(f"The program still contains {text!r}")

out = os.path.join(HERE, f"SAGE-{version}.msi")
if os.path.exists(out):
    os.remove(out)
db = msilib.init_database(out, schema, NAME, msilib.gen_uuid(), version, FULL)
info = db.GetSummaryInformation(5)
info.SetProperty(7, "x64;1033")
info.SetProperty(14, 500)
info.SetProperty(15, 2 | 8)  # compressed, and no administrator needed
info.Persist()

add_data(db, "Property", [
    ("UpgradeCode", UPGRADE), ("ARPNOMODIFY", "1"), ("ARPNOREPAIR", "1"), ("ARPPRODUCTICON", "app.ico"),
    ("REINSTALLMODE", "amus"), ("SecureCustomProperties", "OLDER;NEWER;INSTALLED_AT"),
])
add_data(db, "Directory", [
    ("TARGETDIR", None, "SourceDir"), ("LocalAppDataFolder", "TARGETDIR", "."), ("ProgramMenuFolder", "TARGETDIR", "."),
    ("Programs", "LocalAppDataFolder", "Programs"), ("INSTALLDIR", "Programs", "SAGE"),
])
add_data(db, "Feature", [("App", None, NAME, None, 1, 1, "INSTALLDIR", 0)])
add_data(db, "Component", [("App", COMPONENT, "INSTALLDIR", 4 | 256, None, "Path")])  # known by its registry value
add_data(db, "FeatureComponents", [("App", "App")])
add_data(db, "Registry", [("Path", 1, r"Software\SAGE", "Path", "[#App.exe]", "App")])
add_data(db, "File", [("App.exe", "App", "sage.exe", len(data), None, None, 512, 1)])
add_data(db, "Shortcut", [
    ("Start", "ProgramMenuFolder", "SAGE", "App", "[#App.exe]", None, f"{FULL}: animated wallpapers",
     None, None, None, None, "INSTALLDIR"),
])
add_data(db, "RemoveFile", [("Folder", "App", None, "INSTALLDIR", 2)])
add_data(db, "Icon", [("app.ico", msilib.Binary(os.path.join(ROOT, "app.ico")))])
cab = msilib.CAB("app")
cab.append(exe, "App.exe", "App.exe")
cab.commit(db)

# Any other version, this one included, is replaced; a newer one is left alone
add_data(db, "Upgrade", [
    (UPGRADE, "0.0.0", version, None, 256 | 512, None, "OLDER"),
    (UPGRADE, version, None, None, 2, None, "NEWER"),
])
add_data(db, "RegLocator", [("Installed", 1, r"Software\SAGE", "Path", 2)])
add_data(db, "AppSearch", [("INSTALLED_AT", "Installed")])
add_data(db, "CustomAction", [
    ("CloseApp", 50 + 64, "INSTALLED_AT", "--quit"),
    ("CleanUp", 50 + 64, "INSTALLED_AT", "--uninstall"),
    ("OpenApp", 18 + 64 + 128, "App.exe", ""),
    ("IsNewer", 19, None, "A newer version of SAGE is already installed."),
])
goes = 'REMOVE="ALL" AND NOT UPGRADINGPRODUCTCODE'
start = [("AppSearch", None, 100), ("FindRelatedProducts", None, 200), ("IsNewer", "NEWER AND NOT Installed", 300),
         ("CostInitialize", None, 800), ("FileCost", None, 900), ("CostFinalize", None, 1000)]
add_data(db, "InstallUISequence", start + [("ExecuteAction", None, 1300)])
add_data(db, "InstallExecuteSequence", start + [
    ("CloseApp", f"INSTALLED_AT AND NOT ({goes})", 1300), ("CleanUp", f"INSTALLED_AT AND {goes}", 1310),
    ("InstallValidate", None, 1400), ("InstallInitialize", None, 1500), ("RemoveExistingProducts", None, 1510),
    ("ProcessComponents", None, 1600), ("UnpublishFeatures", None, 1800), ("RemoveRegistryValues", None, 2600),
    ("RemoveShortcuts", None, 3200), ("RemoveFiles", None, 3500), ("InstallFiles", None, 4000),
    ("CreateShortcuts", None, 4500), ("WriteRegistryValues", None, 5000), ("RegisterUser", None, 6000),
    ("RegisterProduct", None, 6100), ("PublishFeatures", None, 6300), ("PublishProduct", None, 6400),
    ("InstallFinalize", None, 6600), ("OpenApp", "NOT Installed AND UILevel > 2", 6700),
])
db.Commit()
print(f"{out}: {os.path.getsize(out) / 1e6:.1f} MB")
