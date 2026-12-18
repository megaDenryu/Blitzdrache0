//! @explain @purpose @see 材質テクスチャ表を添字で参照する全部へ、最終SPIR-Vの中で非一様の装飾が付いていることを検査する。
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段4bの検収ゲート(i)
//!
//! 原文の`NonUniformResourceIndex`は上流の最適化や書き換えで落ちうるため、埋め込み済みのSPIR-Vそのものを見る。
//! 照明問い合わせ契約ごとに画素段が分かれるため、走査は両方の画素段へ掛ける。表を読む工程は
//! `shaders/scene_surface.slang`の1つを共有するが、装飾が最終SPIR-Vまで残るかはエントリごとに検査する。

use blitz_shader_spirv::シーン描画;

use super::シェーダーの装飾test準備::材質テクスチャ表の非一様な参照の集計::try_集計する;

// @coupled 材質テクスチャ表の変数名。`shaders/scene_surface.slang`の宣言が正本である。
const 材質テクスチャ表の変数名: &str = "materialTextures";

#[test]
fn 材質テクスチャ表への参照はすべて非一様な添字として装飾される() {
    let 失敗: Vec<String> = [見本を検査する("定数近似の画素段", &シーン描画::画素段SPIRV), 見本を検査する("遠方環境の画素段", &シーン描画::遠方環境の画素段SPIRV)]
        .into_iter()
        .flatten()
        .collect();
    assert!(失敗.is_empty(), "{}", 失敗.join("\n"));
}

// @explain 1つの見本の全参照へ装飾が付くかを検査する。違えば、見本の名前を付けた失敗の文を返す。
fn 見本を検査する(名前: &str, spirv: &blitz_shader_spirv::画素段のSPIRV) -> Option<String> {
    let 集計 = match try_集計する(spirv.バイト列(), 材質テクスチャ表の変数名) {
        Ok(集計) => 集計,
        Err(エラー) => return Some(format!("{名前}: SPIR-Vを読めない: {エラー}")),
    };
    if 集計.参照件数 == 0 {
        return Some(format!("{名前}: 材質テクスチャ表を参照するアクセス連鎖が1件も無い"));
    }
    (集計.非一様装飾付きの件数 != 集計.参照件数).then(|| format!("{名前}: 材質テクスチャ表への参照{}件のうち非一様の装飾が付いたのは{}件だった", 集計.参照件数, 集計.非一様装飾付きの件数))
}
