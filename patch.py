# Ubah source LeviLauncher (Apache-2.0) jadi Plus+ Client. Jalankan: python3 patch.py ll
import pathlib, re, shutil, sys

root = pathlib.Path(sys.argv[1])
app = root / "app"
main = app / "src/main"
java = main / "java/org/levimc/launcher"

def edit(path, old, new):
    s = path.read_text()
    if old not in s:
        sys.exit(f"patch gagal: '{old}' tidak ada di {path}")
    path.write_text(s.replace(old, new, 1))

def put(src, dst):
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(src, dst)

gradle = app / "build.gradle"
edit(gradle, 'applicationId "org.levimc.launcher"', 'applicationId "id.plusclient.app"')
edit(gradle, "implementation files('libs/discord_partner_sdk.aar')", "")
s = gradle.read_text().replace('"LeviLauncher Beta"', '"Plus+ Client Beta"')
gradle.write_text(re.sub(r"(mappingFileUploadEnabled|nativeSymbolUploadEnabled) true", r"\1 false", s))

for f in (main / "res").glob("values*/strings.xml"):
    f.write_text(f.read_text().replace('name="app_name">LeviLauncher<', 'name="app_name">Plus+ Client<'))

# Discord SDK tidak tersedia untuk umum, jadi diganti tiruan kosong
stub = app / "src/main/java/com/discord/socialsdk/DiscordSocialSdkInit.java"
stub.parent.mkdir(parents=True, exist_ok=True)
stub.write_text("""package com.discord.socialsdk;
public final class DiscordSocialSdkInit {
    public static void setEngineActivity(android.app.Activity activity) {}
}
""")

(app / "google-services.json").write_text("""{"project_info":{"project_number":"000000000000","project_id":"plus","storage_bucket":"plus.appspot.com"},
"client":[{"client_info":{"mobilesdk_app_id":"1:000000000000:android:0000000000000000000000",
"android_client_info":{"package_name":"id.plusclient.app"}},"oauth_client":[],
"api_key":[{"current_key":"AIzaAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}]}],"configuration_version":"1"}""")

# menu awal Plus+ dibuka setelah splash
put("PlusActivity.java", java / "ui/activities/PlusActivity.java")
edit(java / "ui/activities/SplashActivity.java", "new Intent(this, MainActivity.class)", "new Intent(this, PlusActivity.class)")
manifest = main / "AndroidManifest.xml"
edit(manifest, 'android:icon="@mipmap/ic_launcher"', 'android:icon="@drawable/plus_icon"')
edit(manifest, "<activity\n", """<activity
            android:name="org.levimc.launcher.ui.activities.PlusActivity"
            android:exported="false"
            android:screenOrientation="sensorLandscape"
            android:configChanges="keyboardHidden|orientation|screenSize" />

        <activity
""")

# tombol Main langsung meluncurkan game
activity = java / "ui/activities/MainActivity.java"
edit(activity, "            updateViewModelVersion();", """            updateViewModelVersion();
            if (getIntent().getBooleanExtra("PLUS_PLAY", false)) {
                getIntent().removeExtra("PLUS_PLAY");
                getWindow().getDecorView().postDelayed(this::launchGame, 600);
            }""")

# mod Plus+ otomatis terpasang di setiap versi Minecraft
mods = java / "core/mods/ModManager.java"
edit(mods, "modsDir.mkdirs();", """modsDir.mkdirs();
            installPlus(modsDir);""")
edit(mods, "    public synchronized void setCurrentVersion(", """    private static void installPlus(File modsDir) {
        File dir = new File(modsDir, "PlusClient");
        dir.mkdirs();
        for (String name : new String[]{"manifest.json", "libplusclient.so"}) {
            File out = new File(dir, name);
            out.setWritable(true);
            try (java.io.InputStream in = org.levimc.launcher.core.minecraft.LauncherApplication.Companion
                    .getContext().getAssets().open("plus/" + name)) {
                java.nio.file.Files.copy(in, out.toPath(), java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            } catch (java.io.IOException e) {
                android.util.Log.e("PlusClient", "Gagal memasang mod", e);
            }
        }
    }

    public synchronized void setCurrentVersion(""")

assets = main / "assets/plus"
put("manifest.json", assets / "manifest.json")
put("client/target/aarch64-linux-android/release/libplusclient.so", assets / "libplusclient.so")
put("assets/Poppins.ttf", assets / "font.ttf")
put("assets/OFL.txt", assets / "OFL.txt")
put("res/mipmap-xxxhdpi/ic_launcher.png", assets / "logo.png")
put("res/mipmap-xxxhdpi/ic_launcher.png", main / "res/drawable-xxxhdpi/plus_icon.png")
put(root / "LICENSE", assets / "LICENSE-LeviLauncher.txt")
print("patch beres")
