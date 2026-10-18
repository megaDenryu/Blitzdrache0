//! 段3で廃止した、描画対象ごとのシェーダー定数の経路の語を、検査が書き戻しとして違反にする契約。
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」

use std::path::Path;

use crate::conform::廃止した描画対象ごとのシェーダー定数::ファイル1つを検査する;

#[test]
fn 段3で廃止した描画対象ごとのシェーダー定数の語を書き戻した行は違反になる() {
    let 違反一覧 = ファイル1つを検査する(Path::new("shaders/scene.slang"), "struct ObjectUniform\n");
    assert_eq!(違反一覧.len(), 1);
}
