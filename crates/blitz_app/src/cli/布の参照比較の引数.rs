//! @explain @contract 布のXPBDの参照比較を選ぶ引数(`--cloth-xpbd-reference` `--cloth-xpbd-reference-below-floor` `--cloth-xpbd-reference-bending` `--cloth-xpbd-reference-shape`)の解析。
//! 方式を選ぶ2つは布の作り方を参照比較にし、曲げのコンプライアンスと題材の形の2つは既に参照比較になっている布の作り方へ値を与える。
//! 後者を方式より前に置いた指定は、どの題材へ与えるかが無いため型付きの失敗にする(黙って読み捨てない)。

use std::slice::Iter;

use super::値の引数::try_次の値を読む;
use super::参照比較の題材の形の引数::try_parse参照比較の題材の形;
use super::{参照比較の床の下の固定点, 参照比較の題材の形, 布のコンプライアンス指定, 布の作り方, 布の参照比較の指定の解析Error, 布の曲げのコンプライアンス指定};

/// @explain `--cloth-xpbd-reference <コンプライアンス>`と`--cloth-xpbd-reference-below-floor <コンプライアンス>`。布をXPBDの参照比較の方式で生成し、
/// 構造とせん断へ同じコンプライアンスを与える。後者は目標が床の下にある世界固定点を1本持つ題材を選ぶ。
pub(super) fn try_布のxpbd参照比較の引数を処理する(引数: &mut Iter<String>, 引数名: &str, 床の下の固定点: 参照比較の床の下の固定点) -> Result<布の作り方, 布の参照比較の指定の解析Error> {
    let 値 = try_次の値を読む(引数, 引数名, 布の参照比較の指定の解析Error::布のコンプライアンス不正)?;
    Ok(布の作り方::XPBD参照比較 {
        コンプライアンス: try_parse布のコンプライアンス指定(値)?,
        床の下の固定点,
        曲げのコンプライアンス: 布の曲げのコンプライアンス指定::default(),
        題材の形: 参照比較の題材の形::default(),
    })
}

/// @explain @contract `--cloth-xpbd-reference-bending <曲げのコンプライアンス>`。既に参照比較の方式になっている布の作り方へ曲げのコンプライアンスを与える。
/// `--cloth-xpbd-reference`より前に置かれた指定は、どの題材へ与えるかが無いため型付きの失敗にする(黙って読み捨てない)。
pub(super) fn try_布の曲げのコンプライアンスの引数を処理する(引数: &mut Iter<String>, 布の作り方: 布の作り方) -> Result<布の作り方, 布の参照比較の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--cloth-xpbd-reference-bending", 布の参照比較の指定の解析Error::布の曲げのコンプライアンス不正)?;
    let 曲げ = try_parse布の曲げのコンプライアンス指定(値)?;
    match 布の作り方 {
        布の作り方::XPBD参照比較 {
            コンプライアンス, 床の下の固定点, 題材の形,
        ..
        } => Ok(布の作り方::XPBD参照比較 {
            コンプライアンス,
            床の下の固定点,
            曲げのコンプライアンス: 曲げ,
            題材の形,
        }),
        _ => Err(布の参照比較の指定の解析Error::布の曲げのコンプライアンス不正("--cloth-xpbd-referenceの後に指定する".to_string())),
    }
}

/// @explain `--cloth-xpbd-reference-shape <文字列>`。既に参照比較の方式になっている布の作り方へ題材の形(敷き方と固定)を与える。
pub(super) fn try_参照比較の題材の形の引数を処理する(引数: &mut Iter<String>, 布の作り方: 布の作り方) -> Result<布の作り方, 布の参照比較の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--cloth-xpbd-reference-shape", 布の参照比較の指定の解析Error::参照比較の題材の形不正)?;
    let 形 = try_parse参照比較の題材の形(値)?;
    match 布の作り方 {
        布の作り方::XPBD参照比較 {
            コンプライアンス,
            床の下の固定点,
            曲げのコンプライアンス,
            ..
        } => Ok(布の作り方::XPBD参照比較 {
            コンプライアンス,
            床の下の固定点,
            曲げのコンプライアンス,
            題材の形: 形,
        }),
        _ => Err(布の参照比較の指定の解析Error::参照比較の題材の形不正("--cloth-xpbd-referenceの後に指定する".to_string())),
    }
}

/// @explain @contract 数として読み、0以上の有限値だけを布のコンプライアンスとして受ける。値の受理は型が持ち、ここは数の読み取りとエラー文言へのコピーだけを持つ。
fn try_parse布のコンプライアンス指定(文字列: &str) -> Result<布のコンプライアンス指定, 布の参照比較の指定の解析Error> {
    let 値: f32 = 文字列.parse().map_err(|_| 布の参照比較の指定の解析Error::布のコンプライアンス不正(format!("数として読めない({文字列})")))?;
    布のコンプライアンス指定::try_new(値).map_err(|エラー| 布の参照比較の指定の解析Error::布のコンプライアンス不正(エラー.to_string()))
}

/// @explain @contract 数として読み、0以上の有限値だけを布の曲げのコンプライアンスとして受ける。
fn try_parse布の曲げのコンプライアンス指定(文字列: &str) -> Result<布の曲げのコンプライアンス指定, 布の参照比較の指定の解析Error> {
    let 値: f32 = 文字列.parse().map_err(|_| 布の参照比較の指定の解析Error::布の曲げのコンプライアンス不正(format!("数として読めない({文字列})")))?;
    布の曲げのコンプライアンス指定::try_new(値).map_err(|エラー| 布の参照比較の指定の解析Error::布の曲げのコンプライアンス不正(エラー.to_string()))
}
