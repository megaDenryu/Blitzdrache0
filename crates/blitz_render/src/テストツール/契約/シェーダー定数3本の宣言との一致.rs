//! @purpose @coupled @see シェーダー側の宣言とCPU側のバイト詰めが同じ順であることの回帰テスト。slangの原文を読み、
//! 各フィールドの開始位置と全体のバイト長をCPU側と突き合わせる。
//! 2つのファイルはコメントでしか結ばれておらず、片方だけを直した食い違いは走らせても絵に出ないため、ここが機械的に見る。
//! 参照: `crate::vulkan::uniform`

use super::シェーダー定数のバイト並びtest準備::{欄の開始位置, 読み取る一つ, 開始位置の食い違い};
use crate::vulkan::uniform::{ビュー定数のバイト列, 多段影定数のバイト列, 空パス定数のバイト列};

const ビュー定数の原文: &str = include_str!("../../../../../shaders/view_uniform.slang");
const 多段影定数の原文: &str = include_str!("../../../../../shaders/cascade_shadow_uniform.slang");
const 空パス定数の原文: &str = include_str!("../../../../../shaders/sky_pass_uniform.slang");

/// @explain シェーダー定数1本の宣言と、CPU側のバイト長と欄の開始位置。
struct シェーダー定数の宣言の見本 {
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
fn シェーダー定数の宣言の見本一覧() -> [シェーダー定数の宣言の見本; 3] {
    // @explain 欄の一覧を'staticの参照にするため、定数の項目の中で組む。
    const 一覧: [シェーダー定数の宣言の見本; 3] = [
        シェーダー定数の宣言の見本 { 名前: "ビュー定数", 原文: ビュー定数の原文, 構造体名: "ViewUniform", バイト長: ビュー定数のバイト列::バイト長, 欄一覧: &[欄("viewProjection", 0), 欄("cameraRelativePosition", 64), 欄("cameraForward", 80), 欄("projectionKind", 92), 欄("previousViewProjection", 96), 欄("pixelJitter", 160)] },
        シェーダー定数の宣言の見本 { 名前: "多段影定数", 原文: 多段影定数の原文, 構造体名: "CascadeShadowUniform", バイト長: 多段影定数のバイト列::バイト長, 欄一覧: &[欄("cascadeLightViewProjection", 0), 欄("cascadeSplitDepths", 256), 欄("cascadeTransitionWidths", 272), 欄("cascadeDebugAndTexelSize", 288)] },
        シェーダー定数の宣言の見本 { 名前: "空パス定数", 原文: 空パス定数の原文, 構造体名: "SkyPassUniform", バイト長: 空パス定数のバイト列::バイト長, 欄一覧: &[欄("inverseViewProjection", 0), 欄("nightSkyRadianceAndSunCos", 64), 欄("sunDirectionAndObserverAltitude", 80), 欄("sunDiskRadianceAndSunIrradiance", 96)] },
    ];
    一覧
}

#[test]
fn シェーダー定数の宣言がcpu側と同じ並びである() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in シェーダー定数の宣言の見本一覧() {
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

/// @coupled @contract CPU側は映し方の番号を符号なし整数の4バイトで書くため、シェーダーの欄も`uint`でなければ値が化ける。
#[test]
fn ビュー定数の映し方の番号はuintの欄である() {
    assert!(ビュー定数の原文.lines().any(|行| 行.trim() == "uint projectionKind;"), "映し方の番号はuintの欄でなければならない");
}
