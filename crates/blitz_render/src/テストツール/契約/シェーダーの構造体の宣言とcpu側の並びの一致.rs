//! @purpose @coupled @explain シェーダー側の宣言とCPU側のバイト詰めが同じ順であることの検査。slangの原文を読み、
//! 各フィールドの開始位置と全体のバイト長を各レイアウトの検査が固定した数値と突き合わせる。
//! 2つのファイルはコメントでしか結ばれておらず、片方だけを直した食い違いは走らせても絵に出ないため、ここが機械的に見る。
//!
//! 値の形の宣言だけを持つ2つのモジュールを読む。束縛の宣言と分かれているのは、選別のコンピュートがset3を1つも束縛せずに同じ形を読むためである。
//! 形が2つに分かれているのは、材質のシェーダーが読んでよいヘッダと方向光レコードを、局所光とクラスタの内側から離すためである。

use super::シェーダー定数のバイト並びtest準備::{欄の開始位置, 読み取る一つ, 開始位置の食い違い};
use crate::vulkan::照明問い合わせ資源::{ヘッダのバイト列, 局所光のバイト列, 方向光のバイト列};

const 照明問い合わせの原文: &str = include_str!("../../../../../shaders/lighting_query_records.slang");
const 局所光の原文: &str = include_str!("../../../../../shaders/local_light_records.slang");

/// @explain 照明問い合わせのレコード1つの宣言と、CPU側のバイト長と欄の開始位置。
struct 照明問い合わせのレコードの見本 {
    名前: &'static str,
    原文: &'static str,
    構造体名: &'static str,
    バイト長: usize,
    欄一覧: &'static [欄の開始位置],
}

const fn 欄(名前: &'static str, 開始位置: usize) -> 欄の開始位置 {
    欄の開始位置 { 名前, 開始位置 }
}

#[rustfmt::skip]
fn 照明問い合わせのレコードの見本一覧() -> [照明問い合わせのレコードの見本; 3] {
    // @explain 欄の一覧を'staticの参照にするため、定数の項目の中で組む。
    const 一覧: [照明問い合わせのレコードの見本; 3] = [
        照明問い合わせのレコードの見本 { 名前: "ヘッダ", 原文: 照明問い合わせの原文, 構造体名: "LightingQueryHeader", バイト長: ヘッダのバイト列::バイト長, 欄一覧: &[欄("directionalLightCount", 0), 欄("localLightCount", 4), 欄("lightingEnabled", 8), 欄("constantIndirectFactor", 12), 欄("sunDirection", 16), 欄("clusterGridDivisionsAndProjection", 32), 欄("clusterScreenPixelExtent", 48), 欄("clusterDepthRangeAndNdcToViewScale", 64)] },
        照明問い合わせのレコードの見本 { 名前: "方向光レコード", 原文: 照明問い合わせの原文, 構造体名: "DirectionalLightRecord", バイト長: 方向光のバイト列::バイト長, 欄一覧: &[欄("directionToLightAndIntensity", 0), 欄("color", 16), 欄("visibility", 32)] },
        照明問い合わせのレコードの見本 { 名前: "局所光レコード", 原文: 局所光の原文, 構造体名: "LocalLightRecord", バイト長: 局所光のバイト列::バイト長, 欄一覧: &[欄("cameraRelativePosition", 0), 欄("colorAndIntensity", 16), 欄("kind", 32), 欄("influenceRadius", 48), 欄("hasShadow", 52), 欄("shadowResourceIndex", 56), 欄("unusedLocalLightSlot", 60)] },
    ];
    一覧
}

#[test]
fn 照明問い合わせのレコードの宣言がcpu側と同じ並びである() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 照明問い合わせのレコードの見本一覧() {
        let 並び = 読み取る一つ(見本.原文, 見本.構造体名);
        if 並び.バイト長 != 見本.バイト長 {
            失敗一覧.push(format!("見本「{}」: バイト長{}がCPU側の{}と食い違う", 見本.名前, 並び.バイト長, 見本.バイト長));
        }
        for 食い違い in 開始位置の食い違い(&並び, 見本.欄一覧) {
            失敗一覧.push(format!("見本「{}」: {食い違い}", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
