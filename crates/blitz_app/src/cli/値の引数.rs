//! 値を伴うCLI引数(`--frames` `--benchmark-frames` `--shader-source`等)の解析。
//! 各関数は引数イテレータから次の1語を取り出し、値の欠落・解析失敗・範囲外をそれぞれ型付きエラーにする。

use std::slice::Iter;

use super::{フレームダンプの書き出し先, フレームダンプ指定, 描画対象数, 起動モード, 起動引数の解析Error};

/// 値の欠落は引数ごとに違う型付きエラーになるため、エラーの作り方を引数で受け取る。
pub(in crate::cli) fn try_次の値を読む<'引数>(引数: &mut Iter<'引数, String>, 引数名: &str, 欠落エラー: fn(String) -> 起動引数の解析Error) -> Result<&'引数 String, 起動引数の解析Error> {
    引数.next().ok_or_else(|| 欠落エラー(format!("{引数名}に値が指定されていない")))
}

pub(super) fn try_frames引数を処理する(引数: &mut Iter<String>) -> Result<起動モード, 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, "--frames", 起動引数の解析Error::フレーム数不正)?;
    let 描画機会の数 = 値.parse::<u32>().map_err(|_| 起動引数の解析Error::フレーム数不正(値.clone()))?;
    Ok(起動モード::スモーク実行 { 描画機会の数 })
}

pub(super) fn try_benchmark_frames引数を処理する(引数: &mut Iter<String>) -> Result<起動モード, 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, "--benchmark-frames", 起動引数の解析Error::フレーム数不正)?;
    let 描画機会の数 = 値.parse::<u32>().map_err(|_| 起動引数の解析Error::フレーム数不正(値.clone()))?;
    Ok(起動モード::ベンチ実行 { 描画機会の数 })
}

pub(super) fn try_scene引数を処理する(引数: &mut Iter<String>) -> Result<super::起動時シーン, 起動引数の解析Error> {
    super::起動時シーン::try_from文字列(try_次の値を読む(引数, "--scene", 起動引数の解析Error::シーン名不正)?)
}

pub(super) fn try_object_count引数を処理する(引数: &mut Iter<String>) -> Result<描画対象数, 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, "--object-count", 起動引数の解析Error::描画対象数不正)?;
    let 数 = 値.parse::<u32>().map_err(|_| 起動引数の解析Error::描画対象数不正(値.clone()))?;
    描画対象数::try_new(数).map_err(|誤り| 起動引数の解析Error::描画対象数不正(誤り.to_string()))
}

/// `--dump-frame`と`--dump-hdr-frame`と`--dump-depth-frame`は値の読み方が同じであるため、どれもこの1つが受ける。
/// どの画像を選ぶかと、既に選ばれていたときに失敗させるかは指定の型が決める。
pub(super) fn try_applyフレームダンプ引数(指定: &mut フレームダンプ指定, 引数: &mut Iter<String>, 引数名: &str) -> Result<(), 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, 引数名, 起動引数の解析Error::フレームダンプ不正)?;
    let 基準名 = フレームダンプの書き出し先::try_from起動引数(値).map_err(|理由| 起動引数の解析Error::フレームダンプ不正(format!("{引数名}: {理由}")))?;
    指定.try_apply引数(引数名, 基準名)
}

/// `--streaming-ram-limit` `--streaming-vram-limit`のバイト数を読む。予算は1バイト以上でなければ生成できないため0を拒否する。
pub(super) fn try_ストリーミング上限引数を処理する(引数: &mut Iter<String>, 引数名: &str) -> Result<u64, 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, 引数名, 起動引数の解析Error::ストリーミング上限不正)?;
    let バイト数 = 値.parse::<u64>().map_err(|_| 起動引数の解析Error::ストリーミング上限不正(format!("{引数名}: {値}")))?;
    if バイト数 == 0 {
        return Err(起動引数の解析Error::ストリーミング上限不正(format!("{引数名}は1以上でなければならない")));
    }
    Ok(バイト数)
}

pub(super) fn try_先読み半径引数を処理する(引数: &mut Iter<String>) -> Result<u8, 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, "--streaming-preload-radius", 起動引数の解析Error::先読み半径不正)?;
    let 半径 = 値.parse::<u8>().map_err(|_| 起動引数の解析Error::先読み半径不正(値.clone()))?;
    if 半径 > 16 {
        return Err(起動引数の解析Error::先読み半径不正(format!("上限16を超える: {半径}")));
    }
    Ok(半径)
}

pub(super) fn try_exposure引数を処理する(引数: &mut Iter<String>) -> Result<blitz_appearance::露出倍率, 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, "--exposure", 起動引数の解析Error::露出不正)?;
    let 実数 = 値.parse::<f32>().map_err(|_| 起動引数の解析Error::露出不正(値.clone()))?;
    blitz_appearance::露出倍率::try_new(実数).map_err(|誤り| 起動引数の解析Error::露出不正(誤り.to_string()))
}

pub(super) fn try_blend引数を処理する(引数: &mut Iter<String>) -> Result<super::アニメーションのブレンド係数, 起動引数の解析Error> {
    let 値 = try_次の値を読む(引数, "--blend", 起動引数の解析Error::ブレンド不正)?;
    let 実数 = 値.parse::<f32>().map_err(|_| 起動引数の解析Error::ブレンド不正(値.clone()))?;
    super::アニメーションのブレンド係数::try_new(実数).map_err(|誤り| 起動引数の解析Error::ブレンド不正(誤り.to_string()))
}
