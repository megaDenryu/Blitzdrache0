//! @explain @contract @coupled 型の分量の記録とは、型の分量の判定がB判定以上の型について、分析して問題が無いと判断した時点の数を残した表の1行のことである。
//! 表の列は定義ファイル・型・implを書いたファイルの数・宣言の種類・宣言の数・メソッドの総数・理由の順である。理由は人が読む文であり、検査は空でないことだけを確かめる。
//! 今の計測と比べて記録の状態を判定するのは、型の分量の経過観察である。この型は計測を知らない。

use std::path::Path;

use super::error::記録の行のparseError;
use super::表の行の読み方::try_parse欄;
use crate::型の分量::{型の所在, 宣言の分量};

pub struct 型の分量の記録 {
    所在: 型の所在,
    実装ファイル数: usize,
    宣言: 宣言の分量,
    メソッド総数: usize,
}

impl 型の分量の記録 {
    /// @contract 表の欄の名前。設計の列の名前と順に一致する。
    pub(super) const 欄の名前: [&str; 7] = ["定義ファイル", "型", "implを書いたファイルの数", "宣言の種類", "宣言の数", "メソッドの総数", "理由"];

    pub fn try_from欄list(欄list: &[String]) -> Result<Self, 記録の行のparseError> {
        let [定義ファイル, 型名, 実装ファイル数, 宣言の種類, 宣言の数, メソッド総数, 理由] = 欄list else {
            return Err(記録の行のparseError::列の数が合わない {
                期待: Self::欄の名前.len(),
                実際: 欄list.len(),
            });
        };
        if 理由.is_empty() {
            return Err(記録の行のparseError::理由が空);
        }
        let 宣言の数 = try_parse欄("宣言の数", 宣言の数)?;
        let 宣言 = match 宣言の種類.as_str() {
            "構造体" => 宣言の分量::構造体のフィールド数(宣言の数),
            "列挙" => 宣言の分量::列挙の選択肢数(宣言の数),
            _ => return Err(記録の行のparseError::宣言の種類が決まった値でない { 欄: 宣言の種類.clone() }),
        };
        Ok(Self {
            所在: 型の所在::from走査したファイル(Path::new(定義ファイル), 型名),
            実装ファイル数: try_parse欄("implを書いたファイルの数", 実装ファイル数)?,
            宣言,
            メソッド総数: try_parse欄("メソッドの総数", メソッド総数)?,
        })
    }

    pub const fn 所在(&self) -> &型の所在 {
        &self.所在
    }

    pub const fn 実装ファイル数(&self) -> usize {
        self.実装ファイル数
    }

    pub const fn 宣言(&self) -> 宣言の分量 {
        self.宣言
    }

    pub const fn メソッド総数(&self) -> usize {
        self.メソッド総数
    }
}
