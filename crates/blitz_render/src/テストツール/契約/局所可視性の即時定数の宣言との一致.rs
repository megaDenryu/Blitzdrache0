//! 局所可視性のシェーダーの即時定数の宣言が、CPU側の即時定数の並びに一致することの回帰テスト。映し方は即時定数でなく特殊化定数で運ぶ。
//! `局所可視性の即時定数のバイト並び`はCPU側のバイト列の欄の位置を固定し、この回帰テストはシェーダー側の宣言が同じ位置に同じ型の欄を置くことを固定する。
//! 両方が揃って初めて、遮蔽の半径やぼかしの窓を別の欄として読む食い違いと、範囲の長さとシェーダーが数える構造体の大きさの食い違いが、絵に出る前に落ちる。
//!
//! 共有の読み取り`シェーダー構造体の並び`は2成分の型と入れ子の構造体を扱わないため、この2つの構造体に現れる型の大きさだけをここで数える。
//! 即時定数の宣言はどの欄も自分の大きさの境界に載るため、宣言の順に前から詰めた位置がそのまま開始位置になる。
//! 参照: `crate::vulkan::局所可視性の資源def::setting`

use crate::vulkan::局所可視性の資源def::setting::即時定数バイト数;

const 即時定数の原文: &str = include_str!("../../../../../shaders/local_visibility_setting.slang");
const 射影の原文: &str = include_str!("../../../../../shaders/local_visibility_projection_kind.slang");

/// シェーダーの宣言の1欄。型の名前・欄の名前・構造体の先頭からの開始位置である。
#[derive(Debug, PartialEq)]
struct 宣言の欄 {
    型: String,
    名前: String,
    開始位置: usize,
}

/// シェーダーの構造体1つの宣言の並び。欄を宣言の順に並べたものと、構造体全体のバイト数である。
struct 宣言の並び {
    欄一覧: Vec<宣言の欄>,
    バイト数: usize,
}

/// 構造体の宣言を読み、欄を宣言の順に並べる。行末のコメントは読まない。
fn 欄の並びを読む(原文: &str, 構造体名: &str) -> 宣言の並び {
    let 宣言 = format!("struct {構造体名}");
    let 行一覧 = 原文.lines().map(str::trim).skip_while(|行| *行 != 宣言).skip(1);
    let mut 欄一覧 = Vec::new();
    let mut 位置 = 0usize;
    for 行 in 行一覧 {
        let 中身 = 行.split("//").next().unwrap_or("").trim();
        if 中身 == "{" || 中身.is_empty() {
            continue;
        }
        if 中身 == "};" {
            return 宣言の並び { 欄一覧, バイト数: 位置 };
        }
        let 語一覧: Vec<&str> = 中身.trim_end_matches(';').split_whitespace().collect();
        let [型, 名前] = 語一覧.as_slice() else { panic!("{構造体名}の欄として読めない行: {行}") };
        欄一覧.push(宣言の欄 {
            型: (*型).to_string(),
            名前: (*名前).to_string(),
            開始位置: 位置,
        });
        位置 += 型のバイト数(型);
    }
    panic!("{構造体名}の宣言が見つからないか閉じていない")
}

fn 型のバイト数(型: &str) -> usize {
    match 型 {
        "float" | "uint" => 4,
        "float2" | "uint2" => 8,
        "LocalVisibilityProjectionConstants" => 欄の並びを読む(射影の原文, "LocalVisibilityProjectionConstants").バイト数,
        その他 => panic!("即時定数の宣言に、大きさを数えない型{その他}が現れた"),
    }
}

fn 欄の一覧(期待: &[(&str, &str, usize)]) -> Vec<宣言の欄> {
    期待
        .iter()
        .map(|(型, 名前, 開始位置)| 宣言の欄 {
            型: (*型).to_string(),
            名前: (*名前).to_string(),
            開始位置: *開始位置,
        })
        .collect()
}

/// 局所可視性のシェーダーの構造体1つの宣言と、CPU側の欄の一覧(型・名前・開始位置)とバイト数。
struct 局所可視性の宣言の見本 {
    名前: &'static str,
    原文: &'static str,
    構造体名: &'static str,
    欄一覧: &'static [(&'static str, &'static str, usize)],
    バイト数: usize,
}

/// 即時定数の見本の欄一覧に映し方の番号が無いことが、映し方を即時定数でなく特殊化定数で運ぶ約束を固定する。
#[rustfmt::skip]
fn 局所可視性の宣言の見本一覧() -> [局所可視性の宣言の見本; 2] {
    [
        局所可視性の宣言の見本 { 名前: "射影の量", 原文: 射影の原文, 構造体名: "LocalVisibilityProjectionConstants", 欄一覧: &[("float", "nearClip", 0), ("float", "farClip", 4), ("float", "ndcToVerticalScale", 8), ("float", "aspectRatio", 12), ("float2", "pixelJitterNdc", 16)], バイト数: 24 },
        局所可視性の宣言の見本 { 名前: "即時定数", 原文: 即時定数の原文, 構造体名: "LocalVisibilitySetting", 欄一覧: &[("LocalVisibilityProjectionConstants", "projectionConstants", 0), ("uint2", "extent", 24), ("float", "occlusionRadius", 32), ("float", "depthBiasScale", 36), ("float", "falloffHoldScale", 40), ("float", "falloffEndScale", 44), ("uint", "sampleCount", 48), ("float", "occlusionSameSurfaceTolerance", 52), ("uint", "blurPixelRadius", 56), ("float", "blurSameSurfaceTolerance", 60)], バイト数: 即時定数のバイト数() },
    ]
}

fn 即時定数のバイト数() -> usize {
    usize::try_from(即時定数バイト数).unwrap_or_else(|エラー| panic!("即時定数のバイト数がusizeに収まらない: {エラー}"))
}

#[test]
fn 局所可視性のシェーダーの宣言はcpu側と同じ並びである() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 局所可視性の宣言の見本一覧() {
        let 並び = 欄の並びを読む(見本.原文, 見本.構造体名);
        let 期待 = 欄の一覧(見本.欄一覧);
        if 並び.欄一覧 != 期待 {
            失敗一覧.push(format!("見本「{}」: 欄の一覧{:?}が期待{期待:?}と食い違う", 見本.名前, 並び.欄一覧));
        }
        if 並び.バイト数 != 見本.バイト数 {
            失敗一覧.push(format!("見本「{}」: バイト数{}が期待{}と食い違う", 見本.名前, 並び.バイト数, 見本.バイト数));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
