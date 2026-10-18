//! 取り込みを閉じたシェーダーのモジュールが、台帳の許した 1 箇所からしか取り込まれず再輸出もされないことを確かめる。
//! 参照: `_doc/設計/クラスタ多光源と点光源の影.md`「第3段階の実装と検収の実測」

use std::path::Path;

use crate::conform::モジュールの取り込みの境界::取り込みの境界を検査する;

fn 違反の数(パス: &str, 内容: &str) -> usize {
    取り込みの境界を検査する(Path::new(パス), 内容).len()
}

#[test]
fn 局所光の束縛先とその記録の定義を台帳の許した_1_箇所以外のシェーダーが_import_したら違反として報告する() {
    assert_eq!(違反の数("shaders/direct_light_shading.slang", "import local_light_binding;\n"), 1);
    assert_eq!(違反の数("shaders/cloth_shading.slang", "import local_light_binding;\n"), 1);
    assert_eq!(違反の数("shaders/scene.slang", "import local_light_records;\n"), 1);
}

/// 再輸出は取り込みの並びを変えずに境界だけを消す。許した1箇所からでも落とす。
#[test]
fn 台帳が許した_1_箇所でも束縛先を_exported_import_で再輸出したら違反として報告する() {
    assert_eq!(違反の数("shaders/local_light_shading.slang", "__exported import local_light_binding;\n"), 1);
}
