//! @purpose @contract @see 多段シャドウの計算コストを測るための起動指定と、その引数の解析。
//! 触れる引数は`--shadow-resolution`・`--caster-margin`・`--max-shadow-distance`・`--shadow-caster-range`の4つであり、
//! 既定値は本番の多段設定と同じ値を指す。
//!
//! この一群を計測専用と呼ぶのは、指定を1つも与えない実行が既定の多段設定と1ビットも違わないからである。
//! シャドウマップの一辺は本番ではコンパイル時に決まっていた値であり、律速の切り分け(距離区分ごとの計算コストが
//! ラスタライズ画素と添付処理の量に支配されるのか頂点処理量に支配されるのか)は、この1軸を振らないと測れない。
//! 参照: `_doc/設計/空と日照と遠距離シャドウ.md`「シャドウ性能の是正(フェーズ2性能課題、2026-08-03着手)」

use std::slice::Iter;

use blitz_engine::影の視距離;
use blitz_math::メートル;
use blitz_render::cascade::影の一辺解像度;

use super::値の引数::try_次の値を読む;
use super::描画の指定の解析Error;

/// @explain @contract @purpose 多段シャドウの計算コストを測るための起動指定。指定を1つも与えない実行は既定の多段設定と1ビットも違わない。
///
/// - `キャスター余白`: `--caster-margin <メートル>`で選ぶ。`None`なら世界の多段設定の余白のままである。余白は正射影のZ範囲へ入って距離区分の光空間直方体の区間を延ばすため、縮めるとカリング候補が直接減る。
/// - `最大影距離`: `--max-shadow-distance <メートル>`で選ぶ。`None`なら世界の多段影の設定の距離のままである。この値は距離区分3の候補数だけでなく4区分の分割深度・正射影幅・世界メートル毎テクセルをすべて変え、受影可能な最遠距離そのものを縮める(段S2-1の品質の選択αの計測)。
/// - `明示境界を使わない`: `--no-explicit-shadow-bands`で真になる。大規模世界でも明示境界へ移らず実用分割のまま走る。再配分の前後を同じバイナリで撮り比べるために置く。作業ツリーを分けて撮ると、比べている差に再配分以外のコミットの差が混ざる。
#[derive(Default)]
pub(crate) struct シャドウ計測起動設定 {
    pub(crate) 一辺解像度: Option<影の一辺解像度>, // --shadow-resolution <テクセル数>。Noneなら世界の多段設定の解像度(本番は2048)のままである
    pub(crate) キャスター余白: Option<メートル>,   // --caster-margin <メートル>
    pub(crate) 最大影距離: Option<メートル>,       // --max-shadow-distance <メートル>
    pub(crate) 影の視距離: Option<影の視距離>,     // --shadow-caster-range <メートル>。Noneなら切断を1回も評価しない(段S2-1の品質の選択βの計測)
    pub(crate) 明示境界を使わない: bool,           // --no-explicit-shadow-bands
}

/// @explain `--shadow-resolution <テクセル数>`の値を読む。2の冪と範囲の検査は値オブジェクトが持つため、ここは数の解釈だけを行う。
pub(super) fn try_shadow_resolution引数を処理する(引数: &mut Iter<String>) -> Result<影の一辺解像度, 描画の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--shadow-resolution", 描画の指定の解析Error::影の一辺解像度不正)?;
    let テクセル数 = 値.parse::<u32>().map_err(|_| 描画の指定の解析Error::影の一辺解像度不正(値.clone()))?;
    影の一辺解像度::try_new(テクセル数).map_err(|エラー| 描画の指定の解析Error::影の一辺解像度不正(format!("{値}: {エラー}")))
}

/// @explain @contract @purpose `--max-shadow-distance <メートル>`の値を読む。正の有限であることは多段設定の`try_with最大影距離`が不変条件として持つが、
/// 起動指定は外から来る値であるため、境界であるここで拒んで型付きエラーにする(中で拒むと回復可能な入力エラーが停止になる)。
pub(super) fn try_max_shadow_distance引数を処理する(引数: &mut Iter<String>) -> Result<メートル, 描画の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--max-shadow-distance", 描画の指定の解析Error::最大影距離不正)?;
    let 長さ = 値.parse::<f32>().map_err(|_| 描画の指定の解析Error::最大影距離不正(値.clone()))?;
    if !長さ.is_finite() || 長さ <= 0.0 {
        return Err(描画の指定の解析Error::最大影距離不正(format!("有限かつ正でない: {値}")));
    }
    Ok(メートル::new(長さ))
}

/// @explain `--shadow-caster-range <メートル>`の値を読む。正の有限であることは値オブジェクトが検査するため、ここは数の解釈と語の翻訳だけを行う。
pub(super) fn try_shadow_caster_range引数を処理する(引数: &mut Iter<String>) -> Result<影の視距離, 描画の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--shadow-caster-range", 描画の指定の解析Error::影の視距離不正)?;
    let 長さ = 値.parse::<f32>().map_err(|_| 描画の指定の解析Error::影の視距離不正(値.clone()))?;
    let 長さ = メートル::try_new(長さ).map_err(|エラー| 描画の指定の解析Error::影の視距離不正(format!("{値}: {エラー}")))?;
    影の視距離::try_new(長さ).map_err(|エラー| 描画の指定の解析Error::影の視距離不正(format!("{値}: {エラー}")))
}

/// @contract @purpose `--caster-margin <メートル>`の値を読む。0を許すのは、余白の寄与そのものを消した対照の計測が必要であるためである。
pub(super) fn try_caster_margin引数を処理する(引数: &mut Iter<String>) -> Result<メートル, 描画の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--caster-margin", 描画の指定の解析Error::キャスター余白不正)?;
    let 長さ = 値.parse::<f32>().map_err(|_| 描画の指定の解析Error::キャスター余白不正(値.clone()))?;
    if !長さ.is_finite() || 長さ < 0.0 {
        return Err(描画の指定の解析Error::キャスター余白不正(format!("有限かつ0以上でない: {値}")));
    }
    Ok(メートル::new(長さ))
}
