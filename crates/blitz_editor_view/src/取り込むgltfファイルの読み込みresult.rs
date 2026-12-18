//! @explain 取り込む glTF ファイルを選ばせて読んだ結果を層6へ渡す。

use blitz_design::MResult;

use crate::読み込んだglTFファイル;

#[derive(Debug)]
pub enum 取り込むglTFファイルの読み込みResult {
    読み込んだ(読み込んだglTFファイル),
    読めなかった(std::io::Error),
    /// @explain 何も選ばなかった(画面でキャンセルしたか、ダイアログへの決め打ちの答えを使う起動モードである)。
    選ばなかった,
}

impl MResult for 取り込むglTFファイルの読み込みResult {}
