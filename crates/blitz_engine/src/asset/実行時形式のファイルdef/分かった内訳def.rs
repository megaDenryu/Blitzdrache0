//! 生成台帳の本文を、世界に1つ置くアセットの行(安定IDごと)とそれ以外の行の全部に分けた中身。公開完了印の内訳が、読めた台帳の分だけこれを持つ。
//!
//! 分ける規則は「行の先頭の欄が世界に1つ置くアセットの欄と等しい行が、世界に1つ置くアセットの行」であり、行の並びに頼らない。
//! それ以外の行は、改行と空白を含むバイト列のまま1つの文字列へ集め、行を解析しない。検収が形式の宣言の行へ足す空白を「違う」と読むため、
//! 解析した値でなくバイト列で比べる。
//!
//! 注意: 世界に1つ置くアセットの行が形を成さないとき(欄の数が違う・安定IDが空・同じ安定IDが2回ある)は、分けられなかったものとして値なしを返す。
//! 行を読み飛ばすと、そのアセットの変化を見落とし、変わったものを残してしまう。

use std::collections::BTreeMap;

use super::super::アセットID;
use super::実行時アセットの公開完了印;

#[derive(Debug, Clone)]
pub(super) struct 分かった内訳 {
    ほかの部分: String,                                 // 世界に1つ置くアセットの行を除いた台帳の本文
    世界に1つ置くアセットの内容ハッシュ: BTreeMap<アセットID, String>, // 台帳の文字列のまま持つ。解析した値で比べない
}

impl 分かった内訳 {
    pub(super) fn from台帳の本文(本文: &str) -> Option<Self> {
        let mut ほかの部分 = String::with_capacity(本文.len());
        let mut 世界に1つ置くアセットの内容ハッシュ = BTreeMap::new();
        for 行 in 本文.split_inclusive('\n') {
            if 行.split_whitespace().next() != Some(実行時アセットの公開完了印::世界に1つ置くアセットの欄()) {
                ほかの部分.push_str(行);
                continue;
            }
            let (id, 内容ハッシュ) = 世界に1つ置くアセットの行を読む(行)?;
            if 世界に1つ置くアセットの内容ハッシュ.insert(id, 内容ハッシュ).is_some() {
                return None;
            }
        }
        Some(Self { ほかの部分, 世界に1つ置くアセットの内容ハッシュ })
    }

    pub(super) fn ほかの部分が同じか(&self, 前: &Self) -> bool {
        self.ほかの部分 == 前.ほかの部分
    }

    /// その安定IDの行が、両方に無いか、両方にあって同じ内容ハッシュか。
    pub(super) fn 世界に1つ置くアセットが同じか(&self, 前: &Self, id: &アセットID) -> bool {
        self.世界に1つ置くアセットの内容ハッシュ.get(id) == 前.世界に1つ置くアセットの内容ハッシュ.get(id)
    }
}

fn 世界に1つ置くアセットの行を読む(行: &str) -> Option<(アセットID, String)> {
    let 欄一覧: Vec<&str> = 行.split_whitespace().collect();
    let [_, id, 内容ハッシュ] = 欄一覧.as_slice() else {
        return None;
    };
    Some((アセットID::try_new(id).ok()?, (*内容ハッシュ).to_string()))
}
