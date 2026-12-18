//! @purpose @explain 描画の指定の値付き引数(`--object-count` `--exposure` `--blend`)の読み取り。どの引数も、値が欠けた・数として読めない・値の型が許す範囲の外のいずれかを`描画の指定の解析Error`で返す。
//! 値の型(`描画対象数`・`露出倍率`・`アニメーションのブレンド係数`)は別のクレートが持ち、範囲の確認も型が持つ。ここは引数の文字列から型の生成までを受け持つ。

use std::slice::Iter;

use super::{アニメーションのブレンド係数, 値の引数::try_次の値を読む, 描画の指定の解析Error, 描画対象数};

pub(in crate::cli) fn try_parse描画対象数(引数: &mut Iter<String>) -> Result<描画対象数, 描画の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--object-count", 描画の指定の解析Error::描画対象数不正)?;
    let 数 = 値.parse::<u32>().map_err(|_| 描画の指定の解析Error::描画対象数不正(値.clone()))?;
    描画対象数::try_new(数).map_err(|エラー| 描画の指定の解析Error::描画対象数不正(エラー.to_string()))
}

pub(in crate::cli) fn try_parse露出倍率(引数: &mut Iter<String>) -> Result<blitz_appearance::露出倍率, 描画の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--exposure", 描画の指定の解析Error::露出不正)?;
    let 実数 = 値.parse::<f32>().map_err(|_| 描画の指定の解析Error::露出不正(値.clone()))?;
    blitz_appearance::露出倍率::try_new(実数).map_err(|エラー| 描画の指定の解析Error::露出不正(エラー.to_string()))
}

pub(in crate::cli) fn try_parseアニメーションのブレンド係数(引数: &mut Iter<String>) -> Result<アニメーションのブレンド係数, 描画の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--blend", 描画の指定の解析Error::ブレンド不正)?;
    let 実数 = 値.parse::<f32>().map_err(|_| 描画の指定の解析Error::ブレンド不正(値.clone()))?;
    アニメーションのブレンド係数::try_new(実数).map_err(|エラー| 描画の指定の解析Error::ブレンド不正(エラー.to_string()))
}
