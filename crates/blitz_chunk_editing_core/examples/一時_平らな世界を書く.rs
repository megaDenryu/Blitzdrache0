//! 書き捨て(#505 の通しの確認だけに使い、マージの前に消す): 平らな世界のファイルを、引数のパスへ書く。
use blitz_chunk_editing_core::{世界のファイル, 世界の区画割り};
use blitz_editor_core::保存できるファイル;

fn main() {
    let パス = std::env::args().nth(1).expect("書き先のパス");
    let 世界 = 世界のファイル::平らな世界のファイルを作る(世界の区画割り::新しい世界の区画割り());
    std::fs::write(&パス, 世界.to保存の内容().バイト列()).expect("書けない");
    println!("書いた: {パス}");
}
