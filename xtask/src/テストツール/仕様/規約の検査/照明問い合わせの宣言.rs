//! @contract @see 照明問い合わせのセットの宣言を正本に閉じる取り決めを、検査が守らせる契約。
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段5の検収ゲート(iii)

use crate::conform::照明問い合わせの宣言::find自前の宣言;

#[test]
fn シーン描画や布描画が照明問い合わせのセットを自前で宣言すると違反になる() {
    let 内容 = "[[vk::binding(2, 3)]] StructuredBuffer<DirectionalLightRecord> myRecords;\n";
    assert_eq!(find自前の宣言("shaders/scene.slang", 内容).len(), 1);
}
