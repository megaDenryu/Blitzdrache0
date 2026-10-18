//! 段5で廃止した、ビュー定数に照明を仮置きしていた経路の語を、検査が書き戻しとして違反にする契約。
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段5

use std::path::Path;

use crate::conform::廃止したビュー定数の照明::ファイル1つを検査する;

#[test]
fn 段5で廃止したビュー定数の照明の語を書き戻した行は違反になる() {
    assert_eq!(ファイル1つを検査する(Path::new("shaders/scene.slang"), "struct ViewPassUniform\n").len(), 1);
}
