//! @purpose @explain `--frames`と`--benchmark-frames`の読み取り。担当するのは、描画機会の数として読める非負整数を1つ読み、その引数が選ぶ起動モードの選択肢へ入れることだけである。
//! どちらの引数も値の読み方と失敗の種類(`実行の指定の解析Error::フレーム数不正`)が同じであり、違いは選ぶ選択肢だけである。

use std::slice::Iter;

use crate::cli::{値の引数::try_次の値を読む, 実行の指定の解析Error, 起動モード};

/// @explain `--frames`の値から、その描画機会の数を描いたら自動終了するスモーク実行を選ぶ。
pub(in crate::cli) fn try_parseスモーク実行の描画機会の数(引数: &mut Iter<String>) -> Result<起動モード, 実行の指定の解析Error> {
    let 描画機会の数 = try_parse描画機会の数(引数, "--frames")?;
    Ok(起動モード::スモーク実行 { 描画機会の数 })
}

/// @explain `--benchmark-frames`の値から、その描画機会の数を描いて計測するベンチ実行を選ぶ。
pub(in crate::cli) fn try_parseベンチ実行の描画機会の数(引数: &mut Iter<String>) -> Result<起動モード, 実行の指定の解析Error> {
    let 描画機会の数 = try_parse描画機会の数(引数, "--benchmark-frames")?;
    Ok(起動モード::ベンチ実行 { 描画機会の数 })
}

fn try_parse描画機会の数(引数: &mut Iter<String>, 引数名: &str) -> Result<u32, 実行の指定の解析Error> {
    let 値 = try_次の値を読む(引数, 引数名, 実行の指定の解析Error::フレーム数不正)?;
    値.parse::<u32>().map_err(|_| 実行の指定の解析Error::フレーム数不正(値.clone()))
}
