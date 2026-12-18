//! @explain @purpose 読み戻しのRGBA8をPNGへ変換する工程。受け取るのはダンプの基準名のファイル、返すのは書き出したPNGのファイルである。
//! 親エージェントの検収は絵の目視を含むため、生バイト列のままでは開けない(OW3の統合DoDと同じ変換)。
//! 破れうる前提の数え上げは`error`が持つ。

#[path = "生のpng/error.rs"]
mod error;

use std::process::Command;

use blitz_file::{拡張子, 絶対ファイルパス};

pub use error::目視用の絵への変換Error;

const 寸法の拡張子: 拡張子 = 拡張子::new("size");
pub(crate) const 生の画素の拡張子: 拡張子 = 拡張子::new("raw");
const 絵の拡張子: 拡張子 = 拡張子::new("png");

/// @explain 基準名のファイルに拡張子を足した寸法と生の画素の対を読み、同じ基準名の PNG を書く。
pub fn try_to目視用の絵(ダンプ先: &絶対ファイルパス) -> Result<絶対ファイルパス, 目視用の絵への変換Error> {
    let 寸法のパス = ダンプ先.拡張子を足したファイル(寸法の拡張子);
    let 寸法 = 寸法のパス.try_read文字列().map_err(|誤り| 目視用の絵への変換Error::読み戻し寸法を読めなかった { 寸法のパス, 誤り })?;
    let 大きさ = 寸法.split_whitespace().collect::<Vec<_>>().join("x");
    let raw = ダンプ先.拡張子を足したファイル(生の画素の拡張子);
    let png = ダンプ先.拡張子を足したファイル(絵の拡張子);
    let 状態 = Command::new("magick")
        .args(["-size", &大きさ, "-depth", "8"])
        .arg(format!("rgba:{raw}"))
        .arg(png.外部の道具へ渡すパス())
        .status()
        .map_err(|誤り| 目視用の絵への変換Error::変換ツールを起こせなかった { 誤り })?;
    if !状態.success() {
        return Err(目視用の絵への変換Error::変換ツールが失敗して終わった { 終了状態: 状態.to_string() });
    }
    if !png.在るか() {
        return Err(目視用の絵への変換Error::絵が書かれていない { 絵のパス: png });
    }
    Ok(png)
}
