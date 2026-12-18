//! @explain @purpose コンパイル時カタログ: 1回の焼き付けが、安定IDからその安定IDのソースのファイルを引く対応表。
//!
//! 実行時のカタログ(`blitz_engine::カタログ`)と型を分けるのは、こちらが引く先がソースルートの下の宣言したファイルであり、
//! 生のパスでなく絶対ファイルパスで持てるためである。実行時のカタログはファイルに書き出す並ぶディレクトリからの名前を持つ。

use std::collections::HashMap;

use blitz_engine::アセットID;
use blitz_file::絶対ファイルパス;

#[derive(Debug, Default)]
pub struct コンパイル時カタログ {
    ソースのファイル: HashMap<アセットID, 絶対ファイルパス>,
}

impl コンパイル時カタログ {
    /// @explain 安定IDにソースのファイルを対応付ける。同じ安定IDを2度登録したときは後のファイルを残す。
    pub fn 登録する(&mut self, id: アセットID, ソースのファイル: 絶対ファイルパス) {
        self.ソースのファイル.insert(id, ソースのファイル);
    }

    /// @explain 安定IDのソースのファイル。登録していない安定IDなら値なしを返す。
    pub fn ソースのファイルを参照する(&self, id: &アセットID) -> Option<&絶対ファイルパス> {
        self.ソースのファイル.get(id)
    }
}
