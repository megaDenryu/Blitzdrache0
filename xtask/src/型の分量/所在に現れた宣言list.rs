//! @purpose @coupled 1つの所在(定義ファイルと型名の組)に現れた型定義のlist。走査が同じ所在の定義行を何件見たかを保持する。
//!
//! listで持つのは、同じファイルの中で`#[cfg]`により切り替わる同名の定義が2件以上並ぶためである。
//! そこで後から現れた定義の分量だけを残すと、40フィールドの定義が3フィールドの定義に隠れ、
//! 健康診断の判定をすり抜ける。走査は`#[cfg]`のどちらの構成で数えるかを決められないため、
//! 決められないことをこの型が保持し、隠さずに呼び出し側へ渡す。
//! 参照: `conform/型の分量の経過観察`が、定義ごとに判定を出して判定が一番悪い定義で判定と記録の状態を決める。

use super::宣言の分量def::宣言の分量;

#[derive(Clone)]
pub struct 所在に現れた宣言List {
    分量list: Vec<宣言の分量>,
}

impl 所在に現れた宣言List {
    pub fn empty() -> Self {
        Self { 分量list: Vec::new() }
    }

    pub fn 宣言を取り込む(&mut self, 分量: 宣言の分量) {
        self.分量list.push(分量);
    }

    pub fn 定義の件数(&self) -> usize {
        self.分量list.len()
    }

    /// @explain 現れた定義を、現れた順に並べたもの。判定を持つ側が、定義ごとに判定を出すために読む。
    pub fn 宣言list(&self) -> &[宣言の分量] {
        &self.分量list
    }

    /// @explain @contract 宣言の数が最も大きい定義。件数が同じなら先に現れた定義を返し、定義が無ければ無しである。
    /// 種類が違う定義は閾値が違うので、この定義で判定を決めない。判定は定義ごとに出す。
    pub fn 最も大きい宣言(&self) -> Option<宣言の分量> {
        self.分量list.iter().copied().reduce(|大きい, 次| if 次.件数() > 大きい.件数() { 次 } else { 大きい })
    }

    /// @purpose 並べ替えの比較鍵が使う件数。定義が複数あるときは最も大きい件数を採り、大きい定義を後ろへ沈めない。
    pub fn 最も大きい件数(&self) -> usize {
        self.最も大きい宣言().map_or(0, |宣言| 宣言.件数())
    }

    /// @explain 表示と違反の説明で使う文字列。定義が複数あるなら、どれか1つへ寄せずに全部を並べる。
    pub fn 文字列(&self) -> String {
        match self.分量list.as_slice() {
            [] => "宣言なし".to_string(),
            [唯一の定義] => 唯一の定義.to_string(),
            複数の定義 => format!("定義が{}件({})", 複数の定義.len(), self.分量ごとの文字列().join(" / ")),
        }
    }

    fn 分量ごとの文字列(&self) -> Vec<String> {
        self.分量list.iter().map(宣言の分量::to_string).collect()
    }
}
