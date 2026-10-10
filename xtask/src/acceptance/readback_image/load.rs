//! 書き出された対の2ファイルを1つの読み戻し画像へ写す工程。受け取るのは書き出し先、返すのは読み戻し画像である。
//! 担当するのは、寸法と画素の2ファイルを読んで構築の口へ渡すことだけである。
//! 寸法の本文の解き方は`readback_size`が、バイト長が寸法と合っていることの確認は
//! この型の不変条件として`読み戻し画像`の構築の口が持つ。

use super::super::dump_format::書き出しの形式;
use super::super::error::{検収Error, 読み戻しError};
use super::super::readback_dump::読み戻しの書き出し先;
use super::super::readback_size::try_幅と高さを読む;
use super::読み戻し画像;

pub(super) fn try_対の2ファイルから読み込む(書き出し先: &読み戻しの書き出し先) -> Result<読み戻し画像, 検収Error> {
    let (幅, 高さ) = try_幅と高さを読む(書き出し先)?;
    let 画素のパス = 書き出し先.形式のパス(書き出しの形式::提示画像);
    let rgba8 = 画素のパス.try_読む().map_err(|誤り| 検収Error::読み戻しが破れた(読み戻しError::ファイルを読めない { パス: 画素のパス, 誤り }))?;
    読み戻し画像::try_new(幅, 高さ, rgba8)
}
