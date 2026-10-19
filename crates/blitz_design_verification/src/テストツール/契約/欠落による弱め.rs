//! 証明が見つかった答えのうち、残り不在に由来する答えだけが欠落と割れと衝突で未決定になることを確かめる。
//! 参照: `_doc/設計/エンジンのAPI/blitz_design_verificationのAPI.md`「3.3 構造の検証で断定できる条件」

#[path = "欠落による弱め/欠落による弱めの材料test準備.rs"]
mod 欠落による弱めの材料test準備;
#[path = "欠落による弱め/欠落による弱めの見本test準備.rs"]
mod 欠落による弱めの見本test準備;

#[test]
fn 見つかった証明は残り不在に由来する答えだけが欠落と割れと衝突で未決定になる() {
    let 失敗一覧: Vec<String> = 欠落による弱めの見本test準備::見本一覧().into_iter().filter_map(|(名前, 判定)| 判定().err().map(|理由| format!("見本「{名前}」: {理由}"))).collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
