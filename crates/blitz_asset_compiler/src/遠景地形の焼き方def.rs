//! @purpose @coupled 世界の種別だけでは、遠景で補うべき表示距離は分からない。
//! 近距離しか描かない世界に遠景が入ると、使わない遠景の面まで毎フレーム描いてしまう。
//!
//! 文字列をこのライブラリが1つ持つのは、xtaskとアセットコンパイラの2つの実行ファイルが同じ語を使うためである。
//! 真偽の指定は文字列の有無で表すため、文字列がずれても知らない引数として黙って落ちる。片方だけを書き換えた食い違いが
//! 「遠景を焼いたつもりで焼いていない」形で出るのを防ぐには、文字列の出どころを1つにするしかない。
//!
//! 注意: この指定は焼き方の指定へ載り、生成台帳の見出しの一部になる。したがって指定を変えた実行は、
//! 材料が同じでもチャンク以外の生成物を焼き直す。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 遠景地形の焼き方 {
    焼く,
    焼かない,
}

/// @explain 引数一覧でこの指定を導く文字列。値を続けず、在ることが「焼く」を意味する。
const 選択肢の文字列: &str = "--bake-distant-terrain";

impl 遠景地形の焼き方 {
    pub fn 引数一覧から取り出す(引数一覧: &[String]) -> (Self, Vec<String>) {
        let 残り: Vec<String> = 引数一覧.iter().filter(|引数| 引数.as_str() != 選択肢の文字列).cloned().collect();
        if 残り.len() == 引数一覧.len() { (Self::焼かない, 残り) } else { (Self::焼く, 残り) }
    }

    /// @explain 焼かせる側が引数一覧へ足す文字列。焼かないときは1語も足さない。
    pub fn 引数へ足す文字列(self) -> Option<&'static str> {
        match self {
            Self::焼く => Some(選択肢の文字列),
            Self::焼かない => None,
        }
    }

    /// @explain @coupled 焼き方の指定の文字列へ載せる語。生成台帳の見出しの一部になる。
    pub fn 台帳へ載せる文字列(self) -> &'static str {
        match self {
            Self::焼く => "焼く",
            Self::焼かない => "焼かない",
        }
    }

    pub fn 焼くか(self) -> bool {
        self == Self::焼く
    }
}
