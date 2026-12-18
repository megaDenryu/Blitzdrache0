//! @contract @see 取り込みを閉じたシェーダーのモジュールが、台帳の許した 1 箇所からしか取り込まれず再輸出もされないことを確かめる。
//! 参照: `_doc/設計/クラスタ多光源と点光源の影.md`「第3段階の実装と検収の実測」

use std::path::Path;

use crate::conform::モジュールの取り込みの境界::取り込みの境界を検査する;

struct 取り込みの見本 {
    名前: &'static str,
    パス: &'static str,
    内容: &'static str,
}

fn 見本ごとに違反が1件であることを確かめる(見本一覧: &[取り込みの見本]) {
    for 見本 in 見本一覧 {
        assert_eq!(取り込みの境界を検査する(Path::new(見本.パス), 見本.内容).len(), 1, "{}", 見本.名前);
    }
}

#[test]
fn 局所光の束縛先とその記録の定義を台帳の許した1箇所以外のシェーダーがimportしたら違反として報告する() {
    見本ごとに違反が1件であることを確かめる(&[
        取り込みの見本 {
            名前: "直接光のシェーダーが束縛先を取り込む",
            パス: "shaders/direct_light_shading.slang",
            内容: "import local_light_binding;\n",
        },
        取り込みの見本 {
            名前: "布のシェーダーが束縛先を取り込む",
            パス: "shaders/cloth_shading.slang",
            内容: "import local_light_binding;\n",
        },
        取り込みの見本 {
            名前: "場面のシェーダーが記録の定義を取り込む",
            パス: "shaders/scene.slang",
            内容: "import local_light_records;\n",
        },
    ]);
}

/// @contract 再輸出は取り込みの並びを変えずに境界だけを消す。許した1箇所からでも落とす。
#[test]
fn 台帳が許した1箇所でも束縛先をexported_importで再輸出したら違反として報告する() {
    見本ごとに違反が1件であることを確かめる(&[取り込みの見本 {
        名前: "許した1箇所からの再輸出",
        パス: "shaders/local_light_shading.slang",
        内容: "__exported import local_light_binding;\n",
    }]);
}
