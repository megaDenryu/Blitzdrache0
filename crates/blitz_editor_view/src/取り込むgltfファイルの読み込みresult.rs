//! 取り込む glTF ファイルを選ばせて読んだ結果を層6へ渡す。

use blitz_design::MResult;

use crate::読み込んだglTFファイル;

/// 取り込むglTFファイルの読み込みResultとは、選んだファイルを読めたか、読めなかったか、何も選ばなかったかの区別である。
#[derive(Debug)]
pub enum 取り込むglTFファイルの読み込みResult {
    /// 選んだファイルを読めた。
    読み込んだ(読み込んだglTFファイル),
    /// 選んだファイルを読めなかった。
    読めなかった(std::io::Error),
    /// 画面で選ばなかったか、ダイアログへの決め打ちの答えを使う起動である。
    選ばなかった,
}

impl MResult for 取り込むglTFファイルの読み込みResult {}
