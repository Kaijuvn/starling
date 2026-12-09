#!/usr/bin/env bash
set -euo pipefail
cd /workspaces/starling
file=native-mods/ldmenu/mixins/ldmenu/native.rs
[ "$(git branch --show-current)" = starling ] || { echo 'LOI: Khong o nhanh starling'; exit 1; }
git diff --quiet -- "$file" && git diff --cached --quiet -- "$file" || { echo 'LOI: native.rs co thay doi chua luu. Khong ghi de.'; exit 1; }
python3 - "$file" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1])
s = p.read_text()
a = 'if on(special_slot(m::SP_TOTEM)) && ticks % 10 == 0 {'
b = 'if on(special_slot(m::SP_TOTEM)) {'
if s.count(a) != 1:
    raise SystemExit('LOI: Khong tim thay dung doan Auto Totem cu. Khong sua file.')
p.write_text(s.replace(a, b, 1))
print('DA SUA: Auto Totem kiem tra moi tick')
PY
git add -- "$file"
git commit --only -m 'Check auto totem every tick' -- "$file"
git push origin starling
echo 'DA PUSH. Chay Actions > ld-apk de build APK.'
