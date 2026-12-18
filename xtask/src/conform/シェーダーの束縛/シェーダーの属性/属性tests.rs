//! @purpose @see 束縛の属性の読み取り規則のうち、属性の消えた宣言が直前の宣言の番号を借りないことのテスト。
//! 参照: `_doc/設計/xtaskの検査器と道具の細かい仕様.md`「1. 規約の検査(cargo xtask conform)」

use super::find属性;

/// @purpose @explain 読み取った2つの数を書いた順に並べて照合する。取り違えがあれば期待値と合わなくなる。
fn 番号とセット番号を並べる(内容: &str, 変数名: &str) -> Option<(u32, u32)> {
    find属性(内容, 変数名).map(|属性| (属性.番号, 属性.セット番号))
}

#[test]
fn 直前の行が別の宣言なら属性を借りない() {
    let 内容 = "[[vk::binding(4, 3)]] TextureCube diffuseIrradianceTexture;\nSamplerState diffuseIrradianceSampler;\n";
    assert_eq!(番号とセット番号を並べる(内容, "diffuseIrradianceSampler"), None);
}
