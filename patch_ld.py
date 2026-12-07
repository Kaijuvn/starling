#!/usr/bin/env python3
"""Rebrand Starling 0.9.0 -> LD Launcher (com.lydung.ld) + smooth-first mobile defaults.

Run from anywhere:  python3 patch_ld.py
Every edit is an exact (old -> new) replacement with an assert: if upstream text
moves, this fails loudly instead of silently skipping. Prints a report and writes
ld_patch_manifest.txt (list of touched files) for the patch bundle.
"""
from pathlib import Path
import sys

ROOT = Path("/home/user/starling/src/starling-0.9.0")
TOUCHED: list[str] = []


def edit(rel: str, old: str, new: str, count: int = 1) -> None:
    p = ROOT / rel
    s = p.read_text(encoding="utf-8")
    found = s.count(old)
    if found == 0 and new in s:
        print(f" SKIP {rel}: already applied ({new[:60]!r})")
        if rel not in TOUCHED:
            TOUCHED.append(rel)
        return
    assert found == count, f"{rel}: expected {count}x of {old[:70]!r}, found {found}"
    p.write_text(s.replace(old, new), encoding="utf-8")
    if rel not in TOUCHED:
        TOUCHED.append(rel)
    print(f"  OK  {rel}: {old[:60]!r} -> {new[:60]!r}")


print("== 1. APK identity ==")
edit("packaging/android/build_apk.py",
     'APPLICATION_ID = "io.github.juanluci.starling"',
     'APPLICATION_ID = "com.lydung.ld"')
edit("packaging/android/build_apk.py",
     'LABEL = "Starling"',
     'LABEL = "LD Launcher"')
edit("packaging/android/build_apk.py",
     'VERSION_NAME = "0.9.0"\nVERSION_CODE = 14',
     'VERSION_NAME = "1.0.0"\nVERSION_CODE = 1')

print("== 2. Java layer (folder name, notifications, clipboard) ==")
edit("packaging/android/java/io/github/juanluci/starling/StarlingActivity.java",
     '"StarlingPreview" : "Starling";',
     '"LDLauncherPreview" : "LDLauncher";')
edit("packaging/android/java/io/github/juanluci/starling/StarlingActivity.java",
     'ClipData.newPlainText("Starling", text)',
     'ClipData.newPlainText("LD Launcher", text)')
edit("packaging/android/java/io/github/juanluci/starling/WorkService.java",
     '.setContentTitle("Starling")',
     '.setContentTitle("LD Launcher")')

print("== 3. Android resources ==")
edit("packaging/android/res/values/folders.xml",
     "choose Starling in its menu",
     "choose LD Launcher in its menu")
edit("packaging/android/res/values/diagnostics.xml",
     "Starling did not finish starting last time.",
     "LD Launcher did not finish starting last time.")
edit("packaging/android/res/values/diagnostics.xml",
     "Starling starts with %1$s next time.",
     "LD Launcher starts with %1$s next time.")

print("== 4. Rust user-visible strings ==")
edit("crates/horizon-client/src/android_control_theme.rs",
     'BOOT_TEXT, "Starling")', 'BOOT_TEXT, "LD Launcher")')
edit("crates/horizon-client/src/ha_launcher/launcher_pages.rs",
     'my3_text(), "Starling")', 'my3_text(), "LD Launcher")')
edit("crates/horizon-client/src/ha_launcher/launcher.rs",
     '.with_title("Starling")', '.with_title("LD Launcher")')
edit("crates/horizon-client/src/ui_theme.rs",
     '("Starling", "Minecraft on Android, in Rust")',
     '("LD Launcher", "Minecraft on Android, in Rust")')
edit("crates/horizon-client/src/ui_theme.rs",
     'color::text(), "Starling")', 'color::text(), "LD Launcher")', count=2)
edit("crates/horizon-client/src/android.rs",
     '"Starting Starling again…"', '"Starting LD Launcher again…"')

# Storage paths shown on the pack screens must match StarlingActivity.sharedFolder.
ps = "crates/horizon-client-render/src/pack_screen.rs"
edit(ps, '"/storage/emulated/0/Starling"', '"/storage/emulated/0/LDLauncher"')
edit(ps, '"Put packs in Starling/resourcepacks"', '"Put packs in LDLauncher/resourcepacks"')
edit(ps, '"/storage/emulated/0/StarlingPreview"', '"/storage/emulated/0/LDLauncherPreview"', count=2)
edit(ps, '"Put packs in StarlingPreview/resourcepacks"',
     '"Put packs in LDLauncherPreview/resourcepacks"')
edit(ps, '"Put data packs in StarlingPreview/datapacks, mods in StarlingPreview/horizon-mods"',
     '"Put data packs in LDLauncherPreview/datapacks, mods in LDLauncherPreview/horizon-mods"')
edit(ps, '"/storage/emulated/10/Starling"', '"/storage/emulated/10/LDLauncher"')
edit(ps, '"Put packs in /storage/emulated/10/Starling/resourcepacks"',
     '"Put packs in /storage/emulated/10/LDLauncher/resourcepacks"')

edit("crates/horizon-client-render/src/gpu_drivers.rs",
     "so Starling started with the system driver.",
     "so LD Launcher started with the system driver.")
edit("crates/horizon-client-render/src/gpu_drivers.rs",
     "custom GPU drivers need Starling on an ARM64 phone",
     "custom GPU drivers need LD Launcher on an ARM64 phone")
edit("crates/horizon-client-render/src/shader_ui.rs",
     "from Starling's catalog.", "from LD Launcher's catalog.")
edit("crates/horizon-client-render/src/options_ui.rs",
     '"Now: Starling 0.8.0 from the APK, without native mods."',
     '"Now: LD Launcher 1.0.0 from the APK, without native mods."')
edit("crates/horizon-client/src/starling_store.rs",
     "is newer than this Starling", "is newer than this LD Launcher")
edit("crates/starling-account/src/lib.rs",
     "Microsoft refused Starling's app registration (client ID).",
     "Microsoft refused LD Launcher's app registration (client ID).")
edit("crates/starling-account/src/lib.rs",
     "The Minecraft services refused Starling: its app is not approved by Mojang.",
     "The Minecraft services refused LD Launcher: its app is not approved by Mojang.")
edit("crates/starling-account/src/java.rs",
     "is not the file Starling expects", "is not the file LD Launcher expects")
edit("crates/horizon-mod-host/src/loading.rs",
     "which Starling no longer runs; left out",
     "which LD Launcher no longer runs; left out")
edit("crates/horizon-mod-host/src/loading.rs",
     "WebAssembly mods no longer run in Starling:",
     "WebAssembly mods no longer run in LD Launcher:")

print("== 5. Theme accent -> neon violet (Android splash reads this palette) ==")
edit("crates/horizon-theme/src/lib.rs", "accent: 0x9a86ff,", "accent: 0xa855f7,", count=2)

print("== 6. Smooth-first mobile defaults (apply_mobile_defaults) ==")
edit("crates/horizon-client-render/src/graphics.rs",
     """    s.render_distance = match tier {
        Tier::High => 10,
        Tier::Mid => 8,
        Tier::Low => 6,
    };
    s.simulation_distance = if high { 8 } else { 6 };""",
     """    // LD Launcher: smooth first — shorter view distances than Starling's.
    s.render_distance = match tier {
        Tier::High => 8,
        Tier::Mid => 6,
        Tier::Low => 4,
    };
    s.simulation_distance = if high { 6 } else { 4 };""")
edit("crates/horizon-client-render/src/graphics.rs",
     """    g.leaf_culling = LeafCullingMode::Hidden;
}""",
     """    g.leaf_culling = LeafCullingMode::Hidden;
    // LD Launcher: skip drawing entities and particles the world hides (worker thread),
    // and spread section uploads over frames so exploring does not spike a frame.
    g.entity_culling = EntityCullingMode::Asynchronous;
    g.particle_culling = ParticleCullingMode::Asynchronous;
    g.chunk_updates = if high { 4 } else { 2 };
}""")

print("== 7. No upstream update prompt (an LD build must not offer Starling) ==")
edit("crates/horizon-client/src/starling_releases.rs",
     'pub const REPOSITORIES: [&str; 2] = ["starling-client/starling", "JuanLuci/starling"];',
     'pub const REPOSITORIES: [&str; 0] = []; // LD Launcher: no upstream update prompt')

(ROOT.parent.parent / "ld_patch_manifest.txt").write_text(
    "\n".join(TOUCHED) + "\n", encoding="utf-8")
print(f"\nDONE — {len(TOUCHED)} files touched; manifest at /home/user/starling/ld_patch_manifest.txt")
