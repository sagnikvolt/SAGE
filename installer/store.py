"""Builds the Microsoft Store package: python installer/store.py   (needs Pillow and the Windows SDK)

It is not signed: Microsoft signs it in the Store. The three values below must be the ones that Partner Center
shows for the app under Product identity.
"""
import glob, os, shutil, subprocess
from PIL import Image
from program import FULL, HERE, NAME, ROOT, build, version

IDENTITY = "SagnikKumarNath.SAGE-SagnikAdvancedGraphicsEngine"
PUBLISHER = "CN=586DF1D9-8596-4D6E-AB13-336F36A36935"
PUBLISHER_NAME = "Sagnik Kumar Nath"

# The Store wants a first number above 0 and a last one of 0: 0.1.0 becomes 1.1.0.0, and 1.2.3 becomes 1.102.3.0
major, minor, patch = map(int, version.split("."))
assert minor < 100
number = f"1.{major * 100 + minor}.{patch}.0"

MANIFEST = f"""<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
  xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
  xmlns:desktop="http://schemas.microsoft.com/appx/manifest/desktop/windows10"
  xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
  IgnorableNamespaces="uap desktop rescap">
  <Identity Name="{IDENTITY}" Publisher="{PUBLISHER}" Version="{number}" ProcessorArchitecture="x64" />
  <Properties>
    <DisplayName>{NAME} - {FULL}</DisplayName>
    <PublisherDisplayName>{PUBLISHER_NAME}</PublisherDisplayName>
    <Logo>Images\\StoreLogo.png</Logo>
  </Properties>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0" />
  </Dependencies>
  <Resources>
    <Resource Language="en-us" />
  </Resources>
  <Applications>
    <Application Id="App" Executable="sage.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="{NAME}" Description="{FULL}: animated wallpapers" BackgroundColor="transparent"
        Square150x150Logo="Images\\Square150x150Logo.png" Square44x44Logo="Images\\Square44x44Logo.png" />
      <Extensions>
        <desktop:Extension Category="windows.startupTask" Executable="sage.exe" EntryPoint="Windows.FullTrustApplication">
          <desktop:StartupTask TaskId="SageStartup" Enabled="false" DisplayName="{NAME}" />
        </desktop:Extension>
      </Extensions>
    </Application>
  </Applications>
  <Capabilities>
    <rescap:Capability Name="runFullTrust" />
  </Capabilities>
</Package>
"""

folder = os.path.join(ROOT, "target", "store")
shutil.rmtree(folder, ignore_errors=True)
files = os.path.join(folder, "files")
images = os.path.join(files, "Images")
os.makedirs(images)
shutil.copy(build(), os.path.join(files, "sage.exe"))
with open(os.path.join(files, "AppxManifest.xml"), "w", encoding="utf-8") as f:
    f.write(MANIFEST)

icon = Image.open(os.path.join(ROOT, "app.ico"))
icon = icon.ico.getimage(max(icon.ico.sizes())).convert("RGBA")


def image(name, size, part=1.0):
    inner = round(size * part)
    out = Image.new("RGBA", (size, size))
    out.paste(icon.resize((inner, inner), Image.LANCZOS), ((size - inner) // 2,) * 2)
    out.save(os.path.join(images, name + ".png"))


for scale in (100, 200):
    image(f"StoreLogo.scale-{scale}", 50 * scale // 100)
    image(f"Square44x44Logo.scale-{scale}", 44 * scale // 100)
    image(f"Square150x150Logo.scale-{scale}", 150 * scale // 100, 0.6)
for size in (16, 24, 32, 48, 256):  # for the taskbar and the Start list
    image(f"Square44x44Logo.targetsize-{size}", size)
    image(f"Square44x44Logo.targetsize-{size}_altform-unplated", size)

kits = glob.glob(r"C:\Program Files (x86)\Windows Kits\10\bin\10.*\x64")
kit = max(kits, key=lambda k: [int(n) for n in k.split("\\")[-2].split(".")])


def tool(name, *args):
    done = subprocess.run([os.path.join(kit, name), *args], capture_output=True, text=True, errors="replace")
    if done.returncode:
        raise SystemExit(done.stdout + done.stderr)


config = os.path.join(folder, "priconfig.xml")
tool("makepri.exe", "createconfig", "/cf", config, "/dq", "en-us", "/pv", "10.0.0", "/o")
tool("makepri.exe", "new", "/pr", files, "/cf", config, "/of", os.path.join(files, "resources.pri"), "/o")
out = os.path.join(HERE, f"SAGE-{version}.msix")
tool("makeappx.exe", "pack", "/d", files, "/p", out, "/o")
print(f"{out}: {os.path.getsize(out) / 1e6:.1f} MB, version {number}")
