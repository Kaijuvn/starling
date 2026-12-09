#!/usr/bin/env python3
from pathlib import Path
import subprocess, sys
root = Path('/workspaces/starling')
if not root.is_dir():
    sys.exit('LOI: Khong tim thay /workspaces/starling')
subprocess.run(['git','-C',str(root),'rev-parse','--is-inside-work-tree'], check=True, stdout=subprocess.DEVNULL)
folder = root / 'native-mods/ldmenu/mixins/ldmenu'
native = folder/'native.rs'
toml = folder/'horizon-mixin.toml'
helper = folder/'xray_render.rs'
if not native.exists() or not toml.exists() or helper.exists():
    sys.exit('LOI: Thieu file hoac ban xray da duoc cai; khong thay doi gi.')
for f in (native,toml):
    if subprocess.run(['git','-C',str(root),'diff','--quiet','HEAD','--',str(f.relative_to(root))]).returncode:
        sys.exit('LOI: File mod co thay doi chua commit; khong ghi de.')
s=native.read_text(); t=toml.read_text()
marker='    /// The mods menu\'s one tick: effects, then the modules.\n'
if s.count(marker)!=1 or 'id = "xray_render"' in t:
    sys.exit('LOI: Phien ban mod khong khop; khong thay doi gi.')
method='''    /// Experimental: outline the nearest selected ore already found by the scan.
    pub(crate) fn ldmenu_xray_outline(&self, draw: &mut horizon_client::world_geometry::WorldGeometry) {
        if !on(special_slot(m::SP_XRAY)) { return; }
        let Some([x, y, z]) = found() else { return; };
        let (x, y, z) = (x as f64, y as f64, z as f64);
        let p = [
            [x,y,z], [x+1.0,y,z], [x+1.0,y,z+1.0], [x,y,z+1.0],
            [x,y+1.0,z], [x+1.0,y+1.0,z], [x+1.0,y+1.0,z+1.0], [x,y+1.0,z+1.0],
        ];
        let edges = [(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)];
        let lines: Vec<_> = edges.into_iter().map(|(a,b)|
            mod_api::WorldLine::new(p[a], p[b], 0xff55ffff, 2.0, mod_api::WorldDepth::ThroughWalls)
        ).collect();
        let _ = draw.lines(&lines);
    }

'''
injection='''
# Experimental: draw a box around the nearest selected ore after the world.
[[injection]]
id = "xray_render"
kind = "HEAD"
target = "horizon_client::game::native_hooks::Game<'_>::native_render_level_stage"
helper = "xray_render.rs"
bindings = [
  { name = "game", ty = "&crate::game::Game<'_>", value = "&*self" },
  { name = "stage", ty = "mod_api::RenderLevelStage", value = "stage" },
  { name = "draw", ty = "&mut horizon_client::world_geometry::WorldGeometry", value = "&mut *draw" },
]
'''
helpertext='''// Experimental: the nearest selected ore only; uses the game's world geometry.
fn ldmenu_xray_render(game: &crate::game::Game<'_>, stage: mod_api::RenderLevelStage, draw: &mut horizon_client::world_geometry::WorldGeometry) {
    if stage == mod_api::RenderLevelStage::AfterLevel {
        game.ldmenu_xray_outline(draw);
    }
}
'''
# Validate the resulting TOML before writing anything.
try:
    import tomllib
    tomllib.loads(t+injection)
except ImportError:
    sys.exit('LOI: Can Python 3.11 tro len.')
new = s.replace(marker, method+marker, 1)
native.write_text(new); toml.write_text(t+injection); helper.write_text(helpertext)
print('DA TAO X-RAY THU NGHIEM: chi ve quang gan nhat. Auto Mine chua sua.')
print('Hay build thu va xem log neu loi; chua duoc kiem thu trong game.')
